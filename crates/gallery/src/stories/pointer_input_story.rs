// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{cell::Cell, rc::Rc};

use isonomic_ui::base::{PointerEventExt as _, PointerKind, PointerSample, PressureWidth};
use isonomic_ui::component::{ActiveTheme as _, button::Button, h_flex, v_flex};
use isonomic_ui::*;

use crate::section;

mod lean;

/// One point of a stroke: where it is in the pad, and how wide the stroke is
/// there.
type StrokePoint = (Point<Pixels>, Pixels);

pub struct PointerInputStory {
    strokes: Vec<Vec<StrokePoint>>,
    drawing: bool,
    /// The pointer left the pad mid-stroke: where it comes back, a new
    /// stroke begins, so the two places are not joined by a line.
    left_pad: bool,
    last: PointerSample,
    /// Where the pad was last drawn, to place a pointer position inside it.
    pad: Rc<Cell<Bounds<Pixels>>>,
}

impl super::Story for PointerInputStory {
    fn title() -> &'static str {
        "Pointer Input"
    }

    fn description() -> &'static str {
        "Stylus pressure, tilt and pointer kind on pointer events, and strokes whose width follows the pressure."
    }

    fn new_view(_: &mut Window, cx: &mut App) -> Entity<impl Render> {
        cx.new(|_| Self::new())
    }
}

fn pen_width() -> PressureWidth {
    PressureWidth::new(px(1.), px(12.))
}

/// Paints a stroke as a run of segments, each as wide at its ends as the
/// stroke is there, with round joints.
fn paint_stroke(points: &[StrokePoint], origin: Point<Pixels>, color: Hsla, window: &mut Window) {
    let dot = |(at, width): StrokePoint, window: &mut Window| {
        let width = width.max(px(1.));
        let corner = origin + at - point(width / 2., width / 2.);
        window.paint_quad(
            fill(Bounds::new(corner, size(width, width)), color).corner_radii(width / 2.),
        );
    };
    for pair in points.windows(2) {
        let ((from, from_width), (to, to_width)) = (pair[0], pair[1]);
        let (dx, dy) = (f32::from(to.x - from.x), f32::from(to.y - from.y));
        let length = dx.hypot(dy);
        if length > 0. {
            // The unit vector across the segment.
            let (nx, ny) = (-dy / length, dx / length);
            let side = |at: Point<Pixels>, width: Pixels, sign: f32| {
                let half = f32::from(width.max(px(1.))) / 2. * sign;
                origin + at + point(px(nx * half), px(ny * half))
            };
            let mut builder = PathBuilder::fill();
            builder.move_to(side(from, from_width, 1.));
            builder.line_to(side(to, to_width, 1.));
            builder.line_to(side(to, to_width, -1.));
            builder.line_to(side(from, from_width, -1.));
            builder.close();
            if let Ok(path) = builder.build() {
                window.paint_path(path, color);
            }
        }
        dot(pair[0], window);
    }
    if let Some(last) = points.last() {
        dot(*last, window);
    }
}

/// A wave pressed lightly at both ends and hardest in the middle.
fn sample_stroke(width: PressureWidth, top: Pixels, span: Pixels) -> Vec<StrokePoint> {
    const STEPS: usize = 96;
    (0..=STEPS)
        .map(|step| {
            let along = step as f32 / STEPS as f32;
            let pressure = (along * std::f32::consts::PI).sin();
            let x = px(16.) + (span - px(32.)) * along;
            let y = top + px(10.) * (along * std::f32::consts::TAU * 2.).sin();
            (point(x, y), width.width(&PointerSample::pen(pressure)))
        })
        .collect()
}

fn kind_name(kind: PointerKind) -> &'static str {
    match kind {
        PointerKind::Pen => "Pen",
        PointerKind::Eraser => "Eraser",
        PointerKind::Touch => "Touch",
        _ => "Mouse",
    }
}

fn reading(label: &'static str, value: String, cx: &App) -> impl IntoElement {
    v_flex()
        .min_w(px(96.))
        .gap_0p5()
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(div().text_sm().child(value))
}

impl PointerInputStory {
    fn new() -> Self {
        Self {
            strokes: Vec::new(),
            drawing: false,
            left_pad: false,
            last: PointerSample::default(),
            pad: Rc::default(),
        }
    }

    fn place(&self, position: Point<Pixels>) -> Point<Pixels> {
        position - self.pad.get().origin
    }

