use nih_plug::prelude::Param;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg;
use nih_plug_vizia::widgets::param_base::ParamWidgetBase;

use crate::ui::editor::ui;

/// The rotation range of the knob in degrees.
const START_ANGLE: f32 = -135.0;
const END_ANGLE: f32 = 135.0;

#[derive(Lens)]
pub struct ParamKnob {
    param_base: ParamWidgetBase,
    drag_active: bool,
    drag_start_y: f32,
    drag_start_val: f32,
}

impl ParamKnob {
    pub fn new<L, Params, P, FMap>(
        cx: &mut Context,
        params: L,
        params_to_param: FMap,
        label: impl Into<String>,
    ) -> Handle<Self>
    where
        L: Lens<Target = Params> + Clone,
        Params: 'static,
        P: Param + 'static,
        FMap: Fn(&Params) -> &P + Copy + 'static,
    {
        let label_string = label.into();

        Self {
            param_base: ParamWidgetBase::new(cx, params.clone(), params_to_param),
            drag_active: false,
            drag_start_y: 0.0,
            drag_start_val: 0.0,
        }
        .build(
            cx,
            ParamWidgetBase::build_view(params, params_to_param, move |cx, param_data| {
                let param_label = label_string.clone();

                VStack::new(cx, move |cx| {
                    // 1) Static param label passed into new(...)
                    Label::new(cx, param_label.as_str())
                        .width(Stretch(1.0))
                        .height(Pixels(14.0))
                        .child_space(Stretch(1.0))
                        .font_size(11.0)
                        .color(Color::rgb(255, 255, 255)) // white text
                        .hoverable(false);

                    // 2) The knob graphic itself
                    KnobView::new(cx, param_data.clone())
                        .width(Stretch(1.0))
                        .height(Stretch(1.0))
                        .min_width(Pixels(ui::KNOB_W))
                        .min_height(Pixels(ui::KNOB_H))
                        .hoverable(false);

                    // 3) Numeric value label under the knob
                    Label::new(
                        cx,
                        param_data.make_lens(|param| {
                            param.normalized_value_to_string(
                                param.unmodulated_normalized_value(),
                                true,
                            )
                        }),
                    )
                    .width(Stretch(1.0))
                    .height(Pixels(16.0))
                    .child_space(Stretch(1.0))
                    .font_size(11.0)
                    .color(Color::rgb(200, 200, 200))
                    .hoverable(false);
                })
                .row_between(Pixels(4.0))
                .child_space(Stretch(1.0));
            }),
        )
    }
}

struct KnobView<L, Params, P, FMap>
where
    L: Lens<Target = Params> + Clone,
    Params: 'static,
    P: Param + 'static,
    FMap: Fn(&Params) -> &P + Copy + 'static,
{
    data: nih_plug_vizia::widgets::param_base::ParamWidgetData<L, Params, P, FMap>,
}

impl<L, Params, P, FMap> KnobView<L, Params, P, FMap>
where
    L: Lens<Target = Params> + Clone,
    Params: 'static,
    P: Param + 'static,
    FMap: Fn(&Params) -> &P + Copy + 'static,
{
    fn new(
        cx: &mut Context,
        data: nih_plug_vizia::widgets::param_base::ParamWidgetData<L, Params, P, FMap>,
    ) -> Handle<Self> {
        Self { data }.build(cx, |_| {})
    }
}

