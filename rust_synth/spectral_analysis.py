import numpy as np
import matplotlib.pyplot as plt
import librosa
import librosa.display
from scipy.signal import savgol_filter
import warnings

def run_snt_analysis_from_file():
    """
    Führt eine Sines+Noise+Transients (S+N+T) Analyse für ein Audio-Sample 
    durch und plottet die Ergebnisse.
    
    Verwendet einen 'margin', um die Komponenten sauberer zu trennen:
    - Harmonisch (Sines)
    - Perkussiv (Transients)
    - Residual (Noise)
    """
    
    # --- 1. Audio laden ---
    # file_path = 'piano.wav' 
    file_path = 'piano.wav'

    try:
        print(f"Load File {file_path}...")
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            signal, sample_rate = librosa.load(file_path, sr=None, mono=True)
            
        if len(signal) == 0:
            return

    except Exception as e:
        print(f"Couldn't load file {file_path}: {e}")
        return

    print(f"Sample Rate: {sample_rate} Hz, Duration: {len(signal)/sample_rate:.2f} s")

    # --- 2. STFT (Short-Time Fourier Transform) Analyse ---
    n_fft = 2048
    hop_length = 512
    # Calculate full Spectrogram
    S_full = librosa.stft(signal, n_fft=n_fft, hop_length=hop_length)
    S_full_mag = np.abs(S_full)

    # --- 3. S+N+T Trennung (mit HPSS und margin) ---
    print("Separate harmonic, percussive and Noise-Components (HPSS with Margin)...")
    
    # Margin makes separation stricter
    margin_value = 10.0
    S_harmonic, S_percussive = librosa.decompose.hpss(S_full, margin=margin_value)
    
    # Noise Component is the rest (Residual), neither especially harmonic nor percussive
    S_residual = S_full - S_harmonic - S_percussive
    
    # Get Magnitudes for plots
    S_harmonic_mag = np.abs(S_harmonic)
    S_percussive_mag = np.abs(S_percussive)
    S_residual_mag = np.abs(S_residual) # Noise component

    # Extract Noise Envelope
    
    # Mean Spectrum of residual
    avg_residual_spectrum = np.mean(S_residual_mag, axis=1)
    
    # Finde eine sichere Fensterlänge für den Savitzky-Golay-Filter
    window_len = min(51, len(avg_residual_spectrum))
    if window_len % 2 == 0:
        window_len -= 1 
    
    poly_order = min(3, window_len - 1)
    if poly_order < 1:
        poly_order = 1
        
    # Berechne die geglättete Hüllkurve
    try:
        spectral_envelope = savgol_filter(avg_residual_spectrum, 
                                          window_length=window_len, 
                                          polyorder=poly_order)
        # Sicherstellen, dass die Hüllkurve nicht negativ wird (durch Filter-Artefakte)
        spectral_envelope[spectral_envelope < 0] = 0
    except Exception as e:
        print(f"Konnte Spektrale Hüllkurve nicht berechnen: {e}")
        spectral_envelope = avg_residual_spectrum # Fallback

    freqs = librosa.fft_frequencies(sr=sample_rate, n_fft=n_fft)

    # --- 5. Plotting ---
    print("Starte Plotting...")
    
    # Globale Referenzleistung für vergleichbare dB-Skalierung
    ref_power = np.max(S_full_mag)
    
    plt.figure(figsize=(14, 14))
    
    # Plot 1: Wellenform
    plt.subplot(5, 1, 1)
    librosa.display.waveshow(signal, sr=sample_rate)
    plt.title(f'1. Original Signal (Waveform) - {file_path.split("/")[-1]}')
    
    # Plot 2: Volles Spektrogramm
    plt.subplot(5, 1, 2)
    librosa.display.specshow(librosa.amplitude_to_db(S_full_mag, ref=ref_power),
                             sr=sample_rate, hop_length=hop_length, y_axis='log', x_axis='time')
    plt.title('2. Full Spectrogram (Original)')
    plt.colorbar(format='%+2.0f dB')
    
    # Plot 3: Harmonische Komponente (Sines)
    plt.subplot(5, 1, 3)
    librosa.display.specshow(librosa.amplitude_to_db(S_harmonic_mag, ref=ref_power),
                             sr=sample_rate, hop_length=hop_length, y_axis='log', x_axis='time')
    plt.title(f'3. Harmonic Components (Sines) (margin={margin_value})')
    plt.colorbar(format='%+2.0f dB')
    
    # Plot 4: Perkussive Komponente (Transients)
    plt.subplot(5, 1, 4)
    librosa.display.specshow(librosa.amplitude_to_db(S_percussive_mag, ref=ref_power),
                             sr=sample_rate, hop_length=hop_length, y_axis='log', x_axis='time')
    plt.title(f'4. Percussive Components (Transients) (margin={margin_value})')
    plt.colorbar(format='%+2.0f dB')

    # Plot 5: Residual-Komponente (Noise)
    plt.subplot(5, 1, 5)
    librosa.display.specshow(librosa.amplitude_to_db(S_residual_mag, ref=ref_power),
                             sr=sample_rate, hop_length=hop_length, y_axis='log', x_axis='time')
    plt.title(f'5. Residual Component (Noise) (S_full - S_harm - S_perc)')
    plt.colorbar(format='%+2.0f dB')
    
    plt.tight_layout(pad=1.0)

    # --- Plot 6: Rausch-Hüllkurve ---
    plt.figure(figsize=(12, 6))
    plt.plot(freqs, librosa.amplitude_to_db(avg_residual_spectrum), label='Mittleres Rausch-Spektrum', alpha=0.5)
    plt.plot(freqs, librosa.amplitude_to_db(spectral_envelope), label='Spektrale Hüllkurve (geglättet)', color='red', linewidth=2)
    plt.title('6. Spektrale Hüllkurve des Residuals/Rauschens')
    plt.xlabel('Frequenz (Hz)')
    plt.ylabel('Magnitude (dB)')
    plt.legend()
    plt.grid(True)
    plt.xscale('log')
    plt.xlim(20, sample_rate / 2)
    
    plt.tight_layout()
    plt.show()

if __name__ == '__main__':
    run_snt_analysis_from_file()

