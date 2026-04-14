use crossbeam_queue::ArrayQueue;
use nih_plug::{
    buffer::Buffer,
    midi::MidiConfig,
    nih_export_clap,
    plugin::{Plugin, ProcessStatus},
    prelude::*,
    util,
};
use std::{num::NonZeroU32, sync::Arc};

use crate::{
    audio::engine::AudioEngine,
    params::params::MidnightParams,
    ui::editor::{self},
    utility::apply_offline_params,
};

pub mod audio;
pub mod params;
pub mod preset;
pub mod sampler;
pub mod ui;
pub mod utility;

pub const MAX_PARTIALS: usize = 64;
pub const MAX_VOICES: usize = 8;

pub enum UiNoteMsg {
    NoteOn { note: u8, velocity: f32 },
    NoteOff { note: u8 },
}

pub struct Midnight {
    pub params: Arc<MidnightParams>,
    pub engine: AudioEngine,
    pub ui_notes: Arc<ArrayQueue<UiNoteMsg>>,
}

impl Default for Midnight {
    fn default() -> Self {
        Self {
            params: Arc::new(MidnightParams::default()),
            engine: AudioEngine::default(),
            ui_notes: Arc::new(ArrayQueue::new(1024)),
        }
    }
}

impl Plugin for Midnight {
    const NAME: &'static str = "Midnight";
    const VENDOR: &'static str = "VendorName";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn nih_plug::prelude::Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine.sample_rate = buffer_config.sample_rate;
        self.engine.reset();
        true
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let use_midi = self.params.use_midi.value();
        let offline_params = apply_offline_params(&self.params);

        // CONTROL RATE: Prepare block (updates envelopes, filter coefficients)
        self.engine.prepare_block(&offline_params);

        let mut next_midi = context.next_event();
        let master_gain = util::db_to_gain_fast(self.params.gain.value());

        // AUDIO RATE: Iterate samples
        for (sample_id, mut channel_samples) in buffer.iter_samples().enumerate() {
            // 1. Handle UI-controlled notes (Virtual Keyboard)
            while let Some(msg) = self.ui_notes.pop() {
                match msg {
                    UiNoteMsg::NoteOn { note, velocity } => {
                        self.engine.note_on(&offline_params, note, velocity);
                    }
                    UiNoteMsg::NoteOff { note } => {
                        // Fixed: removed offline_params arg
                        self.engine.note_off(note);
                    }
                }
            }

            // 2. Handle MIDI events (DAW)
            if use_midi {
                while let Some(event) = next_midi {
                    if event.timing() > sample_id as u32 {
                        break;
                    }

                    match event {
                        NoteEvent::NoteOn { note, velocity, .. } => {
                            if velocity > 0.0 {
                                self.engine.note_on(&offline_params, note, velocity);
                            } else {
                                self.engine.note_off(note);
                            }
                        }
                        NoteEvent::NoteOff { note, .. } => {
                            self.engine.note_off(note);
                        }
                        // Removed PolyPressure to match stripped Engine
                        _ => (),
                    }
                    next_midi = context.next_event();
                }
            }

            // 3. Process Audio
            let (out_l, out_r) = self.engine.process_sample(&offline_params);

            // 4. Write Output
            if let Some(l) = channel_samples.get_mut(0) {
                *l = out_l * master_gain;
            }
            if let Some(r) = channel_samples.get_mut(1) {
                *r = out_r * master_gain;
            }
        }

        ProcessStatus::KeepAlive
    }

    fn editor(
        &mut self,
        _async_executor: nih_plug::prelude::AsyncExecutor<Self>,
    ) -> Option<Box<dyn nih_plug::prelude::Editor>> {
        editor::create(
            self.params.clone(),
            self.params.editor_state.clone(),
            self.ui_notes.clone(),
        )
    }
}

impl ClapPlugin for Midnight {
    const CLAP_ID: &'static str = "com.giber.midnight";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("SMS Physics Synthesizer");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

nih_export_clap!(Midnight);
