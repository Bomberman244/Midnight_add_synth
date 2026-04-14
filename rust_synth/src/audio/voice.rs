use crate::{
    MAX_PARTIALS,
    audio::{
        adsr::Adsr, noise::Noise, sines::{render_sines_for_voice, update_spectrum_for_voice}, transient::Transients
    },
    sampler::OfflineSmsParams,
};
use nih_plug::{
    prelude::{Smoother, SmoothingStyle},
    util,
};

// --- CONFIGURATION ---
const GAIN_THRESHOLD: f32 = 0.0001;
const SMOOTHING_MS: f32 = 5.0;
const FREQ_DEFAULT: f32 = 440.0;

pub(crate) struct Voice {
    pub(crate) active: bool,
    pub(crate) releasing: bool,
    pub(crate) note_id: u8,
    pub(crate) freq: f32,

    pub(crate) note_gain: Smoother<f32>,
    pub(crate) adsr: Adsr, // Renamed from sine_adsr to just adsr

    pub(crate) partial_phases: [f32; MAX_PARTIALS],
    pub(crate) partial_phases_b: [f32; MAX_PARTIALS],
    pub(crate) partial_phase_steps: [f32; MAX_PARTIALS],
    pub(crate) partial_gains: [f32; MAX_PARTIALS],

    pub(crate) n_partials: usize,

    pub(crate) transients: Transients,
    pub(crate) noise: Noise,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            releasing: false,
            note_id: 0,
            freq: FREQ_DEFAULT,

            note_gain: Smoother::new(SmoothingStyle::Linear(SMOOTHING_MS)),
            adsr: Adsr::default(),

            partial_phases: [0.0; MAX_PARTIALS],
            partial_phases_b: [0.0; MAX_PARTIALS],
            partial_phase_steps: [0.0; MAX_PARTIALS],
            partial_gains: [0.0; MAX_PARTIALS],

            n_partials: 0,
            transients: Transients::default(),
            noise: Noise::default(),
        }
    }
}

impl Voice {
    pub fn note_on(
        &mut self,
        sample_rate: f32,
        params: &OfflineSmsParams,
        note: u8,
        velocity: f32,
    ) {
        self.active = true;
        self.releasing = false;
        self.note_id = note;
        self.freq = util::midi_note_to_freq(note);
        self.note_gain.set_target(sample_rate, velocity);

        self.adsr.note_on();
        self.partial_phases.fill(0.0);

        let current_env = self.adsr.get_value();

        self.transients.note_on(
            sample_rate,
            self.freq,
            params.transient_type as usize,
            params.trans_decay,
        );

        update_spectrum_for_voice(
            self,
            sample_rate,
            params.sines_spectral_shape,
            params.inharmonicity,
            current_env,
            params.decay_amount,
            params.warp_mode,
            params.warp_amount
        );
    }

    #[inline]
    pub fn process(&mut self, sample_rate: f32, params: &OfflineSmsParams) -> (f32, f32) {
        if !self.active {
            return (0.0, 0.0);
        }

        let env = self.adsr.process();
        let global_vol = self.note_gain.next();

        // FIXED: Now it waits for the transient to finish too!
        if self.releasing && env < GAIN_THRESHOLD && !self.transients.active {
            self.active = false;
            return (0.0, 0.0);
        }

        let (mut l, mut r) = if env > GAIN_THRESHOLD {
            let (sl, sr) = render_sines_for_voice(self, params.thickness);
            (sl * env, sr * env)
        } else {
            (0.0, 0.0)
        };

        // Process transients and mix them in
        let (tl, tr) = self.transients.process(sample_rate, params.trans_level);

        // Process noise
        let (nl, nr) = self.noise.process(
            sample_rate,
            params.noise_type as usize,
            params.noise_color,
            params.noise_level,
            env
        );

        l += tl + nl;
        r += tr + nr;

        (l * global_vol, r * global_vol)
    }

    pub fn note_off(&mut self) {
        if self.active {
            self.adsr.note_off();
            self.releasing = true;
        }
    }

    pub fn update_envelopes(&mut self, sample_rate: f32, att: f32, dec: f32, sus: f32, rel: f32) {
        self.adsr.update(sample_rate, att, dec, sus, rel);
    }
}
