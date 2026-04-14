use std::f32::consts::TAU;

// --- UTILITIES ---
#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
fn exp_coeff(s: f32, sr: f32) -> f32 {
    (-1.0 / (s.max(1e-4) * sr)).exp()
}

// --- COMPONENTS ---

#[derive(Clone, Default)]
struct SineVoice {
    phase: f32,
    freq_current: f32,
    freq_target: f32,
    freq_decay: f32,
    amp: f32,
    amp_decay: f32,
}

impl SineVoice {
    fn trigger(&mut self, sr: f32, start_f: f32, end_f: f32, glide_s: f32, decay_s: f32, amp: f32) {
        self.phase = 0.0;
        self.freq_current = start_f;
        self.freq_target = end_f;
        self.freq_decay = exp_coeff(glide_s, sr);
        self.amp = amp;
        self.amp_decay = exp_coeff(decay_s, sr);
    }

    fn process(&mut self, sr: f32, phase_mod: f32) -> f32 {
        if self.amp < 1e-5 {
            return 0.0;
        }

        let out = self.amp * (self.phase + phase_mod).sin();
        self.phase = (self.phase + (self.freq_current * TAU / sr)) % TAU;
        self.freq_current =
            self.freq_target + (self.freq_current - self.freq_target) * self.freq_decay;
        self.amp *= self.amp_decay;

        out
    }
}

#[derive(Clone, Default)]
struct NoiseVoice {
    amp: f32,
    decay: f32,
    lp: (f32, f32), // val, coeff
    hp: (f32, f32), // val, coeff
    rng_state: u32,
}

impl NoiseVoice {
    fn trigger(&mut self, sr: f32, decay_s: f32, hp_freq: f32, lp_freq: f32, amp: f32) {
        self.rng_state = 12345; // Reset seed so the transient is perfectly consistent
        self.amp = amp;
        self.decay = exp_coeff(decay_s, sr);
        self.lp.1 = (-TAU * lp_freq / sr).exp();
        self.hp.1 = (-TAU * hp_freq / sr).exp();
        self.lp.0 = 0.0;
        self.hp.0 = 0.0;
    }

    fn process(&mut self) -> f32 {
        if self.amp < 1e-5 {
            return 0.0;
        }

        self.amp *= self.decay;

        // Fast Xorshift Noise
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        let white = (x as f32 / 4294967295.0) * 2.0 - 1.0;

        // Bandpass Filter
        self.lp.0 += (1.0 - self.lp.1) * (white - self.lp.0);
        let hp_in = self.lp.0;
        self.hp.0 += (1.0 - self.hp.1) * (hp_in - self.hp.0);

        (hp_in - self.hp.0) * self.amp
    }
}

// --- MAIN ENGINE ---

#[derive(Default)]
pub struct Transients {
    pub active: bool,
    knock: SineVoice,
    click: SineVoice,
    noise: NoiseVoice,
    fm_depth: f32,
}

impl Transients {
    pub fn note_on(
        &mut self,
        sr: f32,
        note_freq: f32,
        transient_type: usize, // 0 to 4
        decay_amount: f32,     // 0.0 to 1.0
    ) {
        self.active = true;

        // Map 0.0-1.0 to an actual physical time duration in seconds (5ms to 150ms)
        let duration = lerp(0.005, 0.150, decay_amount.clamp(0.0, 1.0));

        // Reset everything to silence initially
        self.knock.amp = 0.0;
        self.click.amp = 0.0;
        self.noise.amp = 0.0;
        self.fm_depth = 0.0;

        // Route the requested transient type
        match transient_type {
            0 => {
                // TYPE 0: CLICK (Great for Pianos / Keys / Harpsichord)
                // A sharp, high-pitched "tick" that drops quickly in pitch.
                self.click.trigger(sr, 3000.0, 1000.0, 0.01, duration, 1.0);
            }
            1 => {
                // TYPE 1: THUD (Great for Bass / Kicks / Low impacts)
                // A low, booming body thump.
                self.knock.trigger(sr, 150.0, 50.0, 0.02, duration, 1.0);
            }
            2 => {
                // TYPE 2: STRIKE (Great for Mallets / Bells / Marimba)
                // Uses Frequency Modulation (FM) to create a metallic knock.
                let f = note_freq.max(200.0);
                self.knock.trigger(sr, f * 3.0, f, 0.02, duration, 1.0);
                self.click
                    .trigger(sr, f * 8.0, f * 2.0, 0.01, duration * 0.5, 1.0);
                self.fm_depth = 1.2;
            }
            3 => {
                // TYPE 3: HISS (Great for Bowed Strings / Flutes / Wind)
                // A pure burst of high-passed air/friction noise.
                self.noise.trigger(sr, duration, 4000.0, 12000.0, 1.0);
            }
            4 => {
                // TYPE 4: PLUCK (Great for Guitars / Plucked Strings)
                // A mix of a mid-frequency thwack and a scrape of noise.
                self.knock
                    .trigger(sr, note_freq * 2.0, note_freq, 0.01, duration, 0.8);
                self.noise.trigger(sr, duration * 0.5, 1000.0, 6000.0, 0.5);
            }
            _ => {}
        }
    }

    pub fn process(&mut self, sr: f32, mix_level: f32) -> (f32, f32) {
        if !self.active || mix_level < 0.0001 {
            return (0.0, 0.0);
        }

        // Process active components
        let k = self.knock.process(sr, 0.0);
        let c = self.click.process(sr, k * self.fm_depth); // FM Mod
        let n = self.noise.process();

        let sum = k + c + n;

        // Auto-turn off when everything decays to silence
        if self.knock.amp < 1e-4 && self.click.amp < 1e-4 && self.noise.amp < 1e-4 {
            self.active = false;
        }

        // Output dual-mono
        let out = sum * mix_level;
        (out, out)
    }
}
