import numpy as np
import librosa
import librosa.display
import soundfile as sf
import matplotlib.pyplot as plt

def analyze_for_synth_design(file_path):
    print(f"--- Sound Design Analysis for {file_path} ---")
    
    # 1. Load Audio
    y, sr = librosa.load(file_path, duration=2.0)
    
    # 2. STN Decomposition
    y_harmonic, y_percussive = librosa.effects.hpss(y, margin=3.0)
    y_noise = y - (y_harmonic + y_percussive)
    
    # 3. Analyze Partials (For "Shape" hardcoding)
    #    FFT of the Harmonic part only
    D = np.abs(librosa.stft(y_harmonic))
    spectrum = np.mean(D, axis=1) # Average over time
    freqs = librosa.fft_frequencies(sr=sr)
    
    #    Find the loudest partials to define your "Piano Shape"
    #    We check harmonics 1 through 10
    f0 = 220.0
    print(f"\n[1] HARMONIC SHAPE (Hardcode this into 'SineParams.shape')")
    print(f"    Target F0: {f0} Hz")
    
    max_amp = 0
    partials = []
    for n in range(1, 11): # Check first 10 partials
        target_f = f0 * n
        # Find closest bin
        idx = np.argmin(np.abs(freqs - target_f))
        amp = spectrum[idx]
        partials.append(amp)
        if amp > max_amp: max_amp = amp
        
    # Normalize and Print
    print("    Relative Partial Volumes (1.0 = Max):")
    for i, p in enumerate(partials):
        norm_val = p / max_amp if max_amp > 0 else 0
        bar = "#" * int(norm_val * 20)
        print(f"    Partial {i+1}: {norm_val:.2f}  |{bar}")

    if partials[1] > partials[0] * 0.5:
        print("    >> CONCLUSION: Rich harmonics. Likely 'Saw' or 'Complex' shape.")
    else:
        print("    >> CONCLUSION: Fundamental dominated. Likely 'Triangle' or 'Piano' shape.")

    # 4. Component Balance (For Default Knob Positions)
    rms_sines = np.sqrt(np.mean(y_harmonic**2))
    rms_trans = np.sqrt(np.mean(y_percussive**2))
    rms_noise = np.sqrt(np.mean(y_noise**2))
    
    # Normalize to Sines (Sines = 1.0)
    ref = rms_sines if rms_sines > 0 else 0.0001
    ratio_trans = rms_trans / ref
    ratio_noise = rms_noise / ref
    
    print(f"\n[2] COMPONENT BALANCE (Set your default Mix knobs here)")
    print(f"    Sines (Ref):      1.0")
    print(f"    Transient Amount: {ratio_trans:.2f} (x louder than sines)")
    print(f"    Noise Amount:     {ratio_noise:.2f} (x louder than sines)")
    
    # 5. Noise Color (For "Noise Color" Knob justification)
    centroids = librosa.feature.spectral_centroid(y=y_noise, sr=sr)[0]
    avg_hz = np.mean(centroids)
    
    print(f"\n[3] NOISE CHARACTER (Justifies 'Color' parameter)")
    print(f"    Noise Centroid: {avg_hz:.0f} Hz")
    if avg_hz < 1000:
        print("    >> TYPE: Dark/Rumble (Brown Noise)")
    elif avg_hz < 5000:
        print("    >> TYPE: Neutral (Pink/White Noise)")
    else:
        print("    >> TYPE: Bright (Blue/Violet Noise)")

    # Plotting (Standard Side-by-Side)
    hop_length = 256
    fig, axes = plt.subplots(1, 3, figsize=(18, 5))
    
    def plot_on_axis(ax, audio, title, cmap, vmin=None):
        D = librosa.stft(audio, hop_length=hop_length)
        D_db = librosa.amplitude_to_db(np.abs(D), ref=np.max)
        img = librosa.display.specshow(D_db, sr=sr, hop_length=hop_length, 
                                       x_axis='time', y_axis='log', 
                                       ax=ax, cmap=cmap, vmin=vmin)
        ax.set_title(title, fontsize=12)
        fig.colorbar(img, ax=ax, format='%+2.0f dB')

    plot_on_axis(axes[0], y_harmonic, f'Sines (RMS: {rms_sines:.4f})', 'viridis')
    plot_on_axis(axes[1], y_percussive, f'Transients (RMS: {rms_trans:.4f})', 'viridis', vmin=-60)
    plot_on_axis(axes[2], y_noise, f'Noise (RMS: {rms_noise:.4f})', 'viridis')

    plt.tight_layout()
    plt.savefig('stn_side_by_side.png', dpi=300)
    print("\nSaved plot to stn_side_by_side.png")
    plt.show()

# Run it
analyze_for_synth_design("piano.wav")