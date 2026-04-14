import numpy as np
import matplotlib.pyplot as plt
import librosa

# 1. Load the audio file (replace 'piano.wav' with your file path)
# sr=None preserves the original sample rate of the file
y, sr = librosa.load('test_v2.wav', sr=None)

# 2. Compute the Short-Time Fourier Transform (STFT)
D = librosa.stft(y)

# 3. Convert the amplitude to a Decibel (dB) scale
# ref=np.max sets the loudest part of the audio to 0 dB
S_db = librosa.amplitude_to_db(np.abs(D), ref=np.max)

# 4. Create the plot
plt.figure(figsize=(10, 6))

# specshow automatically handles the x (time) and y (frequency) axes
img = librosa.display.specshow(S_db, 
                               x_axis='time', 
                               y_axis='log', 
                               sr=sr, 
                               cmap='magma') # 'magma' is great for high contrast

# 5. Add labels and colorbar
plt.colorbar(img, format="%+2.0f dB")
plt.title('Standard Audio Spectrogram')
plt.xlabel('Time (seconds)')
plt.ylabel('Frequency (Hz)')

plt.ylim(0, 10000)

# 6. Display the plot
plt.tight_layout()
plt.show()