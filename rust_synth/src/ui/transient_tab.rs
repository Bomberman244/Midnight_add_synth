use std::sync::Arc;

use crate::params::params::MidnightParams;
use crate::ui::editor::{Data, ui};
use crate::ui::param_knob::ParamKnob;
use nih_plug_vizia::vizia::prelude::*;

// =====================================================
// MODERN PASTEL PALETTE
// =====================================================
const COLOR_BG: Color = Color::rgb(30, 32, 38); // Deep Charcoal
const COLOR_ACCENT_BLUE: Color = Color::rgb(174, 203, 250); // Pastel Blue
const COLOR_BORDER: Color = Color::rgb(55, 60, 72); // Subtle separation

pub fn build_transient_tab(_cx: &mut Context, _params: Arc<MidnightParams>) -> TabPair {
    TabPair::new(
        move |cx| {
            Label::new(cx, "Transient (SMS)")
                .font_weight(FontWeight(900))
                .color(COLOR_ACCENT_BLUE);
        },
        move |cx| {
            VStack::new(cx, |cx| {
                // 2. Bottom Section: Controls Row
                HStack::new(cx, move |cx| {
                    // --- Group 1: ENVELOPE ---
                    VStack::new(cx, move |cx| {
                        Label::new(cx, "ENVELOPE")
                            .color(COLOR_ACCENT_BLUE)
                            .font_weight(FontWeight(900))
                            .font_size(16.0)
                            .bottom(Pixels(30.0));

                        HStack::new(cx, move |cx| {
                            ParamKnob::new(cx, Data::params, |p| &p.transient.level, "Amount")
                                .size(Pixels(ui::KNOB_W));

                            ParamKnob::new(cx, Data::params, |p| &p.transient.decay, "Decay")
                                .size(Pixels(ui::KNOB_W));
                        })
                        .col_between(Pixels(12.0));
                    })
                    .width(Stretch(1.0));

                    render_separator(cx);

                    // --- Group 2: PHYSICS ---
                    VStack::new(cx, move |cx| {
                        Label::new(cx, "PHYSICS")
                            .color(COLOR_ACCENT_BLUE)
                            .font_weight(FontWeight(900))
                            .font_size(16.0)
                            .bottom(Pixels(30.0));

                        HStack::new(cx, move |cx| {
                            ParamKnob::new(
                                cx,
                                Data::params,
                                |p| &p.transient.transient_type,
                                "Color",
                            )
                            .size(Pixels(ui::KNOB_W));
                        })
                        .col_between(Pixels(12.0));
                    })
                    .width(Stretch(1.0));

                    render_separator(cx);
                })
                .col_between(Pixels(20.0))
                .height(Stretch(1.0))
                .background_color(COLOR_BG);
            })
            .row_between(Pixels(ui::GAP))
            .background_color(COLOR_BG);
        },
    )
}

fn render_separator(cx: &mut Context) {
    VStack::new(cx, |_| {})
        .width(Pixels(1.0))
        .height(Stretch(0.6))
        .background_color(COLOR_BORDER)
        .top(Stretch(1.0))
        .bottom(Stretch(1.0));
}
