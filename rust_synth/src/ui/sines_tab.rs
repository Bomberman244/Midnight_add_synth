use std::sync::Arc;

use nih_plug::params::Param;
use nih_plug_vizia::vizia::{
    context::Context,
    layout::Units::{Pixels, Stretch},
    modifiers::{LayoutModifiers, StyleModifiers, TextModifiers},
    style::Color,
    view::Handle,
    views::{HStack, Label, TabPair, VStack},
};

use crate::{
    params::params::MidnightParams,
    ui::{
        editor::{Data, ui},
        param_knob::ParamKnob,
        widgets::{harmonics_visualizer::HarmonicsVisualizer, shape_grid::ShapeGrid},
    },
};

// =====================================================
// MODERN PASTEL PALETTE
// =====================================================
const COLOR_BG: Color = Color::rgb(30, 32, 38);
const COLOR_PANEL: Color = Color::rgb(40, 44, 52);
const COLOR_ACCENT_BLUE: Color = Color::rgb(174, 203, 250);
const COLOR_BORDER: Color = Color::rgb(55, 60, 72);

pub fn build_sines_tab(_cx: &mut Context, params: Arc<MidnightParams>) -> TabPair {
    TabPair::new(
        move |cx| {
            Label::new(cx, "Harmonics (SMS)")
                .font_weight(nih_plug_vizia::vizia::style::FontWeight(700))
                .color(COLOR_ACCENT_BLUE);
        },
        move |cx| {
            VStack::new(cx, |cx| {
                // 1. Top Section: Harmonics Visualizer
                // Uses Data::current_envelope to animate the fading bars
                HarmonicsVisualizer::new(cx, params.clone())
                    .height(Pixels(150.0))
                    .width(Stretch(1.0))
                    .background_color(COLOR_PANEL)
                    .border_color(COLOR_BORDER)
                    .border_width(Pixels(1.0))
                    .border_radius(Pixels(6.0));

                // 2. Bottom Section: 3 Main Vertical Stacks
                HStack::new(cx, move |cx| {
                    // --- STACK 1: OSCILLATOR (Grid + 4 Knobs) ---
                    render_column(cx, "OSCILLATOR", COLOR_ACCENT_BLUE, |cx| {
                        VStack::new(cx, |cx| {
                            // A. Shape Grid (Fixed Size)
                            // 5 cols * 40px = 200px width
                            // 4 rows * 30px = 120px height
                            ShapeGrid::new(cx, Data::params, |p| &p.sines.shape)
                                .width(Pixels(210.0))
                                .height(Pixels(120.0))
                                .bottom(Pixels(10.0)); // Space between Grid and Knobs

                            HStack::new(cx, |cx| {
                                render_knob(cx, "Thickness", |p| &p.sines.thickness)
                                    .top(Pixels(10.0));
                                render_knob(cx, "Inharm", |p| &p.sines.inharmonicity)
                                    .top(Pixels(10.0));
                                render_knob(cx, "Mode", |p| &p.sines.warp_mode)
                                    .top(Pixels(10.0));
                                render_knob(cx, "Amount", |p| &p.sines.warp_amount)
                                    .top(Pixels(10.0));
                            })
                            .col_between(Pixels(5.0));
                        });
                    });
                    render_separator(cx);

                    render_separator(cx);

                    // --- STACK 3: ENVELOPE (ADSR + Spectral) ---
                    render_column(cx, "ENVELOPE", COLOR_ACCENT_BLUE, |cx| {
                        VStack::new(cx, |cx| {
                            // Row 1: Attack / Decay
                            HStack::new(cx, move |cx| {
                                render_knob(cx, "Atk", |pp| &pp.adsr.attack)
                                    .bottom(Pixels(10.0))
                                    .top(Pixels(10.0));
                                render_knob(cx, "Dec", |pp| &pp.adsr.decay)
                                    .bottom(Pixels(10.0))
                                    .top(Pixels(10.0));
                                render_knob(cx, "Amt", |pp| &pp.adsr.decay_amount)
                                    .top(Pixels(10.0));
                            })
                            .col_between(Pixels(10.0));

                            // Row 2: Sustain / Release
                            HStack::new(cx, move |cx| {
                                render_knob(cx, "Sus", |pp| &pp.adsr.sustain);
                                render_knob(cx, "Rel", |pp| &pp.adsr.release);
                            })
                            .col_between(Pixels(10.0));
                        })
                        .row_between(Pixels(10.0));
                    });
                })
                .col_between(Pixels(20.0)) // Space between the 3 main columns
                .height(Stretch(1.0));
            })
            .background_color(COLOR_BG);
        },
    )
}

// --- Helper Functions ---

fn render_column<F>(cx: &mut Context, title: &str, accent: Color, content: F)
where
    F: Fn(&mut Context),
{
    VStack::new(cx, move |cx| {
        Label::new(cx, title)
            .color(accent)
            .font_weight(nih_plug_vizia::vizia::style::FontWeight(900))
            .font_size(16.0)
            .bottom(Pixels(15.0));

        content(cx);
    })
    // Allow column to stretch, but it will adhere to child widths (like the 220px on Col 1)
    .width(Stretch(1.0));
}

fn render_knob<'a, P, L>(
    cx: &'a mut Context,
    label: &'a str,
    param_getter: L,
) -> Handle<'a, ParamKnob>
where
    P: Param + 'static,
    L: Fn(&MidnightParams) -> &P + Copy + 'static,
{
    ParamKnob::new(cx, Data::params, move |params| param_getter(params), label)
        .width(Pixels(ui::KNOB_W))
        .height(Pixels(ui::KNOB_H))
}

fn render_separator(cx: &mut Context) {
    VStack::new(cx, |_| {})
        .width(Pixels(1.0))
        .height(Stretch(0.8))
        .background_color(COLOR_BORDER)
        .top(Stretch(1.0))
        .bottom(Stretch(1.0));
}
