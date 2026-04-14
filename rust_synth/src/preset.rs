use nih_plug::prelude::{Param, ParamSetter};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

use crate::params::params::{MidnightParams, SpectralShape};
use crate::sampler::OfflineSmsParams;
use crate::utility::apply_offline_params;

// ---------------------------
// Preset Data Model
// ---------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    /// The core DSP parameters (reused from the offline sampler)
    pub engine: OfflineSmsParams,

    /// Live-only parameters (not used in offline sampling)
    pub gain: f32,
    pub frequency: f32,
    pub use_midi: bool,
}

impl Default for Preset {
    fn default() -> Self {
        // Create a temporary MidnightParams to grab defaults using the utility function
        let default_params = MidnightParams::default();
        let default_engine = apply_offline_params(&default_params);

        Self {
            engine: default_engine,
            gain: default_params.gain.value(),
            frequency: default_params.frequency.value(),
            use_midi: default_params.use_midi.value(),
        }
    }
}

// ---------------------------
// Serialization
// ---------------------------

pub fn preset_from_file(path: impl AsRef<Path>) -> Result<Preset, String> {
    let s = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str::<Preset>(&s).map_err(|e| e.to_string())
}

pub fn preset_to_file(path: impl AsRef<Path>, preset: &Preset) -> Result<(), String> {
    let s = serde_json::to_string_pretty(preset).map_err(|e| e.to_string())?;
    fs::write(path, s).map_err(|e| e.to_string())
}

// ---------------------------
// Host Interaction
// ---------------------------

/// Helper to set a float parameter from a plain value
fn set_f32(setter: &ParamSetter, p: &impl Param<Plain = f32>, v: f32) {
    setter.set_parameter_normalized(p, p.preview_normalized(v));
}

/// Helper to set an int parameter from a plain value
fn set_i32(setter: &ParamSetter, p: &impl Param<Plain = i32>, v: i32) {
    setter.set_parameter_normalized(p, p.preview_normalized(v));
}

/// Helper to set an enum parameter from a plain value
fn set_enum(setter: &ParamSetter, p: &impl Param<Plain = SpectralShape>, v: SpectralShape) {
    setter.set_parameter_normalized(p, p.preview_normalized(v));
}

/// Helper to set a bool parameter from a plain value
fn set_bool(setter: &ParamSetter, p: &impl Param<Plain = bool>, v: bool) {
    setter.set_parameter_normalized(p, p.preview_normalized(v));
}

/// Apply a Preset object to the live plugin parameters
pub fn apply_preset(setter: &ParamSetter, params: &MidnightParams, p: &Preset) {
    // 1. Apply Global / Live Params
    set_f32(setter, &params.gain, p.gain);
    set_f32(setter, &params.frequency, p.frequency);
    set_bool(setter, &params.use_midi, p.use_midi);

    // 2. Apply Engine Params 
    let e = &p.engine;

    // --- Sines ---
    set_enum(setter, &params.sines.shape, e.sines_spectral_shape);
    set_f32(setter, &params.sines.thickness, e.thickness);
    set_f32(setter, &params.sines.inharmonicity, e.inharmonicity);
    set_i32(setter, &params.sines.warp_mode, e.warp_mode);
    set_f32(setter, &params.sines.warp_amount, e.warp_amount);

    // --- Noise ---
    set_f32(setter, &params.noise.level, e.noise_level);
    set_f32(setter, &params.noise.color, e.noise_color);
    set_i32(setter, &params.noise.noise_type, e.noise_type);

    // --- Transients ---
    set_f32(setter, &params.transient.level, e.trans_level);
    set_f32(setter, &params.transient.decay, e.trans_decay);
    set_i32(setter, &params.transient.transient_type, e.transient_type);

    // --- ADSR ---
    set_f32(setter, &params.adsr.attack, e.global_attack);
    set_f32(setter, &params.adsr.decay, e.global_decay);
    set_f32(setter, &params.adsr.sustain, e.global_sustain);
    set_f32(setter, &params.adsr.release, e.global_release);

    set_f32(setter, &params.adsr.decay_amount, e.decay_amount);
}

/// Create a Preset object from the current live plugin parameters
pub fn snapshot_preset(params: &MidnightParams) -> Preset {
    let engine_state = apply_offline_params(params);

    Preset {
        engine: engine_state,
        gain: params.gain.value(),
        frequency: params.frequency.value(),
        use_midi: params.use_midi.value(),
    }
}