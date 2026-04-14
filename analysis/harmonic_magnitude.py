import numpy as np
import librosa
import scipy.signal
import matplotlib.pyplot as plt

def analyze_and_plot(file_path, fundamental_freq=220.0, num_partials=32):
    # 1. Load Audio
    y, sr = librosa.load(file_path, duration=2.0)

    # 2. Windowing
    #    We use Hanning to stop spectral leakage. 
    window = scipy.signal.windows.hann(len(y))
    y_windowed = y * window

    # 3. FFT
    N = len(y)
    fft_result = np.fft.rfft(y_windowed)
    magnitude_spectrum = np.abs(fft_result)

    true_amplitudes = []
    frequencies = []

    print(f"Analysis for f0 = {fundamental_freq} Hz (Absolute Amplitude)")

    # 4. Extract Amplitudes
    for n in range(1, num_partials + 1):
        target_hz = fundamental_freq * n
        frequencies.append(target_hz)
        
        # Calculate bin index
        bin_index = int(round(target_hz * (N / sr)))

        if bin_index < len(magnitude_spectrum):
            raw_fft_value = magnitude_spectrum[bin_index]
            
            # --- CRITICAL CORRECTION FOR ACCURACY ---
            # To get the true amplitude of the sine wave in the file, we must:
            # 1. Multiply by 2 (because energy is split between positive/negative freq)
            # 2. Divide by N (to normalize for the number of samples)
            # Note: This assumes a Hanning window (which has an average value of 0.5).
            # If using Hanning, we effectively divide by N/2, so the factor is 2/N * 2 = 4/N?
            # Actually, standard scaling for Hanning Peak Amplitude is:
            # Amp = Raw * (2 / Sum_of_Window_Weights)
            # For Hanning, Sum_of_Weights approx N/2. So Amp = Raw * (4/N).
            
            scaling_factor = 4 / N 
            true_amp = raw_fft_value * scaling_factor
            
            true_amplitudes.append(true_amp)
        else:
            true_amplitudes.append(0.0)

    # Print values to console
    for i, val in enumerate(true_amplitudes):
        print(f"Partial {i+1} ({frequencies[i]:.0f} Hz): {val:.5f}")

    # --- PLOTTING SECTION ---
    plt.figure(figsize=(10, 6))
    
    x_positions = range(1, num_partials + 1)
    
    # Plot raw values
    bars = plt.bar(x_positions, true_amplitudes, color='teal', edgecolor='black')

    plt.title(f'Absolute Harmonic Amplitudes of {file_path}', fontsize=14)
    plt.xlabel('Partial Number', fontsize=12)
    plt.ylabel('Amplitude (0.0 - 1.0)', fontsize=12)
    
    plt.xticks(np.arange(1, num_partials + 1, step=2))
    plt.grid(axis='y', linestyle='--', alpha=0.7)
    
    # Removed fixed ylim so it auto-scales to your actual volume
    # plt.ylim(0, 1.1) <-- DELETED

    # Annotate top 3 peaks only (to keep it clean)
    sorted_indices = np.argsort(true_amplitudes)[::-1][:8]
    for i in sorted_indices:
        plt.text(i+1, true_amplitudes[i], f"{true_amplitudes[i]:.4f}", 
                 ha='center', va='bottom', fontsize=9, color='black', fontweight='bold')

    plt.tight_layout()
    plt.show()

    return true_amplitudes

# Run it
amplitudes = analyze_and_plot("piano.wav")