use crate::params::params::SpectralShape;
use std::f32::consts::PI;

// ==========================================
// CORE SYNTHESIS SHAPES
// ==========================================

// 1. Sawtooth (All Harmonics - Bright/Full)
fn shape_sawtooth(i: usize) -> f32 {
    1.0 / (i as f32 + 1.0)
}

// 2. Square (Odd Harmonics Only - Hollow/Woody)
fn shape_square(i: usize) -> f32 {
    if (i + 1) % 2 == 0 {
        0.0
    } else {
        1.0 / (i as f32 + 1.0)
    }
}

// 3. Pulse 12.5% (Comb / Reedy / Thin)
fn shape_pulse(i: usize) -> f32 {
    let h = i as f32 + 1.0;
    let duty = 0.125;
    let amp = (h * PI * duty).sin().abs() / h;
    amp * 4.0
}

// 4. Organ (Octaves Only - Pure/Stepped)
fn shape_organ(i: usize) -> f32 {
    match i + 1 {
        1 => 1.0,
        2 => 1.0,
        4 => 0.6,
        8 => 0.4,
        16 => 0.2,
        _ => 0.0,
    }
}

// 5. Sine (Fundamental Only - Pure Tone)
fn shape_sine(i: usize) -> f32 {
    if i == 0 {
        1.0
    } else {
        0.0
    }
}

// 6. Acid (Resonant peak at harmonic 18)
fn shape_acid(i: usize) -> f32 {
    let h = i as f32 + 1.0;
    let dist = (h - 18.0).abs();
    (1.0 / h) + if dist < 4.0 { (4.0 - dist) / 4.0 } else { 0.0 }
}

// 7. Glass / Highpass (No fundamental, starts at harmonic 5)
fn shape_glass(i: usize) -> f32 {
    if i < 4 {
        0.0
    } else {
        1.0 / (i as f32).powf(0.8)
    }
}

// 8. Acoustic Piano (Natural / Balanced)
fn shape_piano(i: usize) -> f32 {
    const AMPS: [f32; 64] = [
        1.0000, 0.8500, 0.4500, 0.2500, 0.1500, 0.0900, 0.0300, 0.0600, 0.0400, 0.0300, 0.0250,
        0.0200, 0.0150, 0.0120, 0.0100, 0.0080, 0.0060, 0.0050, 0.0040, 0.0035, 0.0030, 0.0025,
        0.0020, 0.0018, 0.0015, 0.0013, 0.0011, 0.0009, 0.0008, 0.0007, 0.0006, 0.0005, 0.0004,
        0.0004, 0.0003, 0.0003, 0.0002, 0.0002, 0.0002, 0.0001, 0.0001, 0.0001, 0.0001, 0.0001,
        0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000,
        0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000,
    ];

    if i < AMPS.len() { AMPS[i] } else { 0.0 }
}

fn shape_empty(_i: usize) -> f32 {
    0.0
}

fn get_shape_gain(shape: SpectralShape, i: usize) -> f32 {
    match shape {
        SpectralShape::Sawtooth => shape_sawtooth(i),
        SpectralShape::Square => shape_square(i),
        SpectralShape::Pulse => shape_pulse(i),
        SpectralShape::Organ => shape_organ(i),
        SpectralShape::Sine => shape_sine(i),
        SpectralShape::Acid => shape_acid(i),
        SpectralShape::Glass => shape_glass(i),
        SpectralShape::Piano => shape_piano(i),
        SpectralShape::Empty => shape_empty(i),
    }
}

#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
fn get_interpolated_shape_gain(shape: SpectralShape, x: f32) -> f32 {
    if x <= 0.0 {
        return get_shape_gain(shape, 0);
    }
    if x >= 63.0 {
        return get_shape_gain(shape, 63);
    }

    let idx0 = x.floor() as usize;
    let idx1 = idx0 + 1;
    let frac = x.fract();

    let v0 = get_shape_gain(shape, idx0);
    let v1 = get_shape_gain(shape, idx1);

    lerp(v0, v1, frac)
}

#[inline(always)]
pub fn calculate_partial_gain(
    i: usize,
    shape: SpectralShape,
    warp_mode: i32,
    warp_amount: f32,
) -> f32 {
    let max_idx = 63.0;
    let i_f = i as f32;
    let normalized_i = i_f / max_idx;

    let mut target_idx = i_f;
    let mut amp_mult = 1.0;

    if warp_amount > 0.001 {
        match warp_mode {
            0 => { // BEND+
                let p = 1.0 + (warp_amount * 4.0);
                target_idx = normalized_i.powf(p) * max_idx;
            }
            1 => { // BEND-
                let p = 1.0 - (warp_amount * 0.8);
                target_idx = normalized_i.powf(p) * max_idx;
            }
            2 => { // MIRROR
                let invert_warp = 1.0 - warp_amount;
                let pivot = invert_warp * max_idx;
                target_idx = (pivot - (i_f - pivot).abs()).clamp(0.0, max_idx);
            }
            3 => { // COMB
                let teeth = warp_amount * 16.0;
                amp_mult = (normalized_i * teeth * PI).cos().abs();
            }
            _ => {}
        }
    }

    let g = get_interpolated_shape_gain(shape, target_idx) * amp_mult;
    g.clamp(0.0, 4.0)
}