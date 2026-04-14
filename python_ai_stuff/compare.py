import torch
import numpy as np
import os

# 1. Put your actual file names here!
MODEL_FILES = {
    "10k_model": "ai_plugin_model_10000.pth", # Change this if needed
    "100k_model": "ai_plugin_model_100000_40.pth", # Change this if needed
    "300k_model": "ai_plugin_model_300000_v2.pth" # Change this if needed
}

# 2. We will look at 3 important parts of the AI's brain:
LAYERS_TO_CHECK = [
    "features.0.0.weight",   # The very first layer (What it sees first in the audio)
    "shared_head.1.weight",  # The big connection layer (How it processes the visual features)
    "head_shape.weight"      # The final output layer for the oscillator shape
]

print("Starting analysis...\n")

for model_name, file_path in MODEL_FILES.items():
    if not os.path.exists(file_path):
        print(f"--- Skipping {model_name}: File '{file_path}' not found! ---")
        continue

    try:
        # Load the weights into CPU memory
        state_dict = torch.load(file_path, map_location="cpu", weights_only=True)
        print(f"=== {model_name} ===")

        for layer in LAYERS_TO_CHECK:
            if layer in state_dict:
                # Get the raw numbers and convert to numpy
                weights = state_dict[layer].float().numpy()

                # Calculate the statistics
                w_mean = np.mean(weights)
                w_std = np.std(weights)
                w_min = np.min(weights)
                w_max = np.max(weights)
                l2_norm = np.linalg.norm(weights)

                print(f"Layer: {layer}")
                print(f"  Mean    : {w_mean:.6f}")
                print(f"  Std Dev : {w_std:.6f}")
                print(f"  Min/Max : {w_min:.6f} to {w_max:.6f}")
                print(f"  L2 Norm : {l2_norm:.2f}")
                print("-" * 30)
            else:
                print(f"Layer {layer} not found. Did you change the architecture?")
        print("\n")

    except Exception as e:
        print(f"Error loading {model_name}: {e}")

print("Analysis complete! Copy this output and give it to the AI.")