use nih_plug_vizia::vizia::{
    prelude::*,
    vg::{self, Paint, Path},
};
use std::collections::HashSet;

pub enum PianoEvent {
    NoteOn(u8),
    NoteOff(u8),
}

pub struct PianoRoll {
    pressed: HashSet<u8>,
    active_note: Option<u8>,
}

impl PianoRoll {
    const BASE_NOTE: u8 = 24; // C1
    const NUM_OCTAVES: u8 = 7;

    pub fn new(cx: &'_ mut Context) -> Handle<'_, Self> {
        Self {
            pressed: HashSet::new(),
            active_note: None,
        }
        .build(cx, |_| {})
        .height(Pixels(110.0))
        .width(Stretch(1.0))
        .background_color(Color::rgb(12, 12, 12))
        .border_width(Pixels(1.0))
        .border_color(Color::rgb(31, 31, 31))
        .navigable(true)
        .role(Role::GenericContainer)
    }

    fn total_white_keys() -> usize {
        (Self::NUM_OCTAVES as usize) * 7
    }

    fn is_black(semitone: u8) -> bool {
        matches!(semitone % 12, 1 | 3 | 6 | 8 | 10)
    }

    fn black_x_offset_for_semitone(semitone: u8) -> Option<f32> {
        match semitone % 12 {
            1 => Some(0.70),  // C#
            3 => Some(1.70),  // D#
            6 => Some(3.70),  // F#
            8 => Some(4.70),  // G#
            10 => Some(5.70), // A#
            _ => None,
        }
    }

    fn note_at_position(bounds: BoundingBox, x: f32, y: f32) -> Option<u8> {
        let lx = x - bounds.x;
        let ly = y - bounds.y;
        if lx < 0.0 || ly < 0.0 || lx > bounds.w || ly > bounds.h {
            return None;
        }

        let white_count = Self::total_white_keys();
        if white_count == 0 {
            return None;
        }

        let white_w = bounds.w / white_count as f32;
        let white_h = bounds.h;

        let black_h = white_h * 0.62;
        let black_w = white_w * 0.62;

        // 1) black keys first
        let total_notes = (Self::NUM_OCTAVES as usize) * 12;
        for i in 0..total_notes {
            let note = Self::BASE_NOTE as i32 + i as i32;
            let semitone = (note as u8) % 12;
            if !Self::is_black(semitone) {
                continue;
            }

            let octave = i / 12;
            let base_white_index = octave * 7;

            let offset = Self::black_x_offset_for_semitone(semitone)?;
            let bx = (base_white_index as f32 + offset) * white_w - (black_w * 0.5);
            let by = 0.0;

            if lx >= bx && lx <= bx + black_w && ly >= by && ly <= by + black_h {
                return Some(note as u8);
            }
        }

        // 2) white keys
        let white_i = (lx / white_w).floor() as i32;
        if white_i < 0 || white_i as usize >= white_count {
            return None;
        }

        let octave = (white_i as usize) / 7;
        let within = (white_i as usize) % 7;
        let semitone = match within {
            0 => 0,  // C
            1 => 2,  // D
            2 => 4,  // E
            3 => 5,  // F
            4 => 7,  // G
            5 => 9,  // A
            6 => 11, // B
            _ => return None,
        };

        let note = Self::BASE_NOTE as i32 + (octave as i32) * 12 + semitone as i32;
        Some(note as u8)
    }
}

impl View for PianoRoll {
    fn element(&self) -> Option<&'static str> {
        Some("pianoroll")
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, _| match window_event {
            WindowEvent::MouseDown(MouseButton::Left) => {
                cx.focus_with_visibility(false);
                cx.capture();

                let b = cx.bounds();
                let mx = cx.mouse().cursorx;
                let my = cx.mouse().cursory;

                if let Some(note) = PianoRoll::note_at_position(b, mx, my) {
                    self.active_note = Some(note);
                    self.pressed.insert(note);
                    cx.emit(PianoEvent::NoteOn(note));
                    cx.needs_redraw();
                }
            }

            WindowEvent::MouseMove(_, _) => {
                // Drag-to-change-note while held
                if cx.mouse().left.state == MouseButtonState::Pressed {
                    let b = cx.bounds();
                    let mx = cx.mouse().cursorx;
                    let my = cx.mouse().cursory;

                    let new_note = PianoRoll::note_at_position(b, mx, my);
                    if new_note != self.active_note {
                        if let Some(old) = self.active_note.take() {
                            if self.pressed.remove(&old) {
                                cx.emit(PianoEvent::NoteOff(old));
                            }
                        }
                        if let Some(n) = new_note {
                            self.active_note = Some(n);
                            self.pressed.insert(n);
                            cx.emit(PianoEvent::NoteOn(n));
                        }
                        cx.needs_redraw();
                    }
                }
            }

            WindowEvent::MouseUp(MouseButton::Left) => {
                cx.release();
                if let Some(note) = self.active_note.take() {
                    if self.pressed.remove(&note) {
                        cx.emit(PianoEvent::NoteOff(note));
                        cx.needs_redraw();
                    }
                }
            }

            WindowEvent::MouseLeave => {
                if let Some(note) = self.active_note.take() {
                    if self.pressed.remove(&note) {
                        cx.emit(PianoEvent::NoteOff(note));
                        cx.needs_redraw();
                    }
                }
            }

            _ => {}
        });
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        // Keep Vizia styling (bg/border)
        let mut path = cx.build_path();
        cx.draw_background(canvas, &mut path);
        cx.draw_border(canvas, &mut path);

