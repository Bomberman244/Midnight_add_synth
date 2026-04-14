use crate::ui::editor::LoadPreset;
use nih_plug_vizia::vizia::prelude::*;
use std::{fs, path::PathBuf};

#[derive(Debug, Clone)]
pub struct ListSelect(pub usize);

#[derive(Lens)]
pub struct ListData {
    pub list: Vec<String>,
    pub selected: Option<usize>,
}

// =====================================================
// MODERN PASTEL PALETTE (Match Noise/Sines Tabs)
// =====================================================
const COLOR_BG: Color = Color::rgb(30, 32, 38); // Deep Charcoal
const COLOR_PANEL: Color = Color::rgb(40, 44, 52); // Slightly lighter panel bg
const COLOR_ACCENT_BLUE: Color = Color::rgb(174, 203, 250); // Pastel Blue
const COLOR_BORDER: Color = Color::rgb(55, 60, 72); // Subtle separation
const COLOR_TEXT_SUBTLE: Color = Color::rgb(190, 195, 210);

impl Model for ListData {
    fn event(&mut self, _cx: &mut EventContext, event: &mut Event) {
        event.map(|ListSelect(index), _| {
            self.selected = Some(*index);
        });
    }
}

pub fn build_preset_tab(_cx: &mut Context, folder: String) -> TabPair {
    TabPair::new(
        // Tab label
        |cx| {
            Label::new(cx, "Presets")
                .font_weight(nih_plug_vizia::vizia::style::FontWeight(900))
                .color(COLOR_ACCENT_BLUE);
        },
        move |cx| {
            let folder_for_subtree = folder.clone();

            VStack::new(cx, move |cx| {
                // 1. Scan the folder
                let mut list = Vec::new();
                if let Ok(paths) = fs::read_dir(&folder_for_subtree) {
                    for entry in paths.flatten() {
                        if let Ok(name) = entry.file_name().into_string() {
                            if name.ends_with(".json") {
                                list.push(name);
                            }
                        }
                    }
                }

                // 2. Build local model
                ListData {
                    list,
                    selected: None,
                }
                .build(cx);

                // Section header
                VStack::new(cx, |cx| {
                    Label::new(cx, "Preset Browser")
                        .color(COLOR_ACCENT_BLUE)
                        .font_weight(nih_plug_vizia::vizia::style::FontWeight(900))
                        .font_size(18.0)
                        .bottom(Pixels(4.0));

                    Label::new(cx, "Click to load a saved preset")
                        .color(COLOR_TEXT_SUBTLE)
                        .font_size(13.0);
                })
                .bottom(Pixels(12.0))
                .width(Stretch(1.0));

                let folder_for_list = folder_for_subtree.clone();

                // 3. Panel around the list
                VStack::new(cx, move |cx| {
                    // List with card-style rows
                    List::new(cx, ListData::list, move |cx, index, item| {
                        let filename: String = item.get(cx);
                        let filename_for_label = filename.clone();
                        let folder_for_item = folder_for_list.clone();

                        // Row container (card)
                        HStack::new(cx, move |cx| {
                            // Small accent bar on the left
                            VStack::new(cx, |_| {})
                                .width(Pixels(3.0))
                                .height(Stretch(1.0))
                                .background_color(COLOR_BORDER)
                                .left(Pixels(0.0))
                                .right(Pixels(8.0));

                            // Filename label
                            Label::new(cx, &filename_for_label)
                                .width(Stretch(1.0))
                                .height(Pixels(26.0))
                                .child_top(Stretch(1.0))
                                .child_bottom(Stretch(1.0))
                                .font_size(14.0)
                                .color(COLOR_TEXT_SUBTLE)
                                .bind(ListData::selected, move |mut handle, selected| {
                                    let is_selected = selected.get(handle.context()) == Some(index);
                                    if is_selected {
                                        handle.color(COLOR_ACCENT_BLUE).font_weight(
                                            nih_plug_vizia::vizia::style::FontWeight(700),
                                        );
                                    } else {
                                        handle.color(COLOR_TEXT_SUBTLE).font_weight(
                                            nih_plug_vizia::vizia::style::FontWeight(400),
                                        );
                                    }
                                });
                        })
                        .cursor(CursorIcon::Hand)
                        .hoverable(true)
                        .width(Stretch(1.0))
                        .height(Pixels(32.0))
                        .background_color(COLOR_PANEL)
                        .border_color(COLOR_BORDER)
                        .border_width(Pixels(1.0))
                        .border_radius(Pixels(6.0))
                        .child_left(Pixels(10.0))
                        .child_right(Pixels(10.0))
                        .top(Pixels(2.0))
                        .bottom(Pixels(2.0))
                        .bind(ListData::selected, move |mut handle, selected| {
                            let is_selected = selected.get(handle.context()) == Some(index);
                            if is_selected {
                                handle
                                    .background_color(Color::rgb(55, 60, 72))
                                    .border_color(COLOR_ACCENT_BLUE)
                                    .border_width(Pixels(1.5));
                            } else {
                                handle
                                    .background_color(COLOR_PANEL)
                                    .border_color(COLOR_BORDER)
                                    .border_width(Pixels(1.0));
                            }
                        })
                        .on_mouse_down(move |cx, _mouse| {
                            cx.emit(ListSelect(index));
                            let mut path = PathBuf::from(&folder_for_item);
                            path.push(&filename);
                            cx.emit(LoadPreset(path));
                        });
                    })
                    .height(Stretch(1.0))
                    .width(Stretch(1.0));
                })
                .background_color(COLOR_BG)
                .border_color(COLOR_BORDER)
                .border_width(Pixels(1.0))
                .border_radius(Pixels(8.0))
                .child_top(Pixels(8.0))
                .child_bottom(Pixels(8.0))
                .child_left(Pixels(8.0))
                .child_right(Pixels(8.0));
            })
            .height(Stretch(1.0))
            .width(Stretch(1.0))
            .row_between(Pixels(10.0))
            .background_color(COLOR_BG);
        },
    )
}
