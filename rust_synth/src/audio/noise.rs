use std::f32::consts::PI;

// --- UTILITIES ---
#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[derive(Clone)]
pub struct Noise {
    rng_state: u32,
    
    // Simple 1-pole filter state for coloring
    lp_state: f32, 
    hp_state: f32,

    // Specialized states for specific noise types
    pink_b0: f32,
    pink_b1: f32,
    pink_b2: f32,
    
    // State for Friction (Sample & Hold)
    friction_counter: usize,
    friction_val: f32,
}

impl Default for Noise {
    fn default() -> Self {
        Self {
            rng_state: 8675309, // Random starting seed
            lp_state: 0.0,
            hp_state: 0.0,
            pink_b0: 0.0,
            pink_b1: 0.0,
            pink_b2: 0.0,
            friction_counter: 0,
            friction_val: 0.0,
        }
    }
}

impl Noise {
    pub fn reset_state(&mut self) {
        self.lp_state = 0.0;
        self.hp_state = 0.0;
        self.pink_b0 = 0.0;
        self.pink_b1 = 0.0;
        self.pink_b2 = 0.0;
        self.friction_counter = 0;
        self.friction_val = 0.0;
    }

    /// Fast Xorshift RNG
    #[inline(always)]
    fn next_noise(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        // Return float between -1.0 and 1.0
        (x as f32 / 4294967295.0) * 2.0 - 1.0 
    }

    pub fn process(
        &mut self,
        sample_rate: f32,
        noise_type: usize, // 0 to 3
        color: f32,        // 0.0 (Dark) to 1.0 (Bright)
        level: f32,        // 0.0 to 1.0
        envelope: f32,     // The voice's ADSR envelope
    ) -> (f32, f32) {
        if level < 0.0001 || envelope < 0.0001 {
            return (0.0, 0.0);
        }

        // 1. Generate Raw Noise Type
        let raw = match noise_type {
            0 => {
                // TYPE 0: White Noise (Air / Breath)
                self.next_noise() * 0.2
            }
            1 => {
                // TYPE 1: Pink Noise (Warm / Tape Hiss)
                let white = self.next_noise();
                self.pink_b0 = 0.99886 * self.pink_b0 + white * 0.0555179;
                self.pink_b1 = 0.99332 * self.pink_b1 + white * 0.0750759;
                self.pink_b2 = 0.96900 * self.pink_b2 + white * 0.1538520;
                (self.pink_b0 + self.pink_b1 + self.pink_b2 + white * 0.05362) * 0.11
            }
            2 => {
                // TYPE 2: Vinyl Crackle (Dust / Lo-Fi)
                // Probability-based trigger. If the random number hits the top 0.8% 
                // of its range, it snaps. Creates a dense, randomized crackle.
                let w = self.next_noise();
                if w > 0.992 { 
                    1.0 
                } else if w < -0.992 { 
                    -1.0 
                } else { 
                    0.0 
                }
            }
            3 => {
                // TYPE 3: Friction (Bowed / Scrape)
                // Uses Sample & Hold (Rate Reduction) to create a crunchy, 
                // gritty texture that sounds like rosin dragging on a string.
                self.friction_counter += 1;
                if self.friction_counter > 15 { // Update noise only every 15 samples
                    self.friction_counter = 0;
                    self.friction_val = self.next_noise();
                }
                self.friction_val
            }
            _ => 0.0,
        };

        // 2. Apply Color (Crossfade between Lowpass and Highpass)
        let cutoff_hz = lerp(200.0, 12000.0, color);
        let alpha = 1.0 - (-2.0 * PI * cutoff_hz / sample_rate).exp();

        self.lp_state += alpha * (raw - self.lp_state);
        self.hp_state = raw - self.lp_state;

        let colored_noise = if color < 0.5 {
            lerp(self.lp_state, raw, color * 2.0)
        } else {
            lerp(raw, self.hp_state, (color - 0.5) * 2.0)
        };

        // 3. Output
        let out = colored_noise * level * envelope * 0.5;

        (out, out)
    }
}