impl<L, Params, P, FMap> View for KnobView<L, Params, P, FMap>
where
    L: Lens<Target = Params> + Clone,
    Params: 'static,
    P: Param + 'static,
    FMap: Fn(&Params) -> &P + Copy + 'static,
{
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let bounds = cx.bounds();
        if bounds.w <= 0.0 || bounds.h <= 0.0 {
            return;
        }

        let value = self.data.param().unmodulated_normalized_value();

        // ------------------------------------------------------------
        // Inner padding so the knob does not touch the edges,
        // even if the widget is relatively small.
        // ------------------------------------------------------------
        let pad_x = 6.0;
        let pad_y = 6.0;

        let inner_x = bounds.x + pad_x;
        let inner_y = bounds.y + pad_y;
        let inner_w = (bounds.w - 2.0 * pad_x).max(0.0);
        let inner_h = (bounds.h - 2.0 * pad_y).max(0.0);

        let size = inner_w.min(inner_h);
        if size <= 0.0 {
            return;
        }

        let radius = size / 2.0 - 4.0;
        if radius <= 0.0 {
            return;
        }

        let center_x = inner_x + inner_w / 2.0;
        let center_y = inner_y + inner_h / 2.0;

        let start_rad = (START_ANGLE - 90.0).to_radians();
        let end_rad = (END_ANGLE - 90.0).to_radians();
        let current_rad = (START_ANGLE - 90.0 + (END_ANGLE - START_ANGLE) * value).to_radians();

        // ============================================================
        // 1. Flat minimalistic background
        // ============================================================
        let mut bg = vg::Path::new();
        bg.circle(center_x, center_y, radius);
        let bg_paint = vg::Paint::color(vg::Color::rgb(34, 34, 38));
        canvas.fill_path(&mut bg, &bg_paint);

        // ============================================================
        // 2. Thin outline
        // ============================================================
        let mut outline = vg::Path::new();
        outline.circle(center_x, center_y, radius);
        let mut outline_paint = vg::Paint::color(vg::Color::rgb(62, 62, 66));
        outline_paint.set_line_width(1.5);
        outline_paint.set_line_cap(vg::LineCap::Round);
        canvas.stroke_path(&mut outline, &outline_paint);

        // ============================================================
        // 3. Background arc (desaturated)
        // ============================================================
        let arc_r = radius * 0.80;
        let mut arc_bg = vg::Path::new();
        arc_bg.arc(
            center_x,
            center_y,
            arc_r,
            start_rad,
            end_rad,
            vg::Solidity::Hole,
        );

        let mut arc_bg_paint = vg::Paint::color(vg::Color::rgb(60, 60, 70));
        arc_bg_paint.set_line_width(6.0);
        arc_bg_paint.set_line_cap(vg::LineCap::Round);
        canvas.stroke_path(&mut arc_bg, &arc_bg_paint);

        // ============================================================
        // 4. Active arc (colorful gradient)
        // ============================================================
        let mut arc_active = vg::Path::new();
        arc_active.arc(
            center_x,
            center_y,
            arc_r,
            start_rad,
            current_rad,
            vg::Solidity::Hole,
        );

        let mut arc_paint = vg::Paint::linear_gradient(
            center_x - arc_r,
            center_y,
            center_x + arc_r,
            center_y,
            vg::Color::rgb(54, 252, 123),
            vg::Color::rgb(36, 102, 209),
        );
        arc_paint.set_line_width(6.0);
        arc_paint.set_line_cap(vg::LineCap::Round);
        canvas.stroke_path(&mut arc_active, &arc_paint);

        // ============================================================
        // 5. Minimalistic needle
        // ============================================================
        let mut needle = vg::Path::new();
        let nx = center_x + current_rad.cos() * (radius * 0.60);
        let ny = center_y + current_rad.sin() * (radius * 0.60);

        needle.move_to(center_x, center_y);
        needle.line_to(nx, ny);

        let mut needle_paint = vg::Paint::color(vg::Color::rgb(255, 255, 255));
        needle_paint.set_line_width(2.3);
        needle_paint.set_line_cap(vg::LineCap::Round);
        canvas.stroke_path(&mut needle, &needle_paint);

        // ============================================================
        // 6. Center dot
        // ============================================================
        let mut dot = vg::Path::new();
        dot.circle(center_x, center_y, radius * 0.13);

        let dot_paint = vg::Paint::linear_gradient(
            center_x - 3.0,
            center_y - 3.0,
            center_x + 3.0,
            center_y + 3.0,
            vg::Color::rgb(67, 138, 231),
            vg::Color::rgb(230, 45, 106),
        );
        canvas.fill_path(&mut dot, &dot_paint);
    }
}

impl View for ParamKnob {
    fn element(&self) -> Option<&'static str> {
        Some("midnight-param-knob")
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, meta| match window_event {
            // Left click: drag
            WindowEvent::MouseDown(MouseButton::Left) => {
                self.drag_active = true;

                // Capture starting state for smooth drag
                self.drag_start_y = cx.mouse().cursory;
                self.drag_start_val = self.param_base.unmodulated_normalized_value();

                cx.capture();
                cx.set_active(true);
                self.param_base.begin_set_parameter(cx);
                meta.consume();
            }

            // Right click: reset to default
            WindowEvent::MouseDown(MouseButton::Right) => {
                let default = self.param_base.default_normalized_value();

                self.param_base.begin_set_parameter(cx);
                self.param_base
                    .set_normalized_value(cx, default.clamp(0.0, 1.0));
                self.param_base.end_set_parameter(cx);

                cx.needs_redraw();
                meta.consume();
            }

            WindowEvent::MouseUp(MouseButton::Left) => {
                if self.drag_active {
                    self.drag_active = false;
                    cx.release();
                    cx.set_active(false);
                    self.param_base.end_set_parameter(cx);
                    meta.consume();
                }
            }

            WindowEvent::MouseMove(_, _) => {
                if self.drag_active {
                    // Total vertical drag since mouse down
                    let dy = cx.mouse().cursory - self.drag_start_y;

                    // Invert so dragging up increases the value
                    let delta = -dy / 250.0;

                    // Use the value at drag start as the reference
                    let new_val = (self.drag_start_val + delta).clamp(0.0, 1.0);

                    let current_val = self.param_base.unmodulated_normalized_value();
                    if (new_val - current_val).abs() > 0.0001 {
                        self.param_base.set_normalized_value(cx, new_val);
                        cx.needs_redraw();
                    }

                    meta.consume();
                }
            }

            WindowEvent::MouseScroll(_, y) => {
                // Slower scroll delta for better precision
                let delta = y * 0.02;
                let current_val = self.param_base.unmodulated_normalized_value();

                self.param_base.begin_set_parameter(cx);
                self.param_base
                    .set_normalized_value(cx, (current_val + delta).clamp(0.0, 1.0));
                self.param_base.end_set_parameter(cx);

                meta.consume();
            }

            _ => {}
        });
    }
}
