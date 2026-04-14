use nih_plug::prelude::Param;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::{self, FontId};
use nih_plug_vizia::widgets::param_base::ParamWidgetBase;
use std::cell::RefCell;

// FIX 1: Correct import path for the built-in font
use nih_plug_vizia::assets::fonts::NOTO_SANS_LIGHT;

// =====================================================
// PALETTE
// =====================================================
const COLOR_CELL_OFF: Color = Color::rgb(40, 44, 52);
const COLOR_CELL_HOVER: Color = Color::rgb(60, 65, 75);
const COLOR_ACCENT_START: Color = Color::rgb(36, 102, 209);
const COLOR_ACCENT_END: Color = Color::rgb(54, 252, 123);
const COLOR_TEXT: Color = Color::rgb(200, 200, 200);
const COLOR_TEXT_ACTIVE: Color = Color::rgb(20, 20, 20);

// UPDATED: Now aligns with the 9 highly distinct shapes
const SHAPE_NAMES: [&str; 9] = [
    "Saw", "Sqr", "Pls", // Row 1
    "Org", "Sin", "Acd", // Row 2
    "Gls", "Pno", "Emp", // Row 3
];

#[derive(Lens)]
pub struct ShapeGrid {
    param_base: ParamWidgetBase,
    hover_index: Option<usize>,
    // Use RefCell to allow loading the font inside the immutable draw() method
    font_id: RefCell<Option<FontId>>,
}

impl ShapeGrid {
    pub fn new<L, Params, P, FMap>(
        cx: &'_ mut Context,
        params: L,
        params_to_param: FMap,
    ) -> Handle<'_, Self>
    where
        L: Lens<Target = Params> + Clone,
        Params: 'static,
        P: Param + 'static,
        FMap: Fn(&Params) -> &P + Copy + 'static,
    {
        Self {
            param_base: ParamWidgetBase::new(cx, params.clone(), params_to_param),
            hover_index: None,
            font_id: RefCell::new(None),
        }
            .build(cx, |_| {})
    }

    fn get_index_at(&self, cx: &EventContext, bounds: BoundingBox) -> Option<usize> {
        // UPDATED: 3x3 Grid
        let cols = 3;
        let rows = 3;
        let mouse = cx.mouse();
        let x = mouse.cursorx - bounds.x;
        let y = mouse.cursory - bounds.y;

        if x < 0.0 || y < 0.0 || x > bounds.w || y > bounds.h {
            return None;
        }

        let cell_w = bounds.w / cols as f32;
        let cell_h = bounds.h / rows as f32;

        let col = (x / cell_w).floor() as usize;
        let row = (y / cell_h).floor() as usize;

        if col >= cols || row >= rows {
            return None;
        }

        Some(row * cols + col)
    }
}

impl View for ShapeGrid {
    fn element(&self) -> Option<&'static str> {
        Some("shape-grid")
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, meta| match window_event {
            WindowEvent::MouseDown(MouseButton::Left) => {
                let bounds = cx.bounds();
                if let Some(idx) = self.get_index_at(cx, bounds) {
                    // UPDATED: Max index is 8 for a 9-item array
                    let max_index = 8.0;
                    let norm_val = idx as f32 / max_index;

                    self.param_base.begin_set_parameter(cx);
                    self.param_base.set_normalized_value(cx, norm_val);
                    self.param_base.end_set_parameter(cx);
                }
                meta.consume();
            }
            WindowEvent::MouseMove(_, _) => {
                let bounds = cx.bounds();
                let new_hover = self.get_index_at(cx, bounds);
                if new_hover != self.hover_index {
                    self.hover_index = new_hover;
                    cx.needs_redraw();
                }
            }
            WindowEvent::MouseOut => {
                self.hover_index = None;
                cx.needs_redraw();
            }
            _ => {}
        });
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let bounds = cx.bounds();
        if bounds.w <= 0.0 || bounds.h <= 0.0 {
            return;
        }

        // --- Lazy Font Loading ---
        if self.font_id.borrow().is_none() {
            if let Ok(new_id) = canvas.add_font_mem(NOTO_SANS_LIGHT) {
                *self.font_id.borrow_mut() = Some(new_id);
            }
        }

        let current_font_id = *self.font_id.borrow();

        // --- DRAWING ---
        let norm_val = self.param_base.unmodulated_normalized_value();
        // UPDATED: Multiply by 8.0 to get 0-8 indices
        let active_index = (norm_val * 8.0).round() as usize;

        // UPDATED: 3x3 Grid
        let cols = 3;
        let rows = 3;
        let gap = 4.0;
        let cell_w = (bounds.w - (gap * (cols as f32 - 1.0))) / cols as f32;
        let cell_h = (bounds.h - (gap * (rows as f32 - 1.0))) / rows as f32;

        for r in 0..rows {
            for c in 0..cols {
                let i = r * cols + c;

                // Safety check in case of rounding errors pushing 'i' out of bounds
                if i >= SHAPE_NAMES.len() { continue; }

                let x = bounds.x + c as f32 * (cell_w + gap);
                let y = bounds.y + r as f32 * (cell_h + gap);

                let mut path = vg::Path::new();
                path.rounded_rect(x, y, cell_w, cell_h, 4.0);

                let is_active = i == active_index;
                let is_hover = self.hover_index == Some(i);

                if is_active {
                    let paint = vg::Paint::linear_gradient(
                        x,
                        y,
                        x + cell_w,
                        y + cell_h,
                        to_vg(COLOR_ACCENT_START),
                        to_vg(COLOR_ACCENT_END),
                    );
                    canvas.fill_path(&mut path, &paint);
                } else if is_hover {
                    canvas.fill_path(&mut path, &vg::Paint::color(to_vg(COLOR_CELL_HOVER)));
                } else {
                    canvas.fill_path(&mut path, &vg::Paint::color(to_vg(COLOR_CELL_OFF)));
                }

                // --- TEXT DRAWING ---
                if let Some(fid) = current_font_id {
                    let mut font_paint = vg::Paint::color(if is_active {
                        to_vg(COLOR_TEXT_ACTIVE)
                    } else {
                        to_vg(COLOR_TEXT)
                    });

                    font_paint.set_font(&[fid]); // Use the ID directly
                    font_paint.set_font_size(12.0);
                    font_paint.set_text_align(vg::Align::Center);
                    font_paint.set_text_baseline(vg::Baseline::Middle);

                    let _ = canvas.fill_text(
                        x + cell_w / 2.0,
                        y + cell_h / 2.0,
                        SHAPE_NAMES[i],
                        &font_paint,
                    );
                }

                if is_active {
                    let mut glow_path = vg::Path::new();
                    glow_path.rounded_rect(x + 0.5, y + 0.5, cell_w - 1.0, cell_h - 1.0, 4.0);
                    let mut border_paint = vg::Paint::color(vg::Color::rgba(255, 255, 255, 60));
                    border_paint.set_line_width(1.0);
                    canvas.stroke_path(&mut glow_path, &border_paint);
                }
            }
        }
    }
}

pub fn to_vg(from: Color) -> vg::Color {
    vg::Color::rgba(from.r(), from.g(), from.b(), from.a())
}