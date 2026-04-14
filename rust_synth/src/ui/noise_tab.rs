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
        widgets::noise_visualizer::NoiseVisualizer,
    },
};

// =====================================================
// MODERN PASTEL PALETTE (Matching Sines Tab)
// =====================================================
const COLOR_BG: Color = Color::rgb(30, 32, 38); // Deep Charcoal
const COLOR_PANEL: Color = Color::rgb(40, 44, 52); // Slightly lighter panel bg
const COLOR_ACCENT_BLUE: Color = Color::rgb(174, 203, 250); // Pastel Blue
const COLOR_BORDER: Color = Color::rgb(55, 60, 72); // Subtle separation

pub fn build_noise_tab(_cx: &mut Context, params: Arc<MidnightParams>) -> TabPair {
    TabPair::new(
        move |cx| {
            Label::new(cx, "Noise (SMS)")
                .font_weight(nih_plug_vizia::vizia::style::FontWeight(900))
                .color(COLOR_ACCENT_BLUE);
        },
        move |cx| {
            VStack::new(cx, |cx| {
                // 1. Top Section: Large Visualizer
                NoiseVisualizer::new(cx, params.clone())
                    .height(Pixels(160.0))
                    .width(Stretch(1.0))
                    .background_color(COLOR_PANEL)
                    .border_color(COLOR_BORDER)
                    .border_width(Pixels(1.0))
                    .border_radius(Pixels(6.0));

                // 2. Bottom Section: Controls
                HStack::new(cx, move |cx| {
                    // --- Group 1: CHARACTER ---
                    VStack::new(cx, move |cx| {
                        Label::new(cx, "CHARACTER")
                            .color(COLOR_ACCENT_BLUE)
                            .font_weight(nih_plug_vizia::vizia::style::FontWeight(900))
                            .font_size(16.0)
                            .bottom(Pixels(30.0));

                        HStack::new(cx, move |cx| {
                            ParamKnob::new(cx, Data::params, |pp| &pp.noise.level, "Level")
                                .size(Pixels(ui::KNOB_W));

                            ParamKnob::new(cx, Data::params, |pp| &pp.noise.color, "Color")
                                .size(Pixels(ui::KNOB_W));

                            ParamKnob::new(cx, Data::params, |pp| &pp.noise.noise_type, "Type")
                                .size(Pixels(ui::KNOB_W));
                        })
                        .col_between(Pixels(12.0));
                    })
                    .width(Stretch(1.0));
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
