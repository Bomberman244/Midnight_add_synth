import torch
import torch.nn as nn
import torchaudio
import torch.nn.functional as F
import os
import json
import numpy as np
import warnings

warnings.filterwarnings("ignore", category=UserWarning, module="torchaudio")

# --- Config ---
MODEL_PATH = "ai_plugin_model_300000_v2.pth"
TEST_AUDIO = "./test_audio/piano.wav"
OUTPUT_JSON = "predicted_preset.json"

SEED = 42
SAMPLE_RATE = 22050        
DURATION_SEC = 1.5
FIXED_NUM_SAMPLES = int(SAMPLE_RATE * DURATION_SEC) # 33075

# ===== Multi-Headed AudioCNN architecture =====
class AudioCNN(nn.Module):
    def __init__(self):
        super().__init__()
        def conv_block(in_ch, out_ch):
            return nn.Sequential(
                nn.Conv2d(in_ch, out_ch, kernel_size=3, padding=1),
                nn.BatchNorm2d(out_ch),
                nn.ReLU(),
                nn.MaxPool2d(2)
            )
        def conv_block2(in_ch, out_ch):
            return nn.Sequential(
                nn.Conv2d(in_ch, out_ch, 3, padding=1),
                nn.BatchNorm2d(out_ch),
                nn.ReLU(),
                nn.Conv2d(out_ch, out_ch, 3, padding=1),
                nn.BatchNorm2d(out_ch),
                nn.ReLU()
            )

        self.features = nn.Sequential(
            conv_block2(1, 64),
            nn.MaxPool2d(2),
            conv_block(64, 128),
            nn.MaxPool2d(2),
            conv_block(128, 256),
            nn.MaxPool2d(2),
            conv_block(256, 512),
            nn.AdaptiveAvgPool2d((16, 4))
        )

        self.shared_head = nn.Sequential(
            nn.Flatten(),
            nn.Linear(32768, 256),
            nn.ReLU(),
            nn.Dropout(0.3),
            nn.Linear(256, 128),
            nn.ReLU(),
            nn.Dropout(0.3)
        )

        # --- THE MULTI-HEAD SETUP ---
        self.head_cont = nn.Linear(128, 12)
        self.head_shape = nn.Linear(128, 9)  # <--- Aligned to 9 shapes
        self.head_warp = nn.Linear(128, 5)
        self.head_noise = nn.Linear(128, 4)
        self.head_trans = nn.Linear(128, 5)

    def forward(self, x):
        x = self.features(x)
        x = self.shared_head(x)
        return {
            'cont': self.head_cont(x),
            'shape': self.head_shape(x),
            'warp': self.head_warp(x),
            'noise': self.head_noise(x),
            'trans': self.head_trans(x)
        }

def trim_silence_native(waveform, threshold_db=-40.0):
    """Native PyTorch silence trimmer (No SoX required)"""
    threshold = 10 ** (threshold_db / 20.0)
    mask = waveform.abs() > threshold
    if mask.any():
        first_non_silent_idx = mask.nonzero(as_tuple=True)[1].min().item()
        return waveform[:, first_non_silent_idx:]
    return waveform

# ===== JSON construction =====
def get_shape_enum(idx):
    # UPDATED: Must exactly match the variants in your Rust SpectralShape enum
    shapes = [
        "Sawtooth", "Square", "Pulse", "Organ", "Sine",
        "Acid", "Glass", "Piano", "Empty"
    ]
    # Fallback to Sawtooth just in case of out-of-bounds error
    if idx < 0 or idx >= len(shapes):
        return "Sawtooth"
    return shapes[idx]

