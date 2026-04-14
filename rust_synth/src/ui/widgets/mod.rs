pub mod harmonics_visualizer;
pub mod noise_visualizer;
pub mod piano_roll;
pub mod shape_grid;

// widgets/spectral_envelope/adsr_msg.rs
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum AdsrStage {
    Attack,
    Decay,
    Sustain,
    Release,
}
