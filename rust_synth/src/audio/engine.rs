use crate::{
    MAX_VOICES,
    audio::{sines::update_spectrum_for_voice, voice::Voice},
    sampler::OfflineSmsParams,
};

pub struct AudioEngine {
    pub sample_rate: f32,
    voices: [Voice; MAX_VOICES],
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self {
            sample_rate: 44100.0,
            voices: std::array::from_fn(|_| Voice::default()),
        }
    }
}

impl AudioEngine {
    pub fn reset(&mut self) {
        for v in &mut self.voices {
            *v = Voice::default();
        }
    }

    // --- MIDI / EVENTS ---

    pub fn note_on(&mut self, params: &OfflineSmsParams, note: u8, velocity: f32) {
        // Simple voice stealing: Find first inactive, or steal the first slot
        let voice_idx = self.voices.iter().position(|v| !v.active).unwrap_or(0);
        self.voices[voice_idx].note_on(self.sample_rate, params, note, velocity);
    }

    pub fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.active && v.note_id == note {
                v.note_off();
            }
        }
    }

    // --- CONTROL RATE (Once per block) ---

    pub fn prepare_block(&mut self, params: &OfflineSmsParams) {
        for v in &mut self.voices {
            // v.active covers the releasing state as well!
            if v.active {
                v.update_envelopes(
                    self.sample_rate,
                    params.global_attack,
                    params.global_decay,
                    params.global_sustain,
                    params.global_release,
                );

                let current_env = v.adsr.get_value();

                update_spectrum_for_voice(
                    v,
                    self.sample_rate,
                    params.sines_spectral_shape,
                    params.inharmonicity,
                    current_env,
                    params.decay_amount,
                    params.warp_mode,
                    params.warp_amount,
                );
            }
        }
    }

    // --- AUDIO RATE (Once per sample) ---

    #[inline]
    pub fn process_sample(&mut self, params: &OfflineSmsParams) -> (f32, f32) {
        let mut mix_l = 0.0;
        let mut mix_r = 0.0;

        // Sum active voices
        for v in &mut self.voices {
            if v.active {
                let (vl, vr) = v.process(self.sample_rate, params);
                mix_l += vl;
                mix_r += vr;
            }
        }

        (mix_l, mix_r)
    }
}