def construct_preset_dict(param_map):
    """Converts AI predictions into the Preset JSON format expected by Rust."""

    def get_val(key, default=0.0):
        val = float(param_map.get(key, default))
        if np.isnan(val): return default
        return max(0.0, min(1.0, round(val, 3)))

    return {
        "engine": {
            "sines_spectral_shape": get_shape_enum(param_map["shape_idx"]),
            "thickness": get_val("thickness"),
            "inharmonicity": get_val("inharmonicity"),
            "warp_mode": int(param_map["warp_mode"]),
            "warp_amount": get_val("warp_amount"),
            "noise_level": get_val("noise_level"),
            "noise_color": get_val("noise_color"),
            "noise_type": int(param_map["noise_type"]),
            "trans_level": get_val("trans_level"),
            "trans_decay": get_val("trans_decay"),
            "trans_type": int(param_map["trans_type"]),
            "attack": get_val("attack"),
            "decay": get_val("decay"),
            "sustain": get_val("sustain"),
            "release": get_val("release"),
            "decay_amount": get_val("decay_amount"),
            "env_val": 1.0
        },
        "gain": -6.0,
        "frequency": 440.0,
        "use_midi": True
    }

def predict_single_file():
    device = "cuda" if torch.cuda.is_available() else "cpu"
    print(f"Running inference on {device}...")

    if not os.path.exists(MODEL_PATH):
        print(f"Error: {MODEL_PATH} not found.")
        return

    model = AudioCNN().to(device)
    model.load_state_dict(torch.load(MODEL_PATH, map_location=device, weights_only=True))
    model.eval()

    if not os.path.exists(TEST_AUDIO):
        print(f"Error: Audio file {TEST_AUDIO} not found.")
        return

    # --- Preprocessing ---
    waveform, sr = torchaudio.load(TEST_AUDIO)
    if waveform.shape[0] > 1:
        waveform = waveform.mean(0, keepdim=True)

    # Use native trim
    waveform = trim_silence_native(waveform)

    if sr != SAMPLE_RATE:
        waveform = torchaudio.transforms.Resample(sr, SAMPLE_RATE)(waveform)

    current_len = waveform.shape[1]
    if current_len < FIXED_NUM_SAMPLES:
        waveform = F.pad(waveform, (0, FIXED_NUM_SAMPLES - current_len))
    else:
        waveform = waveform[:, :FIXED_NUM_SAMPLES]

    # Mel Spectrogram (Matches train.py)
    mel_spec_transform = torchaudio.transforms.MelSpectrogram(
        sample_rate=SAMPLE_RATE, n_fft=1024, hop_length=256, n_mels=128, power=2.0
    ).to(device)
    amp_to_db = torchaudio.transforms.AmplitudeToDB(stype='power', top_db=80.0).to(device)

    with torch.no_grad():
        waveform = waveform.to(device)
        m_spec = mel_spec_transform(waveform)
        m_spec_db = amp_to_db(m_spec)
        m_spec_norm = (m_spec_db + 80.0) / 80.0
        m_spec_norm = m_spec_norm.unsqueeze(0) # [1, 1, 128, time]

        preds = model(m_spec_norm)

    # 1. Extract Continuous
    cont_cols = [
        "thickness", "inharmonicity", "warp_amount", "noise_level",
        "noise_color", "trans_level", "trans_decay", "attack",
        "decay", "sustain", "release", "decay_amount"
    ]
    cont_vals = preds['cont'].cpu().numpy()[0]
    param_map = {name: float(val) for name, val in zip(cont_cols, cont_vals)}

    # 2. Extract Categories
    param_map["shape_idx"] = torch.argmax(preds['shape'], dim=1).item()
    param_map["warp_mode"] = torch.argmax(preds['warp'], dim=1).item()
    param_map["noise_type"] = torch.argmax(preds['noise'], dim=1).item()
    param_map["trans_type"] = torch.argmax(preds['trans'], dim=1).item()

    # Output
    predicted_shape_name = get_shape_enum(param_map["shape_idx"])
    print(f"\nAI Decision for Shape: {predicted_shape_name}")
    
    preset_json = construct_preset_dict(param_map)
    with open(OUTPUT_JSON, "w") as f:
        json.dump(preset_json, f, indent=2)

    print(f"Success! Preset saved to {OUTPUT_JSON}")

if __name__ == "__main__":
    predict_single_file()