    fn extend(&mut self, position: Point<Pixels>, sample: PointerSample) {
        let point = (self.place(position), pen_width().width(&sample));
        if std::mem::take(&mut self.left_pad) {
            self.strokes.push(Vec::new());
        }
        // A pointer held still repeats its last move; one point is enough.
        if let Some(stroke) = self.strokes.last_mut()
            && stroke.last() != Some(&point)
        {
            stroke.push(point);
        }
    }

    fn render_pad(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let strokes = self.strokes.clone();
        let pad = self.pad.clone();
        let ink = cx.theme().foreground;
        div()
            .id("pointer-input-pad")
            .w_full()
            .h(px(260.))
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .overflow_hidden()
            .cursor_crosshair()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    let sample = event.pointer_sample();
                    this.drawing = true;
                    this.left_pad = false;
                    this.last = sample;
                    this.strokes.push(Vec::new());
                    this.extend(event.position, sample);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let sample = event.pointer_sample();
                this.last = sample;
                if this.drawing && event.pressed_button == Some(MouseButton::Left) {
                    this.extend(event.position, sample);
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, _, cx| {
                    this.drawing = false;
                    this.last = event.pointer_sample();
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, _, cx| {
                    this.drawing = false;
                    this.last = event.pointer_sample();
                    cx.notify();
                }),
            )
            .on_hover(cx.listener(|this, hovered: &bool, _, _| {
                if this.drawing && !hovered {
                    this.left_pad = true;
                }
            }))
            .child(
                canvas(
                    move |bounds, _, _| pad.set(bounds),
                    move |bounds, _, window, _| {
                        for stroke in &strokes {
                            paint_stroke(stroke, bounds.origin, ink, window);
                        }
                    },
                )
                .size_full(),
            )
    }
}

