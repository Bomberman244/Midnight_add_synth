use std::sync::Arc;

use nih_plug_vizia::vizia::prelude::*;

use nih_plug::{
    formatters,
    params::{BoolParam, EnumParam, FloatParam, IntParam, Params}, // Added Enum and EnumParam
    prelude::{Enum, FloatRange, IntRange, SmoothingStyle},
};
use nih_plug_vizia::{ViziaState, vizia::binding::Lens};
use serde::{Deserialize, Serialize};

use crate::editor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum SpectralShape {
    #[name = "Sawtooth"]
    Sawtooth,
    #[name = "Square"]
    Square,
    #[name = "Pulse"]
    Pulse,
    #[name = "Organ"]
    Organ,
    #[name = "Sine"]
    Sine,
    #[name = "Acid"]
    Acid,
    #[name = "Glass"]
    Glass,
    #[name = "Piano"]
    Piano,
    #[name = "Empty"]
    Empty,
}
// --- Nested Parameter Groups ---

#[derive(Params)]
pub struct SineParams {
    #[id = "shape"]
    pub shape: EnumParam<SpectralShape>,

    #[id = "thickness"]
    pub thickness: FloatParam,

    #[id = "inharmonicity"]
    pub inharmonicity: FloatParam,

    #[id = "warp_mode"]
    pub warp_mode: IntParam,

    #[id = "warp_amount"]
    pub warp_amount: FloatParam,
}

#[derive(Params)]
pub struct NoiseParams {
    #[id = "noise_level"]
    pub level: FloatParam,

    #[id = "noise_color"]
    pub color: FloatParam, // 0.4 = Pink/Neutral (Your analysis)

    #[id = "noise_type"]
    pub noise_type: IntParam,
}

#[derive(Params)]
pub struct TransientParams {
    #[id = "trans_level"]
    pub level: FloatParam,

    #[id = "trans_decay"]
    pub decay: FloatParam,

    #[id = "trans_type"]
    pub transient_type: IntParam,
}

#[derive(Params)]
pub struct AdsrParams {
    #[id = "attack"]
    pub attack: FloatParam,

    #[id = "decay"]
    pub decay: FloatParam,

    #[id = "sustain"]
    pub sustain: FloatParam,

    #[id = "release"]
    pub release: FloatParam,

    #[id = "env value"]
    pub env_val: FloatParam,

    #[id = "decay_amount"]
    pub decay_amount: FloatParam,
}

// --- Main Struct ---

#[derive(Params, Lens)]
pub struct MidnightParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<ViziaState>,

    // Global Controls
    #[id = "gain"]
    pub gain: FloatParam,

    #[id = "freq"]
    pub frequency: FloatParam, // Kept this if you want manual testing, though MIDI usually overrides it

    #[id = "use_midi"]
    pub use_midi: BoolParam,

    // The SMS Physics Groups
    #[nested(group = "Sines (Harmonics)")]
    pub sines: SineParams,

    #[nested(group = "Noise (Residual)")]
    pub noise: NoiseParams,

    #[nested(group = "Transient (Impact)")]
    pub transient: TransientParams,

    #[nested(group = "Envelope (ADSR)")]
    pub adsr: AdsrParams,
}

impl Default for MidnightParams {
    fn default() -> Self {
        Self {
            editor_state: editor::default_state(),

            // --- Globals ---
            gain: FloatParam::new(
                "Output Gain",
                -10.0,
                FloatRange::Linear {
                    min: -60.0,
                    max: 0.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(3.0))
            .with_step_size(0.01)
            .with_unit(" dB"),

            frequency: FloatParam::new(
                "Frequency",
                440.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 20_000.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_value_to_string(formatters::v2s_f32_hz_then_khz(2)),

            use_midi: BoolParam::new("Use MIDI", true),

            // --- Sines ---
            sines: SineParams {
                shape: EnumParam::new("Spectral Shape", SpectralShape::Sawtooth),

                thickness: FloatParam::new(
                    "Thickness",
                    0.0,
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),

                inharmonicity: FloatParam::new(
                    "Inharmonicity",
                    0.0,
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),

                warp_mode: IntParam::new("Warp Mode", 0, IntRange::Linear { min: 0, max: 3 }),

                warp_amount: FloatParam::new(
                    "Warp Amount",
                    0.0,
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),
            },

            noise: NoiseParams {
                level: FloatParam::new(
                    "Noise Lvl",
                    0.06, // Set to 0.06 based on your analysis
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01), // Finer resolution for low levels

                color: FloatParam::new(
                    "Noise Color",
                    0.4, // ~1200Hz (Pink Noise) based on your analysis
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),

                noise_type: IntParam::new("Noise Type", 0, IntRange::Linear { min: 0, max: 3 }),
            },

            // --- Transient ---
            transient: TransientParams {
                level: FloatParam::new(
                    "Trans. Lvl",
                    0.08, // Set to 0.08 based on your analysis
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),

                decay: FloatParam::new(
                    "Trans. Decay",
                    0.1, // Default 100ms
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),

                transient_type: IntParam::new("Type", 0, IntRange::Linear { min: 0, max: 4 }),
            },

            // --- Envelope ---
            adsr: AdsrParams {
                attack: FloatParam::new("Attack", 0.1, FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_unit(" s")
                    .with_step_size(0.01),

                decay: FloatParam::new("Decay", 0.2, FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_unit(" s")
                    .with_step_size(0.01),

                sustain: FloatParam::new("Sustain", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_step_size(0.01),

                release: FloatParam::new("Release", 0.1, FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_unit(" s")
                    .with_step_size(0.01),

                env_val: FloatParam::new(
                    "Env Value",
                    0.0,
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),

                decay_amount: FloatParam::new(
                    "Decay Amount",
                    0.0,
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                )
                .with_step_size(0.01),
            },
        }
    }
}
