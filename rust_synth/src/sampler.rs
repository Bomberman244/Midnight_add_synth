use crate::audio::engine::AudioEngine;
use crate::params::params::SpectralShape;
use hound::{SampleFormat, WavSpec};
use rand::rngs::OsRng;
use rand::{Rng, SeedableRng, TryRngCore, rngs::StdRng};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

const EXPORT_SAMPLE_RATE: u32 = 22050;
const EXPORT_DURATION_SEC: f32 = 1.5;
const NOTE_OFF_SEC: f32 = 1.0;
const CONTROL_RATE_BLOCK_SIZE: usize = 64;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OfflineSmsParams {
    // Sines
    pub sines_spectral_shape: SpectralShape,
    pub thickness: f32,
    pub inharmonicity: f32,
    pub warp_mode: i32,
    pub warp_amount: f32,

    // Noise
    pub noise_level: f32,
    pub noise_color: f32,
    pub noise_type: i32,

    // Transients
    pub trans_level: f32,
    pub trans_decay: f32,
    #[serde(alias = "trans_type")]
    pub transient_type: i32,

    // Global ADSR
    #[serde(alias = "attack")]
    pub global_attack: f32,
    #[serde(alias = "decay")]
    pub global_decay: f32,
    #[serde(alias = "sustain")]
    pub global_sustain: f32,
    #[serde(alias = "release")]
    pub global_release: f32,

    pub decay_amount: f32,
}

pub fn random_sms_params(seed: u64) -> OfflineSmsParams {
    let mut rng = StdRng::seed_from_u64(seed);

    let shapes = [
        SpectralShape::Sawtooth, // 0
        SpectralShape::Square,   // 1
        SpectralShape::Pulse,    // 2
        SpectralShape::Organ,    // 3
        SpectralShape::Sine,     // 4
        SpectralShape::Acid,     // 5
        SpectralShape::Glass,    // 6
        SpectralShape::Piano,    // 7
        SpectralShape::Empty,    // 8
    ];

    // Roll a 9-sided die: 0 through 8
    let archetype = rng.random_range(0..9);
    let shape_idx = archetype;

    // Generate sensible baseline defaults
    let mut attack = rng.random_range(0.0..=0.5);
    let mut decay = rng.random_range(0.1..=0.7);
    let mut sustain = rng.random_range(0.0..=1.0);
    let mut release = rng.random_range(0.1..=0.7);

    let mut trans_level = rng.random_range(0.0..=0.5);
    let mut noise_level = rng.random_range(0.0..=0.3);
    let mut decay_amount = rng.random_range(0.0..=1.0);

    let mut inharmonicity = rng.random_range(0.0..=0.05); // Mostly harmonic by default
    let mut warp_amount = rng.random_range(0.0..=0.5);

    // Override defaults based on the specific acoustic needs of the shape
    match archetype {
        0 => {
            // Sawtooth: Great for pads, brass, and big synth leads
            attack = rng.random_range(0.05..=0.6);
            sustain = rng.random_range(0.4..=1.0);
            trans_level = rng.random_range(0.0..=0.2);
        },
        1 => {
            // Square: Hollow basses, clarinets, classic woodwinds
            attack = rng.random_range(0.0..=0.1);
            sustain = rng.random_range(0.3..=0.8);
            trans_level = rng.random_range(0.1..=0.4);
        },
        2 => {
            // Pulse: Snappy, reedy plucks and harpsichords
            attack = rng.random_range(0.0..=0.02);
            decay = rng.random_range(0.1..=0.4);
            sustain = rng.random_range(0.0..=0.1);
            release = rng.random_range(0.1..=0.3);
            trans_level = rng.random_range(0.5..=0.9);
        },
        3 => {
            // Organ: Stepped, glassy, very steady
            attack = rng.random_range(0.0..=0.05);
            sustain = rng.random_range(0.8..=1.0);
            inharmonicity = 0.0;
        },
        4 => {
            // Sine: Sub basses, pure tones, 808s
            attack = rng.random_range(0.01..=0.1);
            decay = rng.random_range(0.3..=0.8);
            noise_level = rng.random_range(0.0..=0.1);
            inharmonicity = 0.0;
        },
        5 => {
            // Acid: Aggressive, resonant, sweeps
            attack = rng.random_range(0.0..=0.1);
            sustain = rng.random_range(0.1..=0.6);
            warp_amount = rng.random_range(0.4..=1.0);
            noise_level = rng.random_range(0.2..=0.6);
        },
        6 => {
            // Glass: No fundamental, high frequencies (Bells, ethereal pads)
            attack = rng.random_range(0.1..=0.7);
            decay = rng.random_range(0.4..=0.9);
            sustain = rng.random_range(0.2..=0.8);
            release = rng.random_range(0.4..=0.9);
            inharmonicity = rng.random_range(0.05..=0.15);
        },
        7 => {
            // Piano: Natural acoustic curve
            attack = rng.random_range(0.0..=0.05);
            decay = rng.random_range(0.3..=0.7);
            sustain = rng.random_range(0.0..=0.3);
            trans_level = rng.random_range(0.3..=0.7);
            decay_amount = rng.random_range(0.5..=0.9);
        },
        8 => {
            // Empty: Absolute zero sines. Relies entirely on noise/transient (Drums/Percussion)
            attack = rng.random_range(0.0..=0.02);
            decay = rng.random_range(0.05..=0.3);
            sustain = 0.0;
            release = rng.random_range(0.05..=0.3);
            trans_level = rng.random_range(0.7..=1.0);
            noise_level = rng.random_range(0.5..=1.0);
        },
        _ => unreachable!(),
    }

    OfflineSmsParams {
        sines_spectral_shape: shapes[shape_idx],

        thickness: rng.random_range(0.0..=1.0),
        inharmonicity,

        warp_mode: rng.random_range(0..5),
        warp_amount,

        noise_level,
        noise_color: rng.random_range(0.0..=1.0),
        noise_type: rng.random_range(0..4),

        trans_level,
        trans_decay: rng.random_range(0.0..=1.0),
        transient_type: rng.random_range(0..5),

        global_attack: attack,
        global_decay: decay,
        global_sustain: sustain,
        global_release: release,

        decay_amount,
    }
}

