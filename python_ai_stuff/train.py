import torch
import torch.nn as nn
import torchaudio
import pandas as pd
import os
import warnings
import numpy as np
import matplotlib.pyplot as plt
from torch.utils.data import Dataset, DataLoader
from tqdm import tqdm
from sklearn.model_selection import train_test_split
from math import inf

warnings.filterwarnings("ignore", category=UserWarning, module="torchaudio")

# --- CONFIGURATION ---
SEED = 42
SAMPLE_RATE = 22050
DURATION_SEC = 1.5
TARGET_SAMPLES = int(SAMPLE_RATE * DURATION_SEC) 

# --- NEURAL NETWORK (Streamlined for Mel Spectrograms) ---
class AudioCNN(nn.Module):
    def __init__(self):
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
            # Preserve 16 frequency bins to actually "see" the harmonic structure
            nn.AdaptiveAvgPool2d((16, 4)) 
        )
        
        self.shared_head = nn.Sequential(
            nn.Flatten(),
            # 512 channels * 16 freq bins * 4 time bins = 32768
            nn.Linear(32768, 256), 
            nn.ReLU(),
            nn.Dropout(0.3),
            nn.Linear(256, 128),
            nn.ReLU(),
            nn.Dropout(0.3)
        )
        
        # --- THE MULTI-HEAD SETUP ---
        self.head_cont = nn.Linear(128, 12)
        self.head_shape = nn.Linear(128, 9)
        self.head_warp = nn.Linear(128, 5)   
        self.head_noise = nn.Linear(128, 4)  
        self.head_trans = nn.Linear(128, 5)  

    def forward(self, x):
        x = self.features(x)
        x = self.shared_head(x)
        return {
            'cont': self.head_cont(x),
            'shape': self.head_shape(x),
            'warp': self.head_warp(x),
            'noise': self.head_noise(x),
            'trans': self.head_trans(x)
        }

# --- DATASET (Single Mel Spectrogram) ---
class SynthDataset(Dataset):
    def __init__(self, df, root):
        self.df = df.reset_index(drop=True)
        self.root = root
        
        self.cat_cols = ['shape_idx', 'warp_mode', 'noise_type', 'trans_type']
        self.cont_cols = [
            "thickness", "inharmonicity", "warp_amount", "noise_level", 
            "noise_color", "trans_level", "trans_decay", "attack", 
            "decay", "sustain", "release", "decay_amount"
        ]
        
        # The ultimate audio feature extractor: 128 Mel bands
        self.mel_spec = torchaudio.transforms.MelSpectrogram(
            sample_rate=SAMPLE_RATE,
            n_fft=1024,
            hop_length=256,
            n_mels=128,
            power=2.0
        )
        self.amp_to_db = torchaudio.transforms.AmplitudeToDB(stype='power', top_db=80.0)

    def __len__(self):
        return len(self.df)

    def __getitem__(self, idx):
        row = self.df.iloc[idx]
        path = os.path.join(self.root, row['filename'])
        try:
            wave, sr = torchaudio.load(path)
        except Exception:
            wave = torch.zeros(1, TARGET_SAMPLES)

        if wave.shape[0] > 1: wave = wave.mean(0, keepdim=True)
        current_len = wave.shape[1]

        if current_len < TARGET_SAMPLES:
            wave = nn.functional.pad(wave, (0, TARGET_SAMPLES - current_len))
        elif current_len > TARGET_SAMPLES:
            wave = wave[:, :TARGET_SAMPLES]

        # Calculate Mel Spectrogram (Output shape roughly [1, 128, 130])
        m_spec = self.mel_spec(wave)
        m_spec_db = self.amp_to_db(m_spec)
        
        # Normalize to 0.0 - 1.0 (assuming -80dB to 0dB range)
        m_spec_norm = (m_spec_db + 80.0) / 80.0
        
        cat_targets = torch.tensor(row[self.cat_cols].values.astype(np.int64))
        cont_targets = torch.tensor(row[self.cont_cols].values.astype(np.float32))

        # No interpolation needed! Returns exactly 1 channel.
        return m_spec_norm, cont_targets, cat_targets, row['filename']

