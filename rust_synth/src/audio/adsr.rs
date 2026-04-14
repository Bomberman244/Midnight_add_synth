#[derive(Copy, Clone, Debug)]
pub enum EnvStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Copy, Clone, Debug)]
pub struct Adsr {
    stage: EnvStage,
    value: f32,
    release_start: f32,

    // Cached per-sample coefficients
    attack_inc: f32,    // increment per sample during attack
    decay_dec: f32,     // decrement per sample during decay
    release_mul: f32,   // 1 / (release_time * sample_rate)
    release_dec: f32,   // actual decrement per sample during release
    sustain_level: f32, // sustain target level
}

impl Default for Adsr {
    fn default() -> Self {
        Self {
            stage: EnvStage::Idle,
            value: 0.0,
            release_start: 0.0,
            attack_inc: 1.0,
            decay_dec: 0.0,
            release_mul: 1.0,
            release_dec: 0.0,
            sustain_level: 0.0,
        }
    }
}

impl Adsr {
    /// Update precomputed per-sample coefficients from ADSR parameters.
    /// Call this at control rate (e.g. once per block) before `process()`.
    pub fn update(&mut self, sr: f32, attack_s: f32, decay_s: f32, sustain: f32, release_s: f32) {
        let sr = sr.max(1.0);

        let attack_s = attack_s.max(0.001);
        let decay_s = decay_s.max(0.001);
        let release_s = release_s.max(0.001);

        self.sustain_level = sustain.clamp(0.0, 1.0);

        // Linear attack: 0 -> 1 over attack_s
        self.attack_inc = 1.0 / (attack_s * sr);

        // Linear decay: 1 -> sustain_level over decay_s
        self.decay_dec = (1.0 - self.sustain_level) / (decay_s * sr);

        // For release, store only the multiplier; actual decrement depends
        // on the current value at note_off.
        self.release_mul = 1.0 / (release_s * sr);
    }

    /// Start the envelope (note-on).
    pub fn note_on(&mut self) {
        self.stage = EnvStage::Attack;

        // Clamp current value into [0, 1] to avoid weird starting points.
        if self.value < 0.0 {
            self.value = 0.0;
        } else if self.value > 1.0 {
            self.value = 1.0;
        }
    }

    /// Begin release (note-off).
    pub fn note_off(&mut self) {
        if !matches!(self.stage, EnvStage::Idle) {
            self.release_start = self.value;
            // Compute actual per-sample decrement from current value.
            self.release_dec = self.release_start * self.release_mul;
            self.stage = EnvStage::Release;
        }
    }

    /// Advance one sample. Assumes `update()` was called beforehand.
    #[inline(always)]
    pub fn process(&mut self) -> f32 {
        match self.stage {
            EnvStage::Idle => {
                self.value = 0.0;
            }

            EnvStage::Attack => {
                self.value += self.attack_inc;
                if self.value >= 1.0 {
                    self.value = 1.0;
                    self.stage = EnvStage::Decay;
                }
            }

            EnvStage::Decay => {
                self.value -= self.decay_dec;
                if self.value <= self.sustain_level {
                    self.value = self.sustain_level;
                    self.stage = EnvStage::Sustain;
                }
            }

            EnvStage::Sustain => {
                // Hold at sustain_level. If you want sustain to react to
                // parameter changes while held, you can optionally do:
                // self.value = self.sustain_level;
            }

            EnvStage::Release => {
                self.value -= self.release_dec;
                if self.value <= 0.0 {
                    self.value = 0.0;
                    self.stage = EnvStage::Idle;
                }
            }
        }

        self.value
    }

    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        matches!(self.stage, EnvStage::Idle)
    }

    #[inline(always)]
    pub fn get_value(&self) -> f32 {
        self.value
    }
}
