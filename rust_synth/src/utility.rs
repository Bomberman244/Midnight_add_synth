use crate::{params::params::MidnightParams, sampler::OfflineSmsParams};

pub fn apply_offline_params(midnight_params: &MidnightParams) -> OfflineSmsParams {
    OfflineSmsParams {
        // Sines
        sines_spectral_shape: midnight_params.sines.shape.value(),
        thickness: midnight_params.sines.thickness.value(),
        inharmonicity: midnight_params.sines.inharmonicity.value(),
        warp_mode: midnight_params.sines.warp_mode.value(),
        warp_amount: midnight_params.sines.warp_amount.value(),

        // Noise
        noise_level: midnight_params.noise.level.value(),
        noise_color: midnight_params.noise.color.value(),
        noise_type: midnight_params.noise.noise_type.value(),

        // Transients
        trans_level: midnight_params.transient.level.value(),
        trans_decay: midnight_params.transient.decay.value(),
        transient_type: midnight_params.transient.transient_type.value(),

        // Envelope
        global_attack: midnight_params.adsr.attack.value(),
        global_decay: midnight_params.adsr.decay.value(),
        global_sustain: midnight_params.adsr.sustain.value(),
        global_release: midnight_params.adsr.release.value(),

        decay_amount: midnight_params.adsr.decay_amount.value(),
    }
}