# --- MAIN ---
if __name__ == "__main__":
    DATASET_FOLDER = "./test_10000" 
    BATCH_SIZE = 64
    EPOCHS = 15
    LR = 1e-4          
    WEIGHT_DECAY = 1e-4

    device = "cuda" if torch.cuda.is_available() else "cpu"
    print(f"Using device: {device}")
    
    csv_path = os.path.join(DATASET_FOLDER, "dataset.csv")
    df = pd.read_csv(csv_path)

    train_df, val_df = train_test_split(df, test_size=0.1, random_state=SEED)
    train_dataset = SynthDataset(train_df, DATASET_FOLDER)
    val_dataset = SynthDataset(val_df, DATASET_FOLDER)

    train_loader = DataLoader(train_dataset, batch_size=BATCH_SIZE, shuffle=True, num_workers=4, pin_memory=True)
    val_loader = DataLoader(val_dataset, batch_size=BATCH_SIZE, shuffle=False, num_workers=4, pin_memory=True)

    model = AudioCNN().to(device)
    optimizer = torch.optim.AdamW(model.parameters(), lr=LR, weight_decay=WEIGHT_DECAY)
    
    criterion_cont = nn.L1Loss()             
    criterion_ce = nn.CrossEntropyLoss()     

    train_losses, val_losses = [], []
    best_val_loss = inf

    print(f"Starting Training on {len(train_df)} training samples and {len(val_df)} validation samples...")
    for epoch in range(EPOCHS):
        model.train()
        total_train_loss = 0.0
        pbar = tqdm(train_loader, desc=f"Epoch {epoch+1}/{EPOCHS}")
        
        for x, y_cont, y_cat, _ in pbar:
            x = x.to(device)
            y_cont = y_cont.to(device)
            y_cat = y_cat.to(device)
            
            optimizer.zero_grad()
            preds = model(x)
            
            # Calculate individual losses
            loss_cont = criterion_cont(preds['cont'], y_cont)
            loss_shape = criterion_ce(preds['shape'], y_cat[:, 0])
            loss_warp  = criterion_ce(preds['warp'], y_cat[:, 1])
            loss_noise = criterion_ce(preds['noise'], y_cat[:, 2])
            loss_trans = criterion_ce(preds['trans'], y_cat[:, 3])
            
            # THE FIX: Penalize wrong shapes massively (x10), and keep continuous sliders balanced (x2)
            loss = (2.0 * loss_cont) + (10.0 * loss_shape) + loss_warp + loss_noise + loss_trans
            
            loss.backward()
            optimizer.step()
            total_train_loss += loss.item()
        
        avg_train_loss = total_train_loss / len(train_loader)
        train_losses.append(avg_train_loss)

        # --- VALIDATION ---
        model.eval()
        val_loss_sum = 0.0
        correct_shapes = 0
        total_samples = 0

        with torch.no_grad():
            for x, y_cont, y_cat, _ in val_loader:
                x = x.to(device)
                y_cont = y_cont.to(device)
                y_cat = y_cat.to(device)
                
                preds = model(x)
                
                l_cont = criterion_cont(preds['cont'], y_cont)
                l_shape = criterion_ce(preds['shape'], y_cat[:, 0])
                l_warp  = criterion_ce(preds['warp'], y_cat[:, 1])
                l_noise = criterion_ce(preds['noise'], y_cat[:, 2])
                l_trans = criterion_ce(preds['trans'], y_cat[:, 3])
                
                val_loss_sum += ((2.0 * l_cont) + (10.0 * l_shape) + l_warp + l_noise + l_trans).item()
                
                shape_predictions = torch.argmax(preds['shape'], dim=1)
                correct_shapes += (shape_predictions == y_cat[:, 0]).sum().item()
                total_samples += y_cat.size(0)

        avg_val_loss = val_loss_sum / len(val_loader)
        shape_accuracy = (correct_shapes / total_samples) * 100
        val_losses.append(avg_val_loss)

        print(f"Ep {epoch+1} | Train Loss: {avg_train_loss:.4f} | Val Loss: {avg_val_loss:.4f} | Shape Acc: {shape_accuracy:.2f}%")
        
        if avg_val_loss < best_val_loss:
            best_val_loss = avg_val_loss
            torch.save(model.state_dict(), "ai_plugin_model.pth")
            print("--> Best Model Saved")

    # --- PLOTTING SECTION ---
    print("Generating training plots...")
    epochs_range = range(1, EPOCHS + 1)
    plt.figure(figsize=(10, 5))

    plt.plot(epochs_range, train_losses, label='Train Total Loss')
    plt.plot(epochs_range, val_losses, label='Val Total Loss')
    plt.title('Training & Validation Loss (Combined CE + L1)')
    plt.xlabel('Epochs')
    plt.ylabel('Loss')
    plt.legend()
    plt.grid(True)

    plt.tight_layout()
    plt.savefig('training_metrics.png')
    print("Final plots saved to 'training_metrics.png'. Training Complete.")