        let bounds = cx.bounds();
        let white_count = PianoRoll::total_white_keys();
        if white_count == 0 || bounds.w <= 1.0 || bounds.h <= 1.0 {
            return;
        }

        let white_w = bounds.w / white_count as f32;
        let white_h = bounds.h;

        let black_h = white_h * 0.62;
        let black_w = white_w * 0.62;

        // femtovg Paints
        let white = Paint::color(to_vg(Color::rgb(32, 32, 32)));
        let white_pressed = Paint::color(to_vg(Color::rgb(67, 54, 252)));
        let black = Paint::color(to_vg(Color::rgb(184, 184, 184)));
        let black_pressed = Paint::color(to_vg(Color::rgb(67, 64, 233)));

        let mut stroke_paint = Paint::color(to_vg(Color::rgb(70, 70, 70)));
        stroke_paint.set_line_width(1.0);

        // White keys
        for i in 0..white_count {
            let x = bounds.x + i as f32 * white_w;
            let y = bounds.y;

            let octave = i / 7;
            let within = i % 7;
            let semitone = match within {
                0 => 0,
                1 => 2,
                2 => 4,
                3 => 5,
                4 => 7,
                5 => 9,
                6 => 11,
                _ => 0,
            };
            let note = PianoRoll::BASE_NOTE + (octave as u8) * 12 + semitone as u8;

            let fill = if self.pressed.contains(&note) {
                &white_pressed
            } else {
                &white
            };

            let mut p = Path::new();
            p.rect(x, y, white_w, white_h);
            canvas.fill_path(&p, fill);
            canvas.stroke_path(&p, &stroke_paint);
        }

        // Black keys (overlay)
        let total_notes = (PianoRoll::NUM_OCTAVES as usize) * 12;
        for i in 0..total_notes {
            let note = PianoRoll::BASE_NOTE as i32 + i as i32;
            let semitone = (note as u8) % 12;
            if !PianoRoll::is_black(semitone) {
                continue;
            }

            let octave = i / 12;
            let base_white_index = octave * 7;

            let offset = match PianoRoll::black_x_offset_for_semitone(semitone) {
                Some(o) => o,
                None => continue,
            };

            let bx = bounds.x + (base_white_index as f32 + offset) * white_w - (black_w * 0.5);
            let by = bounds.y;

            let note_u8 = note as u8;
            let fill = if self.pressed.contains(&note_u8) {
                &black_pressed
            } else {
                &black
            };

            let mut p = Path::new();
            p.rounded_rect(bx, by, black_w, black_h, 2.0);
            canvas.fill_path(&p, fill);
        }
    }
}

pub fn to_vg(from: Color) -> vg::Color {
    vg::Color::rgba(from.r(), from.g(), from.b(), from.a())
}