pub fn generate_dataset(
    out_dir: impl AsRef<Path>,
    count: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = out_dir.as_ref();
    std::fs::create_dir_all(out_dir)?;

    let csv_path = out_dir.join("dataset.csv");
    let file = File::create(csv_path)?;
    let mut csv_writer = BufWriter::with_capacity(1024 * 1024, file);

    writeln!(
        csv_writer,
        "filename,\
shape_idx,thickness,inharmonicity,warp_mode,warp_amount,\
noise_level,noise_color,noise_type,\
trans_level,trans_decay,trans_type,\
attack,decay,sustain,release,decay_amount"
    )?;

    println!("Phase 1: Generating parameters for {} samples...", count);

    let mut tasks = Vec::with_capacity(count);
    let mut seed_rng = OsRng;

    for i in 0..count {
        let seed = seed_rng.try_next_u64().unwrap();
        let p = random_sms_params(seed);
        let filename = format!("sample_{:05}.wav", i);

        let shape_idx = p.sines_spectral_shape as usize;

        writeln!(
            csv_writer,
            "{},{},{:.2},{:.2},{},{:.2},{:.2},{:.2},{},{:.2},{:.2},{},{:.2},{:.2},{:.2},{:.2},{:.2}",
            filename,
            shape_idx,
            p.thickness,
            p.inharmonicity,
            p.warp_mode,
            p.warp_amount,
            p.noise_level,
            p.noise_color,
            p.noise_type,
            p.trans_level,
            p.trans_decay,
            p.transient_type,
            p.global_attack,
            p.global_decay,
            p.global_sustain,
            p.global_release,
            p.decay_amount
        )?;

        tasks.push((out_dir.to_path_buf(), filename, p));
    }
    csv_writer.flush()?;

    println!("Phase 2: Rendering audio (Parallel)...");

    tasks.par_iter().for_each(|(dir, filename, p)| {
        let wav_path = dir.join(filename);
        if let Err(e) = sample_audio_offline(
            &wav_path,
            EXPORT_SAMPLE_RATE as f32,
            EXPORT_DURATION_SEC,
            NOTE_OFF_SEC,
            p,
        ) {
            eprintln!("Failed to render {}: {}", filename, e);
        }
    });

    Ok(())
}

pub fn sample_audio_offline<P: AsRef<Path>>(
    path: P,
    sample_rate: f32,
    total_duration_sec: f32,
    note_off_at_sec: f32,
    offline_p: &OfflineSmsParams,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = AudioEngine::default();
    engine.sample_rate = sample_rate;
    engine.reset();

    engine.note_on(offline_p, 57, 1.0);

    let spec = WavSpec {
        channels: 2,
        sample_rate: sample_rate as u32,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let file = File::create(path)?;
    let buf_writer = BufWriter::with_capacity(64 * 1024, file);
    let mut writer = hound::WavWriter::new(buf_writer, spec)?;

    let total_samples = (sample_rate * total_duration_sec) as usize;
    let note_off_sample = (sample_rate * note_off_at_sec) as usize;

    let mut block_counter = 0;
    engine.prepare_block(offline_p);

    let scale = i16::MAX as f32 * 0.95;

    for i in 0..total_samples {
        if i == note_off_sample {
            engine.note_off(57);
        }

        if block_counter >= CONTROL_RATE_BLOCK_SIZE {
            engine.prepare_block(offline_p);
            block_counter = 0;
        }
        block_counter += 1;

        let (l, r) = engine.process_sample(offline_p);

        let l_int = (l.clamp(-1.0, 1.0) * scale) as i16;
        let r_int = (r.clamp(-1.0, 1.0) * scale) as i16;

        writer.write_sample(l_int)?;
        writer.write_sample(r_int)?;
    }

    writer.finalize()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_100000_samples() {
        let output_dir = "test_10000";
        let count = 10000;

        println!("Starting Dataset Generation Test...");
        println!("Target: {} samples in directory '{}'", count, output_dir);

        let result = generate_dataset(output_dir, count);

        assert!(
            result.is_ok(),
            "Dataset generation failed: {:?}",
            result.err()
        );

        println!(
            "Success! Check the '{}' folder to hear your synth and view the CSV.",
            output_dir
        );
    }
}
