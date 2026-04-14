import torch
import torch.nn as nn
import torchaudio
import os
import glob
import matplotlib.pyplot as plt
import numpy as np
import warnings

warnings.filterwarnings("ignore", category=UserWarning, module="torchaudio")

# --- CONFIGURATION ---
MODEL_PATH = "ai_plugin_model.pth"
TEST_AUDIO_FOLDER = "./test_audio"
OUTPUT_FOLDER = "./test_results"

SAMPLE_RATE = 22050
DURATION_SEC = 1.5
TARGET_SAMPLES = int(SAMPLE_RATE * DURATION_SEC)
DEVICE = "cuda" if torch.cuda.is_available() else "cpu"

# The EXACT parameter order from your sampler.rs and train.py
PARAM_COLS = [
    "shape_idx", "thickness", "inharmonicity", "warp_mode", "warp_amount",
    "noise_level", "noise_color", "noise_type", 
    "trans_level", "trans_decay", "trans_type", 
    "attack", "decay", "sustain", "release", "decay_amount"
]

# --- MODEL ARCHITECTURE ---
class AudioCNN(nn.Module):
    def __init__(self, n_outputs):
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
            nn.AdaptiveAvgPool2d((1, 1))
        )
        self.head = nn.Sequential(
            nn.Flatten(),
            nn.Linear(512, 128),
            nn.ReLU(),
            nn.Dropout(0.3),
            nn.Linear(128, n_outputs)
        )
    def forward(self, x):
        x = self.features(x)
        return self.head(x)

# --- UTILITIES ---
def preprocess_audio(path):
    """Loads and converts audio to normalized MelSpectrogram."""
    try:
        wave, sr = torchaudio.load(path)
    except Exception as e:
        print(f"Error loading {path}: {e}")
        return None, None

    # Resample
    if sr != SAMPLE_RATE:
        resampler = torchaudio.transforms.Resample(sr, SAMPLE_RATE)
        wave = resampler(wave)
    
    wave_for_model = wave.clone()
    if wave_for_model.shape[0] > 1:
        wave_for_model = wave_for_model.mean(0, keepdim=True)

    # Pad or Crop for Model
    current_len = wave_for_model.shape[1]
    if current_len < TARGET_SAMPLES:
        wave_for_model = nn.functional.pad(wave_for_model, (0, TARGET_SAMPLES - current_len))
    elif current_len > TARGET_SAMPLES:
        wave_for_model = wave_for_model[:, :TARGET_SAMPLES]

    # Mel Spectrogram for Model Input
    mel_transform = torchaudio.transforms.MelSpectrogram(
        sample_rate=SAMPLE_RATE, n_mels=128, n_fft=1024, hop_length=256
    )
    amp_to_db = torchaudio.transforms.AmplitudeToDB()

    spec = mel_transform(wave_for_model)
    spec_db = amp_to_db(spec)
    spec_db = torch.clamp(spec_db, min=-80.0)
    spec_norm = (spec_db + 80.0) / 80.0

    return spec_norm.unsqueeze(0), wave 

def get_denormalized_params(normalized_array):
    """Scales integer parameters back up for easy reading."""
    params = {}
    for name, val in zip(PARAM_COLS, normalized_array):
        if name == "shape_idx":
            params[name] = int(round(val * 19.0))
        elif name == "warp_mode":
            params[name] = int(round(val * 4.0))
        elif name == "noise_type":
            params[name] = int(round(val * 3.0))
        elif name == "trans_type":
            params[name] = int(round(val * 4.0))
        else:
            params[name] = round(float(val), 3) # Keep floats rounded to 3 decimals
    return params

def plot_prediction(orig_wav, params_dict, filename, save_path):
    """Plots the target audio spectrogram next to the AI's predicted parameters."""
    spec_transform = torchaudio.transforms.Spectrogram(n_fft=1024, hop_length=256, power=2.0)
    
    if orig_wav.shape[0] > 1: orig_wav = orig_wav.mean(0, keepdim=True)
    orig_wav = orig_wav[:, :TARGET_SAMPLES]

    orig_spec = spec_transform(orig_wav).log2()[0, :, :].numpy()

    # Create Plot
    fig, axs = plt.subplots(1, 2, figsize=(14, 6), gridspec_kw={'width_ratios': [1.5, 1]})
    
    # Spectrogram
    axs[0].imshow(orig_spec, origin='lower', aspect='auto', cmap='magma', interpolation="nearest")
    axs[0].set_title(f"Target Audio: {filename}")
    axs[0].set_xlabel("Time")
    axs[0].set_ylabel("Frequency Bins")

    # Parameters Panel
    axs[1].axis('off')
    params_text = f"AI PREDICTED PRESET\n{'-'*25}\n\n"
    
    for k, v in params_dict.items():
        # Format strings nicely
        if "type" in k or "mode" in k or "idx" in k:
            params_text += f"{k:<18}: {v} (Int)\n"
        else:
            params_text += f"{k:<18}: {v:.3f}\n"
            
    axs[1].text(0.1, 0.95, params_text, fontsize=12, family='monospace', verticalalignment='top')

    plt.tight_layout()
    plt.savefig(save_path)
    plt.close()

# --- MAIN ---
if __name__ == "__main__":
    if not os.path.exists(OUTPUT_FOLDER):
        os.makedirs(OUTPUT_FOLDER)
    
    print(f"Loading model from {MODEL_PATH}...")
    model = AudioCNN(n_outputs=len(PARAM_COLS)).to(DEVICE)
    
    try:
        model.load_state_dict(torch.load(MODEL_PATH, map_location=DEVICE, weights_only=True))
    except Exception as e:
        print(f"Error loading model! {e}")
        exit()
        
    model.eval()

    search_path = os.path.join(TEST_AUDIO_FOLDER, "*.wav")
    files = glob.glob(search_path)
    print(f"Found {len(files)} .wav files in {TEST_AUDIO_FOLDER}")

    for filepath in files:
        filename = os.path.basename(filepath)
        print(f"\nProcessing: {filename}")

        # 1. Preprocess
        input_tensor, orig_wav = preprocess_audio(filepath)
        if input_tensor is None: continue
        input_tensor = input_tensor.to(DEVICE)

        # 2. Inference
        with torch.no_grad():
            prediction_tensor = model(input_tensor)
        
        predicted_params = prediction_tensor.cpu().numpy().flatten()
        predicted_params = np.clip(predicted_params, 0.0, 1.0) 

        # 3. Denormalize parameters for printing and plotting
        readable_params = get_denormalized_params(predicted_params)

        # 4. Plot & PRINTING
        plot_path = os.path.join(OUTPUT_FOLDER, f"validate_{filename}.png")
        plot_prediction(orig_wav, readable_params, filename, plot_path)
        
        print(f"  -> Saved visualization to {plot_path}")
        print(f"  -> Predicted Parameters:")
        for name, val in readable_params.items():
            val_type = "(Int)" if isinstance(val, int) else ""
            print(f"     | {name:<20}: {val} {val_type}")
            
    print("\nValidation Done.")