import numpy as np
import matplotlib.pyplot as plt
import librosa
import soundfile as sf

# 1. Load audio and compute STFT
y, sr = librosa.load('./piano.wav')
D = librosa.stft(y)

# Use the global maximum as the reference point for 0 dB
rp = np.max(np.abs(D))

# Set how deep into the background noise we want to see (in Decibels)
# 50 is usually a great sweet spot. Lower it to 30 if you want it even cleaner!
VISUAL_RANGE_DB = 50

# 2. Compute separations using ONLY margin=4
D_harmonic4, D_percussive4 = librosa.decompose.hpss(D, margin=4)

# 3. Calculate the Residual ("Air" / Noise)
D_residual4 = D - D_harmonic4 - D_percussive4

# 4. Plotting the 4-part comparison
fig, ax = plt.subplots(nrows=4, sharex=True, sharey=True, figsize=(10, 12))

# Original - Notice the top_db parameter!
img = librosa.display.specshow(librosa.amplitude_to_db(np.abs(D), ref=rp, top_db=VISUAL_RANGE_DB), 
                         y_axis='log', x_axis='time', ax=ax[0])
ax[0].set(title='Original Spectrogram')
ax[0].label_outer()

# Harmonic
librosa.display.specshow(librosa.amplitude_to_db(np.abs(D_harmonic4), ref=rp), 
                         y_axis='log', x_axis='time', ax=ax[1])
ax[1].set(title='Harmonic (margin=4)')
ax[1].label_outer()

# Percussive
librosa.display.specshow(librosa.amplitude_to_db(np.abs(D_percussive4), ref=rp, top_db=VISUAL_RANGE_DB), 
                         y_axis='log', x_axis='time', ax=ax[2])
ax[2].set(title='Percussive (margin=4)')
ax[2].label_outer()

# Residual
librosa.display.specshow(librosa.amplitude_to_db(np.abs(D_residual4), ref=rp, top_db=VISUAL_RANGE_DB), 
                         y_axis='log', x_axis='time', ax=ax[3])
ax[3].set(title='Residual / "Air" (margin=4)')
ax[3].label_outer()


plt.tight_layout()
plt.show()

# 5. Invert STFT back to time-domain audio
y_harmonic4 = librosa.istft(D_harmonic4, length=len(y))
y_percussive4 = librosa.istft(D_percussive4, length=len(y))
y_residual4 = librosa.istft(D_residual4, length=len(y))

# 6. Save the audio to disk
sf.write('piano_harmonic_margin4.wav', y_harmonic4, sr)
sf.write('piano_percussive_margin4.wav', y_percussive4, sr)
sf.write('piano_residual_margin4.wav', y_residual4, sr)

print("Processing complete! Separated audio files saved successfully.")