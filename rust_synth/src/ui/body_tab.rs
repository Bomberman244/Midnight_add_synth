use std::sync::Arc;

use nih_plug_vizia::vizia::{
    context::Context,
    layout::Units::{Pixels, Stretch},
    modifiers::{LayoutModifiers, StyleModifiers, TextModifiers},
    style::Color,
    views::{HStack, Label, TabPair, VStack},
};

use crate::{
    params::params::MidnightParams,
    ui::{
        editor::{Data, ui},
        param_knob::ParamKnob,
    },
};

// =====================================================
// GLOBAL TAB PALETTE
// =====================================================
const COLOR_BG: Color = Color::rgb(30, 32, 38); // Deep Charcoal
const COLOR_ACCENT_BLUE: Color = Color::rgb(174, 203, 250); // Royal Pastel Blue
const COLOR_ACCENT_GREEN: Color = Color::rgb(184, 233, 201); // Mint Output
const COLOR_BORDER: Color = Color::rgb(55, 60, 72); // Separation

pub fn build_body_tab(_cx: &mut Context, _params: Arc<MidnightParams>) -> TabPair {
    TabPair::new(
        |cx| {
            Label::new(cx, "Global")
                .font_weight(nih_plug_vizia::vizia::style::FontWeight(900))
                .color(COLOR_ACCENT_BLUE);
        },
        move |cx| {
            VStack::new(cx, move |cx| {
                HStack::new(cx, move |cx| {
                    render_separator(cx);

                    // --- Column 2: MASTER OUTPUT ---
                    VStack::new(cx, move |cx| {
                        Label::new(cx, "OUTPUT")
                            .color(COLOR_ACCENT_GREEN)
                            .font_weight(nih_plug_vizia::vizia::style::FontWeight(900))
                            .font_size(16.0)
                            .bottom(Pixels(30.0));

                        HStack::new(cx, move |cx| {
                            ParamKnob::new(cx, Data::params, |p| &p.gain, "Master")
                                .size(Pixels(ui::KNOB_W));

                            // Placeholder
                            VStack::new(cx, |_| {}).width(Pixels(ui::KNOB_W));
                        })
                        .col_between(Pixels(15.0));
                    })
                    .width(Stretch(1.0));

                    // --- Spacer for balance ---
                    VStack::new(cx, |_| {}).width(Stretch(0.5));
                })
                .col_between(Pixels(20.0))
                .height(Stretch(1.0));
            })
            .background_color(COLOR_BG);
        },
    )
}

fn render_separator(cx: &mut Context) {
    VStack::new(cx, |_| {})
        .width(Pixels(1.0))
        .height(Stretch(0.4)) // Shorter separator for Global tab
        .background_color(COLOR_BORDER)
        .top(Stretch(1.0))
        .bottom(Stretch(1.0));
}
