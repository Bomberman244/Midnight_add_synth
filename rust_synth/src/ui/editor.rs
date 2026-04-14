use crossbeam_queue::ArrayQueue;
use nih_plug::prelude::{Editor, GuiContext, ParamSetter};
use nih_plug_vizia::{ViziaState, ViziaTheming, assets, create_vizia_editor, vizia::prelude::*};
use std::{path::PathBuf, sync::Arc};

use crate::UiNoteMsg;
use crate::params::params::MidnightParams;
use crate::ui::body_tab::build_body_tab;
use crate::ui::noise_tab::build_noise_tab;
use crate::ui::preset_tab::build_preset_tab;
use crate::ui::sines_tab::build_sines_tab;
use crate::ui::transient_tab::build_transient_tab;
use crate::ui::widgets::piano_roll::piano_roll::{PianoEvent, PianoRoll};

//pub const PRESET_PATH: &str = r"C:\bachelor_thesis\additive\add_synth\presets";
pub const PRESET_PATH: &str = r"some/preset/path";

#[derive(Debug, Clone)]
pub struct LoadPreset(pub PathBuf);

#[derive(Lens)]
pub struct Data {
    pub params: Arc<MidnightParams>,
    #[lens(ignore)]
    pub ui_notes: Arc<ArrayQueue<UiNoteMsg>>,
    #[lens(ignore)]
    pub gui_context: Arc<dyn GuiContext>,
    pub tabs: Vec<String>,
}

impl Model for Data {
    fn event(&mut self, _cx: &mut EventContext, event: &mut Event) {
        // 1. Handle Piano Events
        event.map(|piano_event, _meta| match piano_event {
            PianoEvent::NoteOn(note) => {
                let _ = self.ui_notes.push(UiNoteMsg::NoteOn {
                    note: *note,
                    velocity: 1.0,
                });
            }
            PianoEvent::NoteOff(note) => {
                let _ = self.ui_notes.push(UiNoteMsg::NoteOff { note: *note });
            }
        });

        // 2. Handle Preset Loading
        event.map(|load_event: &LoadPreset, _meta| {
            let path = &load_event.0;
            match crate::preset::preset_from_file(path) {
                Ok(preset) => {
                    let setter = ParamSetter::new(self.gui_context.as_ref());
                    crate::preset::apply_preset(&setter, &self.params, &preset);
                    nih_plug::nih_log!("Applied preset: {:?}", path);
                }
                Err(err) => nih_plug::nih_log!("Failed to load preset: {}", err),
            }
        });
    }
}

pub mod ui {
    // Slightly tighter global gap
    pub const GAP: f32 = 8.0;
    // Slightly shorter sliders
    pub const SLIDER_H: f32 = 18.0;
    // More compact piano roll height
    pub const PIANO_H: f32 = 75.0;
    // Narrower and a bit shorter knobs to avoid overlapping labels
    pub const KNOB_W: f32 = 40.0;
    pub const KNOB_H: f32 = 40.0;
}

pub fn default_state() -> Arc<ViziaState> {
    // More compact base window and slightly lower scale factor
    ViziaState::new_with_default_scale_factor(|| (750, 520), 1.5)
}

pub fn create(
    params: Arc<MidnightParams>,
    editor_state: Arc<ViziaState>,
    ui_notes: Arc<ArrayQueue<UiNoteMsg>>,
) -> Option<Box<dyn Editor>> {
    create_vizia_editor(
        editor_state,
        ViziaTheming::Custom,
        move |cx, gui_context| {
            assets::register_noto_sans_light(cx);

            // Build the shared Data model
            Data {
                params: params.clone(),
                ui_notes: ui_notes.clone(),
                gui_context: gui_context.clone(),
                tabs: vec![
                    "Harmonics".into(),
                    "Noise".into(),
                    "Transient".into(),
                    "Global".into(),
                    "Presets".into(),
                ],
            }
            .build(cx);

            // Capture these once at the root and clone in inner closures as needed
            let params_for_tabs = params.clone();

            VStack::new(cx, move |cx| {
                let params = params_for_tabs.clone();

                TabView::new(cx, Data::tabs, move |cx, tab_name| {
                    let tab = tab_name.get(cx);

                    match tab.as_str() {
                        "Harmonics" => build_sines_tab(cx, params.clone()),
                        "Noise" => build_noise_tab(cx, params.clone()),
                        "Transient" => build_transient_tab(cx, params.clone()),
                        "Global" => build_body_tab(cx, params.clone()),
                        "Presets" => build_preset_tab(cx, PRESET_PATH.to_string()),
                        _ => unreachable!(),
                    }
                })
                .background_color(Color::rgb(40, 44, 52))
                .height(Stretch(1.0));

                PianoRoll::new(cx).height(Pixels(ui::PIANO_H));
            })
            .background_color(Color::rgb(40, 44, 52))
            .row_between(Pixels(ui::GAP))
            .child_space(Pixels(ui::GAP));
        },
    )
}
