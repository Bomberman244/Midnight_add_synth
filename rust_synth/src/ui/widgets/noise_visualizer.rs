use crate::params::params::MidnightParams;
use nih_plug_vizia::vizia::{
    context::{Context, DrawContext},
    style::Color,
    vg,
    view::{Canvas, Handle, View},
};
use std::sync::Arc;

// =====================================================
// NOISE VISUALIZER PALETTE
// =====================================================
const COLOR_BG: Color = Color::rgb(24, 25, 30); // Deep Midnight
const COLOR_GRID: Color = Color::rgba(255, 255, 255, 12); // Ghostly Grid
const COLOR_GLOW: Color = Color::rgb(36, 102, 209); // Cyan/Mint Pastel
const COLOR_NEON: Color = Color::rgb(54, 252, 123);
const COLOR_SHINE: Color = Color::rgba(255, 255, 255, 15); // Glass highlight

pub struct NoiseVisualizer {
    params: Arc<MidnightParams>,
}

impl NoiseVisualizer {
    pub fn new(cx: &mut Context, params: Arc<MidnightParams>) -> Handle<'_, Self> {
        Self { params }.build(cx, |_cx| {})
    }

    fn get_magnitude(&self, freq_hz: f32) -> f32 {
        let color = self.params.noise.color.value();
        let tilt_db = (color - 0.5) * 30.0;
        (freq_hz / 1000.0).powf(tilt_db / 20.0)
    }
}

impl View for NoiseVisualizer {
    fn element(&self) -> Option<&'static str> {
        Some("noise-visualizer")
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let bounds = cx.bounds();
        if bounds.w <= 0.0 || bounds.h <= 0.0 {
            return;
        }

        // 1. Draw Background & Glass Highlight
        let mut bg = vg::Path::new();
        bg.rounded_rect(bounds.x, bounds.y, bounds.w, bounds.h, 6.0);
        canvas.fill_path(&mut bg, &vg::Paint::color(to_vg(COLOR_BG)));

        // Subtle top highlight for "shiny" glass effect
        let mut highlight = vg::Path::new();
        highlight.rounded_rect(bounds.x, bounds.y, bounds.w, bounds.h * 0.5, 6.0);
        canvas.fill_path(&mut highlight, &vg::Paint::color(to_vg(COLOR_SHINE)));

        // 2. Draw Subtle Reference Grid
        let mut grid_path = vg::Path::new();
        // Vertical Log lines
        for i in 1..4 {
            let x = bounds.x + (bounds.w * 0.25 * i as f32);
            grid_path.move_to(x, bounds.y);
            grid_path.line_to(x, bounds.y + bounds.h);
        }
        // Horizontal reference
        grid_path.move_to(bounds.x, bounds.y + bounds.h * 0.5);
        grid_path.line_to(bounds.x + bounds.w, bounds.y + bounds.h * 0.5);

        let mut grid_paint = vg::Paint::color(to_vg(COLOR_GRID));
        grid_paint.set_line_width(1.0);
        canvas.stroke_path(&mut grid_path, &grid_paint);

        // 3. Calculate the Spectral Line
        let mut line_path = vg::Path::new();
        let steps = 60; // Increased steps for smoother curves

        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let freq = 20.0 * (1000.0f32).powf(t * 3.0); // 20Hz to 20kHz
            let mag = self.get_magnitude(freq);

            let x = bounds.x + (t * bounds.w);
            let y_center = bounds.y + bounds.h * 0.5;
            let y = y_center - (mag - 1.0) * (bounds.h * 0.35);
            let y = y.clamp(bounds.y + 5.0, bounds.y + bounds.h - 5.0);

            if i == 0 {
                line_path.move_to(x, y);
            } else {
                line_path.line_to(x, y);
            }
        }

        // 4. Shiny Fill (The "Aura")
        let mut fill_path = line_path.clone();
        fill_path.line_to(bounds.x + bounds.w, bounds.y + bounds.h);
        fill_path.line_to(bounds.x, bounds.y + bounds.h);
        fill_path.close();

        let fill_grad = vg::Paint::linear_gradient(
            bounds.x,
            bounds.y,
            bounds.x,
            bounds.y + bounds.h,
            to_vg(COLOR_GLOW),
            vg::Color::rgba(0, 0, 0, 0),
        );
        canvas.fill_path(&mut fill_path, &fill_grad);

        // 5. The Main Stroke (Neon Trace)
        // Outer Glow stroke
        let mut glow_stroke = vg::Paint::color(to_vg(COLOR_GLOW));
        glow_stroke.set_line_width(5.0);
        canvas.stroke_path(&mut line_path, &glow_stroke);

        // Core line stroke
        let mut line_paint = vg::Paint::color(to_vg(COLOR_NEON));
        line_paint.set_line_width(2.0);
        canvas.stroke_path(&mut line_path, &line_paint);

        // 6. Border Shine
        let mut border = vg::Path::new();
        border.rounded_rect(
            bounds.x + 0.5,
            bounds.y + 0.5,
            bounds.w - 1.0,
            bounds.h - 1.0,
            6.0,
        );
        let mut border_paint = vg::Paint::color(vg::Color::rgba(255, 255, 255, 25));
        border_paint.set_line_width(1.0);
        canvas.stroke_path(&mut border, &border_paint);
    }
}

pub fn to_vg(from: Color) -> vg::Color {
    vg::Color::rgba(from.r(), from.g(), from.b(), from.a())
}
