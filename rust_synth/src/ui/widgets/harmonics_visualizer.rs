use nih_plug_vizia::vizia::{
    context::{Context, DrawContext},
    style::Color,
    vg,
    view::{Canvas, Handle, View},
};
use std::sync::Arc;

use crate::{MAX_PARTIALS, audio::shapes::calculate_partial_gain, params::params::MidnightParams};

// =====================================================
// CYBER MINT & ELECTRIC BLUE PALETTE
// =====================================================
const COLOR_VIS_BG: Color = Color::rgb(20, 22, 28);
const COLOR_GLOW: Color = Color::rgba(36, 102, 209, 50); // Electric Blue Glow
const COLOR_SHINE: Color = Color::rgba(255, 255, 255, 30); // White Shine (Subtle)
const COLOR_BAR_TOP: Color = Color::rgb(54, 252, 123); // Neon Mint
const COLOR_BAR_BOTTOM: Color = Color::rgb(36, 102, 209); // Electric Blue

pub struct HarmonicsVisualizer {
    params: Arc<MidnightParams>,
}

impl HarmonicsVisualizer {
    pub fn new(cx: &mut Context, params: Arc<MidnightParams>) -> Handle<'_, Self> {
        Self { params }.build(cx, |_cx| {})
    }
}

impl View for HarmonicsVisualizer {
    fn element(&self) -> Option<&'static str> {
        Some("harmonics-visualizer")
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let bounds = cx.bounds();
        if bounds.w <= 0.0 || bounds.h <= 0.0 {
            return;
        }

        // --- 1. Background ---
        let mut bg = vg::Path::new();
        bg.rounded_rect(bounds.x, bounds.y, bounds.w, bounds.h, 6.0);
        canvas.fill_path(&mut bg, &vg::Paint::color(to_vg(COLOR_VIS_BG)));

        // Grid Lines
        let mut grid = vg::Path::new();
        for i in 1..4 {
            let y = bounds.y + (bounds.h * 0.25 * i as f32);
            grid.move_to(bounds.x, y);
            grid.line_to(bounds.x + bounds.w, y);
        }
        let mut grid_paint = vg::Paint::color(vg::Color::rgba(255, 255, 255, 15));
        grid_paint.set_line_width(1.0);
        canvas.stroke_path(&mut grid, &grid_paint);

        // --- 2. Data Preparation ---
        let n_bars = MAX_PARTIALS;
        let spacing = 1.0;
        let bar_width = (bounds.w / n_bars as f32) - spacing;

        // Fetch Params
        let shape = self.params.sines.shape.value();
        
        // Fetch the new Warp parameters! 
        // (Make sure the names here match what you put in params.rs)
        let warp_mode = self.params.sines.warp_mode.value();
        let warp_amount = self.params.sines.warp_amount.value();

        let mut solid_path = vg::Path::new();

        for i in 0..n_bars {
            // Pass the warp parameters directly into the shape calculator
            let gain_raw = calculate_partial_gain(i, shape, warp_mode, warp_amount).clamp(0.0, 1.0);

            // Allow much quieter signals to be drawn before culling to increase visual precision
            if gain_raw < 0.0001 {
                continue;
            }

            let gain_vis_base = gain_raw.powf(0.5);

            let x = bounds.x + (i as f32 * (bar_width + spacing)) + (spacing / 2.0);
            let h = (bounds.h - 12.0) * gain_vis_base;
            let y = bounds.y + bounds.h - 6.0 - h;

            // Draw directly to the solid path
            solid_path.rounded_rect(x, y, bar_width, h, 1.0);
        }

        // --- 3. Rendering ---

        // Solid Layer (Gradient Blue -> Mint)
        let main_gradient = vg::Paint::linear_gradient(
            bounds.x,
            bounds.y + bounds.h,
            bounds.x,
            bounds.y,
            to_vg(COLOR_BAR_BOTTOM),
            to_vg(COLOR_BAR_TOP),
        );
        canvas.fill_path(&mut solid_path, &main_gradient);

        // Shine/Glass Effect (Top half only)
        let shine_gradient = vg::Paint::linear_gradient(
            bounds.x,
            bounds.y,
            bounds.x,
            bounds.y + (bounds.h * 0.4),
            to_vg(COLOR_SHINE),
            vg::Color::rgba(255, 255, 255, 0),
        );
        canvas.fill_path(&mut solid_path, &shine_gradient);

        // Border Glow
        let mut glow_paint = vg::Paint::color(to_vg(COLOR_GLOW));
        glow_paint.set_line_width(1.0);
        canvas.stroke_path(&mut solid_path, &glow_paint);

        // --- 4. Frame ---
        let mut border_path = vg::Path::new();
        border_path.rounded_rect(
            bounds.x + 0.5,
            bounds.y + 0.5,
            bounds.w - 1.0,
            bounds.h - 1.0,
            6.0,
        );
        let mut border_paint = vg::Paint::color(vg::Color::rgba(50, 50, 60, 255));
        border_paint.set_line_width(1.0);
        canvas.stroke_path(&border_path, &border_paint);
    }
}

pub fn to_vg(from: Color) -> vg::Color {
    vg::Color::rgba(from.r(), from.g(), from.b(), from.a())
}