import librosa
import librosa.display
import numpy as np
import matplotlib.pyplot as plt

# 1. Load the hardcoded example file
# --- YOU CAN CHANGE THIS LINE ---
file_path = librosa.ex('fishin')
# ---------------------------------

print(f"Loading file: {file_path}")
y, sr = librosa.load(file_path, duration=5, offset=10)

# 2. Compute the Short-Time Fourier Transform (STFT)
D_full = librosa.stft(y)

# 3. Separate Sines (Harmonic) and Transients (Percussive)
# We use margin=4.0, as suggested in the documentation for a good separation
print("Performing S+N+T separation...")
D_sines, D_transients = librosa.decompose.hpss(D_full, margin=4.0)

# 4. Calculate the Noise (Residual) component
# This is simply what's left over
D_noise = D_full - D_sines - D_transients

# --- Plotting the S+N+T Model ---
print("Plotting results...")

# Get a reference power for scaling the colorbar consistently
rp = np.max(np.abs(D_full))

fig, ax = plt.subplots(nrows=4, sharex=True, sharey=True, figsize=(8, 8))

# Plot 1: Full Original Spectrogram
librosa.display.specshow(librosa.amplitude_to_db(np.abs(D_full), ref=rp),
                         y_axis='log', x_axis='time', ax=ax[0], sr=sr)
ax[0].set(title='Original Spectrogram')
ax[0].label_outer()

# Plot 2: Sines (Harmonic)
librosa.display.specshow(librosa.amplitude_to_db(np.abs(D_sines), ref=rp),
                         y_axis='log', x_axis='time', ax=ax[1], sr=sr)
ax[1].set(title='Sines (Harmonic)')
ax[1].label_outer()

# Plot 3: Noise (Residual)
librosa.display.specshow(librosa.amplitude_to_db(np.abs(D_noise), ref=rp),
                         y_axis='log', x_axis='time', ax=ax[2], sr=sr)
ax[2].set(title='Noise (Residual)')
ax[2].label_outer()

# Plot 4: Transients (Percussive)
img = librosa.display.specshow(librosa.amplitude_to_db(np.abs(D_transients), ref=rp),
                               y_axis='log', x_axis='time', ax=ax[3], sr=sr)
ax[3].set(title='Transients (Percussive)')

# Add the colorbar
fig.colorbar(img, ax=ax, format="%+2.0f dB")
plt.tight_layout()
plt.show()

print("Done.")

# --- Optional: Convert back to audio ---
# If you want to listen to the separated parts, you can
# invert the STFTs. You'll need `soundfile` to save them.
# (pip install soundfile)

# print("Inverting STFTs to audio...")
# y_sines = librosa.istft(D_sines, length=len(y))
# y_noise = librosa.istft(D_noise, length=len(y))
# y_transients = librosa.istft(D_transients, length=len(y))

# import soundfile as sf
# sf.write("sines.wav", y_sines, sr)
# sf.write("noise.wav", y_noise, sr)
# sf.write("transients.wav", y_transients, sr)
# print("Saved sines.wav, noise.wav, and transients.wav")