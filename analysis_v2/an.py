import torch
import torch.nn.functional as F
import torchaudio
import warnings
import sys
import os

warnings.filterwarnings("ignore", category=UserWarning, module="torchaudio")

# --- CONFIGURATION (Must match your train.py exactly) ---
SAMPLE_RATE = 22050
DURATION_SEC = 1.5
FIXED_NUM_SAMPLES = int(SAMPLE_RATE * DURATION_SEC) # 33075

def trim_silence_native(waveform, threshold_db=-40.0):
    """Native PyTorch silence trimmer to replace deprecated SoX effects."""
    # Convert dB to linear amplitude threshold
    threshold = 10 ** (threshold_db / 20.0)
    
    # Find all indices where the amplitude exceeds the threshold
    mask = waveform.abs() > threshold
    if mask.any():
        # Get the very first index where audio crosses the threshold
        first_non_silent_idx = mask.nonzero(as_tuple=True)[1].min().item()
        return waveform[:, first_non_silent_idx:]
    
    # If the whole file is silence, just return it as-is
    return waveform

def load_and_preprocess(file_path):
    if not os.path.exists(file_path):
        print(f"Error: Could not find {file_path}")
        sys.exit(1)

    wave, sr = torchaudio.load(file_path)
    
    # 1. Convert to Mono
    if wave.shape[0] > 1:
        wave = wave.mean(0, keepdim=True)
        
    # 2. Resample if needed
    if sr != SAMPLE_RATE:
        wave = torchaudio.transforms.Resample(sr, SAMPLE_RATE)(wave)
        
    # 3. Trim silence from the start natively (No SoX required)
    wave = trim_silence_native(wave, threshold_db=-40.0)
        
    # 4. Pad or Trim to fixed length
    current_len = wave.shape[1]
    if current_len < FIXED_NUM_SAMPLES:
        wave = F.pad(wave, (0, FIXED_NUM_SAMPLES - current_len))
    else:
        wave = wave[:, :FIXED_NUM_SAMPLES]
        
    # 5. Calculate Mel Spectrogram
    mel_spec_transform = torchaudio.transforms.MelSpectrogram(
        sample_rate=SAMPLE_RATE,
        n_fft=1024,
        hop_length=256,
        n_mels=128,
        power=2.0
    )
    amp_to_db = torchaudio.transforms.AmplitudeToDB(stype='power', top_db=80.0)
    
    m_spec = mel_spec_transform(wave)
    m_spec_db = amp_to_db(m_spec)
    
    # Normalize to 0.0 - 1.0 range
    m_spec_norm = (m_spec_db + 80.0) / 80.0
    
    return m_spec_norm

def compare_audio(file1, file2):
    print(f"Comparing:\n 1. {file1}\n 2. {file2}\n")
    
    spec1 = load_and_preprocess(file1)
    spec2 = load_and_preprocess(file2)
    
    # Flatten the 2D spectrograms into 1D arrays for comparison
    # Fix: Used .reshape(-1) instead of .view(-1) to handle non-contiguous memory
    flat1 = spec1.reshape(-1)
    flat2 = spec2.reshape(-1)
    
    # --- METRIC 1: Mean Absolute Error (L1 Distance) ---
    mae = F.l1_loss(flat1, flat2).item()
    
    # --- METRIC 2: Mean Squared Error (L2 Distance) ---
    mse = F.mse_loss(flat1, flat2).item()
    
    # --- METRIC 3: Cosine Similarity ---
    cos_sim = F.cosine_similarity(flat1.unsqueeze(0), flat2.unsqueeze(0)).item()
    
    print("--- RESULTS ---")
    print(f"Mean Absolute Error (MAE) : {mae:.4f}  <-- (Closer to 0.0 is better)")
    print(f"Mean Squared Error  (MSE) : {mse:.4f}  <-- (Closer to 0.0 is better)")
    print(f"Cosine Similarity         : {cos_sim:.4f}  <-- (Closer to 1.0 is better)")

if __name__ == "__main__":
    # You can pass files via command line or hardcode them here
    if len(sys.argv) == 3:
        target_wav = sys.argv[1]
        ai_wav = sys.argv[2]
    else:
        # Default files to compare
        target_wav = "piano.wav"
        ai_wav = "test_v2.wav"
        
    compare_audio(target_wav, ai_wav)