impl Render for PointerInputStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let last = self.last;
        let ink = cx.theme().foreground;
        v_flex()
            .gap_3()
            .child(
                section("Drawing pad")
                    .description(
                        "Draw with a stylus and the stroke widens as you press. A mouse \
                         measures no pressure, so it draws at the middle width.",
                    )
                    .child(
                        v_flex().w_full().gap_3().child(self.render_pad(cx)).child(
                            h_flex()
                                .w_full()
                                .flex_wrap()
                                .gap_4()
                                .items_end()
                                .child(reading("Kind", kind_name(last.kind).into(), cx))
                                .child(reading(
                                    "Pressure",
                                    if last.has_pressure {
                                        format!("{:.2}", last.pressure)
                                    } else {
                                        format!("{:.2} (not measured)", last.pressure)
                                    },
                                    cx,
                                ))
                                .child(reading(
                                    "Tilt",
                                    format!("{:.0}°, {:.0}°", last.tilt_x, last.tilt_y),
                                    cx,
                                ))
                                .child(reading(
                                    "Altitude, azimuth",
                                    format!("{:.0}°, {:.0}°", last.altitude(), last.azimuth()),
                                    cx,
                                ))
                                .child(reading("Twist", format!("{:.0}°", last.twist), cx))
                                .child(lean::lean_readout(last, cx))
                                .child(reading(
                                    "Width",
                                    format!("{:.1} px", f32::from(pen_width().width(&last))),
                                    cx,
                                ))
                                .child(div().flex_1())
                                .child(Button::new("pointer-input-clear").label("Clear").on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.strokes.clear();
                                        this.drawing = false;
                                        cx.notify();
                                    }),
                                )),
                        ),
                    ),
            )
            .child(
                section("Pressure to width")
                    .description(
                        "The same stroke, pressed lightly at the ends and hardest in the \
                         middle: with a linear response, with a curve of 2 that keeps a light \
                         touch thin, and with a curve of 0.5 that widens early.",
                    )
                    .child(
                        div().w_full().h(px(150.)).child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    let widths = [
                                        pen_width(),
                                        pen_width().curve(2.),
                                        pen_width().curve(0.5),
                                    ];
                                    for (row, width) in widths.into_iter().enumerate() {
                                        let top = px(30. + 45. * row as f32);
                                        let stroke = sample_stroke(width, top, bounds.size.width);
                                        paint_stroke(&stroke, bounds.origin, ink, window);
                                    }
                                },
                            )
                            .size_full(),
                        ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    // The glob also carries GPUI's `test` attribute; keep the built-in one.
    use super::*;
    #[allow(unused_imports)]
    use core::prelude::v1::test;
    use isonomic_ui::base::set_pointer_sample_override;
    use isonomic_ui::{Modifiers, TestAppContext, VisualTestContext};
    use std::{cell::RefCell, ops::Deref as _};

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn bounds_of(id: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        cx.update(|window, _| {
            isonomic_ui::base::test_support::find(window, &[], &id.into())
                .expect("story control is laid out")
                .bounds()
        })
    }

    /// Presses at `from` with one sample and drags to `to` with another.
    fn drag(
        from: (Point<Pixels>, Option<PointerSample>),
        to: (Point<Pixels>, Option<PointerSample>),
        cx: &mut VisualTestContext,
    ) {
        let none = Modifiers::default();
        set_pointer_sample_override(from.1);
        cx.simulate_mouse_down(from.0, MouseButton::Left, none);
        set_pointer_sample_override(to.1);
        cx.simulate_mouse_move(to.0, MouseButton::Left, none);
        cx.simulate_mouse_up(to.0, MouseButton::Left, none);
        set_pointer_sample_override(None);
        draw(cx);
    }

    #[isonomic_ui::test]
    fn a_stroke_is_as_wide_as_the_pressure_at_each_point(cx: &mut TestAppContext) {
        cx.update(isonomic_ui::init);
        let mounted = Rc::new(RefCell::new(None));
        let capture = mounted.clone();
        let window = cx.add_window(move |window, cx| {
            let story = cx.new(|_| PointerInputStory::new());
            *capture.borrow_mut() = Some(story.clone());
            isonomic_ui::component::Root::new(story, window, cx)
        });
        let story = mounted.borrow().clone().expect("the story is mounted");
        let mut cx = VisualTestContext::from_window(*window.deref(), cx);
        draw(&mut cx);

        let pad = story.read_with(&cx, |story, _| story.pad.get());
        assert!(pad.size.width > px(200.), "the pad is laid out");
        assert!(bounds_of("pointer-input-lean", &mut cx).size.width > px(0.));
        let start = pad.origin + point(px(20.), px(30.));
        let end = pad.origin + point(px(120.), px(60.));

        // A pen pressing lightly, then hard, leaning as it goes.
        let light = PointerSample::pen(0.);
        let hard = PointerSample::pen(1.).with_tilt(30., 0.);
        drag((start, Some(light)), (end, Some(hard)), &mut cx);
        story.read_with(&cx, |story, _| {
            assert_eq!(
                story.strokes,
                [vec![
                    (point(px(20.), px(30.)), px(1.)),
                    (point(px(120.), px(60.)), px(12.)),
                ]]
            );
            assert!(!story.drawing);
        });

        // A mouse measures no pressure and draws at the middle width.
        drag((start, None), (end, None), &mut cx);
        story.read_with(&cx, |story, _| {
            assert_eq!(story.strokes.len(), 2);
            assert!(story.strokes[1].iter().all(|(_, width)| *width == px(6.5)));
            assert_eq!(story.last, PointerSample::mouse(false));
        });

        // Moving without a button held shows the reading and draws nothing.
        set_pointer_sample_override(Some(hard));
        cx.simulate_mouse_move(start, None, Modifiers::default());
        set_pointer_sample_override(None);
        draw(&mut cx);
        story.read_with(&cx, |story, _| {
            assert_eq!(story.last, PointerSample::pen(0.).with_tilt(30., 0.));
            assert_eq!(story.strokes.len(), 2);
        });

        // A pointer held still repeats its move and adds no point; one that
        // leaves the pad and comes back starts a new stroke.
        let none = Modifiers::default();
        let outside = pad.origin - point(px(8.), px(8.));
        set_pointer_sample_override(Some(hard));
        cx.simulate_mouse_down(start, MouseButton::Left, none);
        cx.simulate_mouse_move(end, MouseButton::Left, none);
        cx.simulate_mouse_move(end, MouseButton::Left, none);
        draw(&mut cx);
        cx.simulate_mouse_move(outside, MouseButton::Left, none);
        draw(&mut cx);
        cx.simulate_mouse_move(start, MouseButton::Left, none);
        cx.simulate_mouse_up(outside, MouseButton::Left, none);
        set_pointer_sample_override(None);
        draw(&mut cx);
        story.read_with(&cx, |story, _| {
            assert_eq!(story.strokes.len(), 4);
            assert_eq!(story.strokes[2].len(), 2);
            assert_eq!(story.strokes[3], [(point(px(20.), px(30.)), px(12.))]);
            assert!(!story.drawing);
            assert_eq!(story.last.pressure, 0.);
        });

        let clear = bounds_of("pointer-input-clear", &mut cx);
        cx.simulate_click(clear.center(), Modifiers::default());
        draw(&mut cx);
        story.read_with(&cx, |story, _| assert!(story.strokes.is_empty()));
    }
}
