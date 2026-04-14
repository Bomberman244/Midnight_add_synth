import numpy as np
import librosa
import matplotlib.pyplot as plt

# 1. Load the audio
y, sr = librosa.load('./piano.wav')

# 2. Compute the STFT and get the magnitude
D_mag = np.abs(librosa.stft(y))

# 3. Average the spectrum across time to get the overall frequency profile
mean_spectrum = np.mean(D_mag, axis=1)

# Get the actual Hz value for each bin in the STFT
frequencies = librosa.fft_frequencies(sr=sr)

# 4. Generate the 64 exact harmonic frequencies based on the 220Hz fundamental
fundamental = 220.0
num_partials = 64
# This creates an array: [220, 440, 660, ... up to 14080]
target_freqs = fundamental * np.arange(1, num_partials + 1)

# 5. Extract the amplitude at these exact frequencies
# We use interpolation in case 220Hz falls exactly between two STFT frequency bins
target_amps = np.interp(target_freqs, frequencies, mean_spectrum)

# 6. Normalize the amplitudes to a 0.0 - 1.0 scale
max_amp = np.max(target_amps)
if max_amp > 0:
    normalized_amps = target_amps / max_amp
else:
    normalized_amps = target_amps

# 7. Print the results for the synthesizer
print(f"Extracted exactly {len(target_freqs)} partials based on a {fundamental}Hz fundamental.")
print("Format: [Partial #] | [Frequency] | [Normalized Amplitude]")
print("-" * 60)
for i in range(len(target_freqs)):
    print(f"Partial {i+1:2d} | {target_freqs[i]:8.2f} Hz | Amp: {normalized_amps[i]:.4f}")

# 8. Plot the partials as a stem graph
plt.figure(figsize=(12, 6))
plt.stem(target_freqs, normalized_amps, basefmt=" ", linefmt='b-', markerfmt='bo')
plt.title(f'Harmonic Partials (Fundamental = {fundamental} Hz)')
plt.xlabel('Frequency (Hz)')
plt.ylabel('Normalized Amplitude (0.0 to 1.0)')
plt.xlim(0, max(target_freqs) + 500)
plt.ylim(0, 1.05)
plt.grid(True, alpha=0.3)
plt.tight_layout()
plt.show()