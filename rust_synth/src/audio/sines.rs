use crate::audio::shapes::calculate_partial_gain;
use crate::audio::voice::Voice;
use crate::params::params::SpectralShape;
use std::f32::consts::TAU;

const GAIN_THRESHOLD: f32 = 0.0001;
const INHARMONICITY_SCALAR: f32 = 0.005;

#[inline(always)]
pub(crate) fn update_spectrum_for_voice(
    voice: &mut Voice,
    sample_rate: f32,
    shape: SpectralShape,
    inharmonicity: f32,
    env_val: f32,
    decay_amount: f32,
    warp_mode: i32,
    warp_amount: f32,
) {
    if !voice.active {
        return;
    }

    let f0 = voice.freq.max(1.0);
    let nyquist_idx = ((sample_rate * 0.48) / f0) as usize;

    voice.n_partials = crate::MAX_PARTIALS.min(nyquist_idx);
    if voice.n_partials == 0 {
        return;
    }

    let inv_fs = 1.0 / sample_rate;
    let mut max_shape_gain = 0.0f32;

    for i in 0..voice.n_partials {
        let g = calculate_partial_gain(i, shape, warp_mode, warp_amount);
        voice.partial_gains[i] = g;
        if g > max_shape_gain {
            max_shape_gain = g;
        }
    }

    let norm = if max_shape_gain > f32::EPSILON {
        (1.0 / max_shape_gain).min(4.0)
    } else {
        1.0
    };

    let stiffness = inharmonicity.clamp(0.0, 1.0) * INHARMONICITY_SCALAR;

    let safe_env = env_val.clamp(0.0001, 1.0);

    for i in 0..voice.n_partials {
        let base_gain = voice.partial_gains[i] * norm;

        // Spectral Decay
        let exponent = (i as f32) * decay_amount.clamp(0.0, 1.0) * 0.2;
        let spectral_multiplier = safe_env.powf(exponent);

        let final_gain = base_gain * spectral_multiplier;

        if final_gain > 0.0001 {
            let n = (i + 1) as f32;
            let stretch = (1.0 + stiffness * n * n).sqrt();
            let stretched_freq = f0 * n * stretch;

            if stretched_freq < (sample_rate * 0.48) {
                voice.partial_phase_steps[i] = stretched_freq * inv_fs;
                voice.partial_gains[i] = final_gain;
            } else {
                voice.partial_gains[i] = 0.0;
                voice.partial_phase_steps[i] = 0.0;
            }
        } else {
            voice.partial_gains[i] = 0.0;
            voice.partial_phase_steps[i] = 0.0;
        }
    }

    voice.partial_gains[voice.n_partials..crate::MAX_PARTIALS].fill(0.0);
    voice.partial_phase_steps[voice.n_partials..crate::MAX_PARTIALS].fill(0.0);
}

#[inline(always)]
pub(crate) fn render_sines_for_voice(voice: &mut Voice, thickness: f32) -> (f32, f32) {
    if !voice.active {
        return (0.0, 0.0);
    }

    let detune_cents = thickness.clamp(0.0, 1.0) * 4.0;
    let ratio_b = 2.0_f32.powf(detune_cents / 1200.0);

    let vol_b = thickness * 0.5;
    let vol_a = 1.0 - vol_b;

    let mut sum = 0.0;

    for i in 0..voice.n_partials {
        let g = voice.partial_gains[i];
        if g > GAIN_THRESHOLD {
            let step_a = voice.partial_phase_steps[i];
            let step_b = step_a * ratio_b;

            voice.partial_phases[i] += step_a;
            voice.partial_phases[i] -= voice.partial_phases[i].floor();

            voice.partial_phases_b[i] += step_b;
            voice.partial_phases_b[i] -= voice.partial_phases_b[i].floor();

            let val_a = (voice.partial_phases[i] * TAU).sin();
            let val_b = (voice.partial_phases_b[i] * TAU).sin();

            sum += g * ((val_a * vol_a) + (val_b * vol_b));
        }
    }

    let out = sum * 0.5;
    (out, out)
}
