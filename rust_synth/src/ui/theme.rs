use nih_plug_vizia::vizia::{
    prelude::Color,
    vg::{self},
};

//
// Core surfaces & text
//

pub fn col_amp_start() -> Color {
    css_rgba(Color::rgba(48, 48, 212, 1))
}

pub fn col_amp_end() -> Color {
    css_rgba(Color::rgba(70, 219, 184, 1))
}

pub fn col_freq_start() -> Color {
    css_rgba(Color::rgba(20, 97, 204, 1))
}

pub fn col_freq_end() -> Color {
    css_rgba(Color::rgba(233, 36, 82, 1))
}

// App background: soft, almost-white with a blue tint (#F4F4FB)
pub fn col_midnight_bg() -> Color {
    css_rgba(Color::rgba(255, 255, 255, 1))
}

// Graph / panel background: deep navy (#151827)
pub fn col_midnight_panel() -> Color {
    css_rgba(Color::rgba(21, 24, 39, 1))
}

// Primary text on light backgrounds: near-black (#13141A)
pub fn col_midnight_text() -> Color {
    css_rgba(Color::rgba(240, 240, 240, 1))
}

// Frequency per partial: bright minty cyan (#5FE9D3)
pub fn frequency_per_partial_color() -> Color {
    css_rgba(Color::rgba(95, 233, 211, 1))
}

// Amplitude per partial: electric violet (#8B7CFF)
pub fn amplitude_per_partial_color() -> Color {
    css_rgba(Color::rgba(139, 124, 255, 1))
}

pub fn to_vg(from: Color) -> vg::Color {
    vg::Color::rgba(from.r(), from.g(), from.b(), from.a())
}

// Force alpha = 255 (VS Code writes alpha as "1")
fn css_rgba(color: Color) -> Color {
    Color::rgba(color.r(), color.g(), color.b(), 255)
}
