/*use clap::Parser;
use hound::{SampleFormat, WavSpec};
use std::fs::File;
use std::io::BufWriter;

// Import from your library
// IMPORTANT: Replace 'midnight' with your actual crate name from Cargo.toml
use add_synth::audio::engine::AudioEngine;
use add_synth::params::params::SpectralShape;
use add_synth::sampler::OfflineSmsParams;

// --- Constants (Must match sampler.rs) ---
const EXPORT_SAMPLE_RATE: u32 = 22050;
const EXPORT_DURATION_SEC: f32 = 1.5;
const NOTE_OFF_SEC: f32 = 1.0;
const RENDER_BLOCK_SIZE: usize = 32;

#[derive(Parser, Debug)]
#[command(author, version, about = "Headless Synth Renderer")]
struct Args {
    /// Output filename
    #[arg(short, long)]
    output: String,

    // --- Sines ---
    #[arg(long, default_value_t = 0.0)]
    sines_brightness: f32,
    #[arg(long, default_value_t = 0.0)]
    sines_damping: f32,
    #[arg(long, default_value_t = 0.0)]
    sines_inharmonicity: f32,
    #[arg(long, default_value_t = 0.0)]
    sines_detune: f32,
    #[arg(long, default_value_t = 0.0)]
    sines_even_odd: f32,
    #[arg(long, default_value_t = 0)]
    sines_spectral_shape: u8, // 0=Natural, 1=Resonant, 2=Hollow, 3=Comb
    #[arg(long, default_value_t = 0.0)]
    sines_morph: f32,

    // --- Noise ---
    #[arg(long, default_value_t = 0.0)]
    noise_level: f32,
    #[arg(long, default_value_t = 0.0)]
    noise_color: f32,
    #[arg(long, default_value_t = 0.0)]
    noise_stereo_width: f32,
    #[arg(long, default_value_t = 1.0)]
    noise_pitch_tracking: f32,

    // --- Transient ---
    #[arg(long, default_value_t = 0.0)]
    trans_level: f32,
    #[arg(long, default_value_t = 0.0)]
    trans_color: f32,
    #[arg(long, default_value_t = 0.0)]
    trans_hardness: f32,
    #[arg(long, default_value_t = 1.0)]
    trans_pitch_tracking: f32,
    #[arg(long, default_value_t = 0.0)]
    trans_decay: f32,

    // --- ADSR ---
    #[arg(long, default_value_t = 0.0)]
    global_attack: f32,
    #[arg(long, default_value_t = 0.0)]
    global_decay: f32,
    #[arg(long, default_value_t = 0.0)]
    global_sustain: f32,
    #[arg(long, default_value_t = 0.0)]
    global_release: f32,

    // --- Body ---
    #[arg(long, default_value_t = 1.0)]
    body_resonance_mix: f32,
    #[arg(long, default_value_t = 1.0)]
    body_size: f32,
}

fn main() {
    let args = Args::parse();

    // 1. Map Integers to Enums
    let shape = match args.sines_spectral_shape {
        0 => SpectralShape::Natural,
        1 => SpectralShape::Resonant,
        2 => SpectralShape::Hollow,
        _ => SpectralShape::Comb,
    };

    // 2. Build Params Struct
    let params = OfflineSmsParams {
        sines_brightness: args.sines_brightness,
        sines_damping: args.sines_damping,
        sines_inharmonicity: args.sines_inharmonicity,
        sines_detune: args.sines_detune,
        sines_even_odd: args.sines_even_odd,
        sines_spectral_shape: shape,
        sines_morph: args.sines_morph,

        noise_level: args.noise_level,
        noise_color: args.noise_color,
        noise_stereo_width: args.noise_stereo_width,
        noise_pitch_tracking: args.noise_pitch_tracking,

        trans_level: args.trans_level,
        trans_color: args.trans_color,
        trans_hardness: args.trans_hardness,
        trans_pitch_tracking: args.trans_pitch_tracking,
        trans_decay: args.trans_decay,

        global_attack: args.global_attack,
        global_decay: args.global_decay,
        global_sustain: args.global_sustain,
        global_release: args.global_release,

        body_resonance_mix: args.body_resonance_mix,
        body_size: args.body_size,
    };

    // 3. Setup Audio Engine
    let mut engine = AudioEngine::default();
    engine.sample_rate = EXPORT_SAMPLE_RATE as f32;
    engine.reset();

    // Trigger Note (Same fixed velocity as sampler.rs: 0.6)
    engine.note_on(&params, 57, 0.5);

    // 4. Setup Wav Writer
    let spec = WavSpec {
        channels: 2,
        sample_rate: EXPORT_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let file = File::create(&args.output).expect("Failed to create output file");
    let buf_writer = BufWriter::new(file);
    let mut writer = hound::WavWriter::new(buf_writer, spec).expect("Failed to create wav writer");

    let total_samples = (EXPORT_SAMPLE_RATE as f32 * EXPORT_DURATION_SEC) as usize;
    let note_off_sample = (EXPORT_SAMPLE_RATE as f32 * NOTE_OFF_SEC) as usize;

    // Scale for 16-bit int
    let scale = i16::MAX as f32 * 0.95;

    engine.prepare_block(&params);

    // 5. Render Loop
    for i in 0..total_samples {
        if i == note_off_sample {
            engine.note_off(&params, 57);
        }

        if i % RENDER_BLOCK_SIZE == 0 {
            engine.prepare_block(&params);
        }

        let (l, r) = engine.process_sample(&params);

        let l_int = (l.clamp(-1.0, 1.0) * scale) as i16;
        let r_int = (r.clamp(-1.0, 1.0) * scale) as i16;

        writer.write_sample(l_int).unwrap();
        writer.write_sample(r_int).unwrap();
    }

    writer.finalize().unwrap();
}
*/
fn main() {}
