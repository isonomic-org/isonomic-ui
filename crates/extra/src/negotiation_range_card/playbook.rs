// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The editable layout: the market as a grid of dot columns over a track
//! with two handles, the fallback (walk-away below it) and the preferred
//! line, a legend of the three zones, and Apply and Discard.

use std::time::Duration;

use isonomic_ui::base::{Easing, PressableExt as _, transition};
use isonomic_ui::component::{
    Disableable as _,
    button::{Button, ButtonVariants as _},
    rolling_number::RollingNumber,
};
use isonomic_ui::{
    AnyElement, Div, FocusHandle, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, fill,
    size,
};

use super::*;
use crate::common::{ease_out, faded, over};

/// The most dots a column stacks; past that one dot stands for several.
const PLAYBOOK_ROWS: usize = 16;
/// Dot size and the gap between dots in a column.
const DOT: f32 = 5.;
const DOT_GAP: f32 = 2.5;
/// How long a clicked or proposed handle takes to glide into place.
const GLIDE_MS: u64 = 260;

/// `value` on the step grid from `min`, kept between `min` and `max`.
pub fn snap(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let step = step.max(1e-9);
    let snapped = ((value - min) / step).round() * step + min;
    // Trim float noise so a value round-trips to what was shown.
    ((snapped * 1e6).round() / 1e6).clamp(min, max)
}

/// The two handles (fallback, preferred) after `which` (0 the fallback, 1 the
/// preferred) is moved towards `raw`. They stay on the step grid, inside
/// `min` to `max`, and at least `gap` apart.
pub fn move_handle(
    marks: (f64, f64),
    which: usize,
    raw: f64,
    (min, max): (f64, f64),
    step: f64,
    gap: f64,
) -> (f64, f64) {
    let value = snap(raw, min, max, step);
    if which == 0 {
        (value.clamp(min, (marks.1 - gap).max(min)), marks.1)
    } else {
        (marks.0, value.clamp((marks.0 + gap).min(max), max))
    }
}

/// Which handle a press at `value` takes: the nearer one, the preferred on a
/// tie.
pub fn nearer_handle(value: f64, marks: (f64, f64)) -> usize {
    if (value - marks.0).abs() < (value - marks.1).abs() {
        0
    } else {
        1
    }
}

/// How many values land on each step from `min`, `count` steps in all.
pub fn bucket_counts(values: &[f64], min: f64, step: f64, count: usize) -> Vec<usize> {
    let mut out = vec![0; count.max(1)];
    let last = out.len() - 1;
    for value in values {
        let at = ((value - min) / step.max(1e-9)).round().max(0.) as usize;
        out[at.min(last)] += 1;
    }
    out
}

/// How many of the two handles moved from the baseline.
pub fn edit_count(marks: (f64, f64), base: (f64, f64)) -> usize {
    usize::from((marks.0 - base.0).abs() > 1e-9) + usize::from((marks.1 - base.1).abs() > 1e-9)
}

/// How the handles last moved: a glide follows a press or a change from
/// outside; a drag or a key follows at once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Moving {
    #[default]
    Idle,
    Press,
    Drag,
    Key,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct PlaybookState {
    /// The handles now: fallback, preferred.
    marks: (f64, f64),
    /// What edits are counted against; Apply moves it forward.
    base: (f64, f64),
    /// The handles as last given by the caller, to notice a new proposal.
    given: (f64, f64),
    /// The handle held by the pointer.
    held: Option<usize>,
    moving: Moving,
}

/// Paints diagonal hatching inside `bounds`, clipped to its rounded left
/// end when `round_left` is set, or to a rounded square of `radius`.
fn paint_hatch(bounds: Bounds<Pixels>, radius: f32, color: Hsla, window: &mut Window) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let r = radius.min(h / 2.).min(w / 2.);
    let inside = |x: f32, y: f32| {
        if x < 0. || x > w || y < 0. || y > h {
            return false;
        }
        let cx = x.clamp(r, (w - r).max(r));
        let cy = y.clamp(r, (h - r).max(r));
        (x - cx).powi(2) + (y - cy).powi(2) <= r * r
    };
    let period = 4.5 * std::f32::consts::SQRT_2;
    let mut c = -h;
    while c < w + h {
        // Each stroke runs down and to the right: x = c + y.
        let mut run: Option<((f32, f32), (f32, f32))> = None;
        let mut y = 0.;
        while y <= h {
            let x = c + y;
            if inside(x, y) {
                run = Some(run.map_or(((x, y), (x, y)), |(from, _)| (from, (x, y))));
            }
            y += 0.5;
        }
        if let Some((from, to)) = run {
            let mut line = PathBuilder::stroke(px(1.5));
            line.move_to(point(
                bounds.origin.x + px(from.0),
                bounds.origin.y + px(from.1),
            ));
            line.line_to(point(
                bounds.origin.x + px(to.0),
                bounds.origin.y + px(to.1),
            ));
            if let Ok(path) = line.build() {
                window.paint_path(path, color);
            }
        }
        c += period;
    }
}

/// A row that places `child` at `along` (0 to 1) of its width the way a
/// label slid by its own width would: flush left at 0, flush right at 1.
fn slide_row(along: f32, child: impl IntoElement) -> Div {
    let along = along.clamp(0., 1.);
    let mut before = div().h_full();
    before.style().flex_grow = Some(along);
    before.style().flex_basis = Some(px(0.).into());
    let mut after = div().h_full();
    after.style().flex_grow = Some(1. - along);
    after.style().flex_basis = Some(px(0.).into());
    h_flex()
        .absolute()
        .inset_0()
        .child(before)
        .child(div().flex_none().child(child))
        .child(after)
}

impl NegotiationRangeCard {
    fn domain_now(&self) -> (f64, f64) {
        if let Some(domain) = self.domain {
            return domain;
        }
        let marks = [self.walk_away, self.target];
        let low = self
            .market
            .iter()
            .chain(marks.iter())
            .copied()
            .fold(f64::INFINITY, f64::min);
        let high = self
            .market
            .iter()
            .chain(marks.iter())
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        if low.is_finite() && high > low {
            (low, high)
        } else {
            (0., 1.)
        }
    }

    pub(super) fn render_playbook(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let part = |name: &str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let (min, max) = self.domain_now();
        let span = (max - min).max(1e-9);
        let step = self.step.unwrap_or(span / 24.).max(1e-9);
        let gap = step;
        let big = (span / 8. / step).round().max(1.) * step;
        let given = (
            snap(self.walk_away, min, max, step),
            snap(self.target, min, max, step),
        );
        let state = window.use_keyed_state(part("playbook"), cx, |_, _| PlaybookState {
            marks: given,
            base: given,
            given,
            ..PlaybookState::default()
        });
        // A new proposal from outside glides in; the baseline stays.
        if state.read(cx).given != given {
            state.update(cx, |state, _| {
                state.given = given;
                state.marks = given;
                state.moving = Moving::Idle;
            });
        }
        let now = *state.read(cx);
        let (fallback, preferred) = now.marks;
        let edits = edit_count(now.marks, now.base);
        let at = |value: f64| ((value.clamp(min, max) - min) / span) as f32;

        let still = matches!(now.moving, Moving::Drag | Moving::Key);
        let glide = Easing::cubic_bezier(0.77, 0., 0.175, 1.).expect("static curve is valid");
        let policy =
            Transition::new(Duration::from_millis(if still { 0 } else { GLIDE_MS })).easing(glide);
        let fp = transition(
            part("fallback-at"),
            at(fallback),
            policy.clone(),
            window,
            cx,
        );
        let pp = transition(part("preferred-at"), at(preferred), policy, window, cx);

        // The market, bucketed on the step grid.
        let count = ((span / step).round() as usize + 1).max(1);
        let buckets = bucket_counts(&self.market, min, step, count);
        let peak = buckets.iter().copied().max().unwrap_or(0).max(1);
        let per = peak.div_ceil(PLAYBOOK_ROWS).max(1);
        let percentile = (share_beaten(&self.market, preferred, Side::Selling) * 100.).round();
        let tones: Vec<(f32, f32)> = (0..count)
            .map(|ix| {
                let value = min + step * ix as f64;
                let tone = over(if now.moving == Moving::Key { 0 } else { 200 }, ease_out());
                (
                    transition(
                        part(&format!("fallback-tone-{ix}")),
                        if value >= fallback { 1. } else { 0. },
                        tone.clone(),
                        window,
                        cx,
                    ),
                    transition(
                        part(&format!("preferred-tone-{ix}")),
                        if value >= preferred { 1. } else { 0. },
                        tone,
                        window,
                        cx,
                    ),
                )
            })
            .collect();

        let focuses: Vec<FocusHandle> = (0..2)
            .map(|ix| {
                window
                    .use_keyed_state(part(&format!("handle-focus-{ix}")), cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        let focused: Vec<bool> = focuses.iter().map(|one| one.is_focused(window)).collect();
        let halos: Vec<(f32, f32, f32)> = (0..2)
            .map(|ix| {
                let (hover, _) =
                    look::tracked_hover(part(&format!("handle-hover-{ix}")), true, window, cx);
                let quick = over(150, ease_out());
                (
                    transition(
                        part(&format!("handle-held-{ix}")),
                        if now.held == Some(ix) { 1. } else { 0. },
                        quick.clone(),
                        window,
                        cx,
                    ),
                    transition(
                        part(&format!("handle-focus-ring-{ix}")),
                        if focused[ix] { 1. } else { 0. },
                        quick,
                        window,
                        cx,
                    ),
                    hover,
                )
            })
            .collect();
        let track_bounds = window
            .use_keyed_state(part("track-bounds"), cx, |_, _| {
                Rc::new(Cell::new(Bounds::<Pixels>::default()))
            })
            .read(cx)
            .clone();

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let brand = theme.table_active_border;
        let brand_fill = theme.table_active;
        let mono = theme.mono_font_family.clone();
        let format = self.format.clone();
        let names = ["Walk-away", "Fallback", "Preferred"];

        // The plot: one column of slots per step, filled from the bottom.
        let plot_h = PLAYBOOK_ROWS as f32 * (DOT + DOT_GAP) - DOT_GAP;
        let paint_buckets = buckets;
        let plot = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let w = f32::from(bounds.size.width);
                let bottom = bounds.bottom();
                let empty = ink.opacity(0.06);
                let below = ink.opacity(0.2);
                let middle = ink.opacity(0.4);
                for (ix, n) in paint_buckets.iter().enumerate() {
                    let along = ix as f32 / (count.max(2) - 1) as f32;
                    let x = bounds.left() + px(along * w - DOT / 2.);
                    let dots = if *n > 0 {
                        (*n as f32 / per as f32).round().max(1.) as usize
                    } else {
                        0
                    };
                    let (fb, pf) = tones[ix];
                    let tone = look::mix(look::mix(below, middle, fb), brand, pf);
                    for k in 0..PLAYBOOK_ROWS {
                        let y = bottom - px(DOT + k as f32 * (DOT + DOT_GAP));
                        window.paint_quad(
                            fill(
                                Bounds::new(point(x, y), size(px(DOT), px(DOT))),
                                if k < dots { tone } else { empty },
                            )
                            .corner_radii(px(DOT / 2.)),
                        );
                    }
                }
                // The preferred line, dotted, through the plot.
                let x = bounds.left() + px(pp * w);
                let mut line = PathBuilder::stroke(px(1.));
                line = line.dash_array(&[px(2.), px(2.)]);
                line.move_to(point(x, bounds.top()));
                line.line_to(point(x, bottom));
                if let Ok(line) = line.build() {
                    window.paint_path(line, brand);
                }
            },
        )
        .absolute()
        .inset_0();

        let percentile_label = h_flex()
            .font_family(mono.clone())
            .text_size(px(11.))
            .line_height(px(16.))
            .whitespace_nowrap()
            .text_color(brand)
            .child(format!("p{percentile}"))
            .child(div().text_color(quiet).child(" of market"));

        // The track: hatched walk-away, quiet fallback, brand preferred.
        let held_state = state.clone();
        let seen = track_bounds.clone();
        let drag_state = state.clone();
        let drag_bounds = track_bounds.clone();
        let release_state = state.clone();
        let on_change = self.on_marks_change.clone();
        let drag_change = self.on_marks_change.clone();
        let hatch = canvas(
            move |bounds, _, _| seen.set(bounds),
            move |bounds, _, window, _| {
                let fill_h = px(8.);
                let top = bounds.top() + (bounds.size.height - fill_h) / 2.;
                let w = bounds.size.width * fp;
                let lane = Bounds::new(point(bounds.left(), top), size(w, fill_h));
                window.paint_quad(fill(lane, ink.opacity(0.05)).corner_radii(
                    isonomic_ui::Corners {
                        top_left: px(4.),
                        bottom_left: px(4.),
                        top_right: px(0.),
                        bottom_right: px(0.),
                    },
                ));
                paint_hatch(lane, 4., ink.opacity(0.24), window);
                // While a handle is held the pointer may leave the track.
                let state = drag_state.clone();
                let bounds_now = drag_bounds.clone();
                let change = drag_change.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                    let Some(which) = state.read(cx).held else {
                        return;
                    };
                    if event.pressed_button != Some(MouseButton::Left) {
                        return;
                    }
                    let b = bounds_now.get();
                    let share =
                        f32::from(event.position.x - b.left()) / f32::from(b.size.width).max(1.);
                    let raw = min + f64::from(share.clamp(0., 1.)) * span;
                    let next = state.update(cx, |state, cx| {
                        let next = move_handle(state.marks, which, raw, (min, max), step, gap);
                        state.moving = Moving::Drag;
                        if next != state.marks {
                            state.marks = next;
                            cx.notify();
                        }
                        next
                    });
                    if let Some(change) = &change {
                        change(next.0, next.1, window, cx);
                    }
                });
                let state = release_state.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                    if state.read(cx).held.is_some() {
                        state.update(cx, |state, cx| {
                            state.held = None;
                            state.moving = Moving::Idle;
                            cx.notify();
                        });
                    }
                });
            },
        )
        .absolute()
        .inset_0();

        let handle = |ix: usize, value: f64, along: f32| {
            let (held, ring, hover) = halos[ix];
            let key_state = state.clone();
            let key_change = self.on_marks_change.clone();
            let knob_color = if ix == 0 { ink } else { brand };
            let halo = look::mix(faded(ink.opacity(0.05), hover), ink.opacity(0.08), held);
            let halo = look::mix(halo, brand.opacity(0.2), ring);
            div()
                .id(part(&format!("handle-{ix}")))
                .test_support()
                .track_focus(&focuses[ix])
                .absolute()
                .top_0()
                .left(relative(along))
                .ml(px(-14.))
                .w(px(28.))
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .role(Role::Slider)
                .aria_label(format!("{} from", names[ix + 1]))
                .aria_numeric_value(value)
                .aria_min_numeric_value(if ix == 0 { min } else { fallback + gap })
                .aria_max_numeric_value(if ix == 0 { preferred - gap } else { max })
                .aria_numeric_value_step(step)
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let marks = key_state.read(cx).marks;
                    let value = if ix == 0 { marks.0 } else { marks.1 };
                    let by = if event.keystroke.modifiers.shift {
                        big
                    } else {
                        step
                    };
                    let raw = match event.keystroke.key.as_str() {
                        "right" | "up" => value + by,
                        "left" | "down" => value - by,
                        "pageup" => value + big,
                        "pagedown" => value - big,
                        "home" => min,
                        "end" => max,
                        _ => return,
                    };
                    cx.stop_propagation();
                    let next = move_handle(marks, ix, raw, (min, max), step, gap);
                    key_state.update(cx, |state, cx| {
                        state.moving = Moving::Key;
                        state.marks = next;
                        cx.notify();
                    });
                    if let Some(change) = &key_change {
                        change(next.0, next.1, window, cx);
                    }
                })
                .child(div().absolute().size(px(28.)).rounded_full().bg(halo))
                .child(
                    div()
                        .relative()
                        .w(px(10.))
                        .h(px(20. + 4. * held))
                        .rounded_full()
                        .bg(knob_color),
                )
        };

        let press_focus = focuses.clone();
        let track = div()
            .id(part("track"))
            .test_support()
            .relative()
            .mt_2()
            .h(px(32.))
            .pressable(true)
            .role(Role::Group)
            .aria_label(format!("{} thresholds", self.title))
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    let b = track_bounds.get();
                    let share =
                        f32::from(event.position.x - b.left()) / f32::from(b.size.width).max(1.);
                    let raw = min + f64::from(share.clamp(0., 1.)) * span;
                    let marks = held_state.read(cx).marks;
                    let which = nearer_handle(raw, marks);
                    let next = move_handle(marks, which, raw, (min, max), step, gap);
                    held_state.update(cx, |state, cx| {
                        state.held = Some(which);
                        state.moving = Moving::Press;
                        state.marks = next;
                        cx.notify();
                    });
                    window.focus(&press_focus[which], cx);
                    if let Some(change) = &on_change {
                        change(next.0, next.1, window, cx);
                    }
                },
            )
            .child(hatch)
            .child(
                div()
                    .absolute()
                    .top(px(12.))
                    .h(px(8.))
                    .left(relative(fp))
                    .w(relative((pp - fp).max(0.)))
                    .bg(ink.opacity(0.2)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(12.))
                    .h(px(8.))
                    .left(relative(pp))
                    .right_0()
                    .rounded_r_full()
                    .bg(brand),
            )
            .child(handle(0, fallback, fp))
            .child(handle(1, preferred, pp));

        // The axis: five even ticks, giving way to the handles' own values.
        let ticks: Vec<f64> = (0..5).map(|ix| min + span * ix as f64 / 4.).collect();
        let near = |value: f64| {
            (value - fallback).abs() < span * 0.07 || (value - preferred).abs() < span * 0.07
        };
        let axis = div()
            .relative()
            .mt_1()
            .h(px(16.))
            .font_family(mono.clone())
            .text_size(px(11.))
            .line_height(px(16.))
            .whitespace_nowrap()
            .children(ticks.iter().map(|value| {
                slide_row(
                    at(*value),
                    div()
                        .text_color(quiet)
                        .when(near(*value), |this| this.opacity(0.))
                        .child(format(*value)),
                )
            }))
            .child(slide_row(
                fp,
                div().font_medium().text_color(ink).child(format(fallback)),
            ))
            .child(slide_row(
                pp,
                div()
                    .font_medium()
                    .text_color(brand)
                    .child(format(preferred)),
            ));

        let swatch = |kind: usize| {
            let base = div().flex_none().size(px(10.)).rounded(px(3.));
            match kind {
                0 => base.relative().bg(ink.opacity(0.05)).child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_hatch(bounds, 3., ink.opacity(0.24), window)
                        },
                    )
                    .absolute()
                    .inset_0(),
                ),
                1 => base.bg(ink.opacity(0.2)),
                _ => base.bg(brand),
            }
        };
        let legend_values = [
            format!("<{}", format(fallback)),
            format!("{}–{}", format(fallback), format(preferred)),
            format!("{}+", format(preferred)),
        ];
        let legend = h_flex()
            .mt_4()
            .flex_wrap()
            .gap_x_4()
            .gap_y(px(6.))
            .text_caption()
            .text_color(quiet)
            .children((0..3).map(|ix| {
                h_flex()
                    .gap(px(6.))
                    .child(swatch(ix))
                    .child(names[ix])
                    .child(
                        div()
                            .font_family(mono.clone())
                            .text_color(ink)
                            .child(legend_values[ix].clone()),
                    )
            }));

        let note = self.note.clone().map(|note| {
            h_flex()
                .id(part("note"))
                .mb_4()
                .items_start()
                .gap_2()
                .text_size(px(13.))
                .line_height(px(20.))
                .role(Role::Status)
                .aria_label(note.clone())
                .child(
                    div()
                        .mt(px(2.))
                        .text_color(brand)
                        .child(Icon::new(CatalogIcon::Sparkles).size(px(16.))),
                )
                .child(div().flex_1().min_w_0().child(note))
        });

        let unit = self.unit.clone();
        let one_unit = unit.trim_end_matches('s').to_string();
        let caption = h_flex()
            .mb_2()
            .justify_between()
            .gap_3()
            .text_caption()
            .text_color(quiet)
            .child("Market")
            .child(div().font_family(mono.clone()).child(format!(
                "1 dot ≈ {per} {}",
                if per == 1 {
                    one_unit.as_str()
                } else {
                    unit.as_ref()
                }
            )));

        let chart = div()
            .px(px(6.))
            .child(
                div()
                    .relative()
                    .h(px(20.))
                    .child(slide_row(pp, percentile_label).items_end().pb_1()),
            )
            .child(
                div()
                    .id(part("market"))
                    .relative()
                    .h(px(plot_h))
                    .role(Role::Image)
                    .aria_label(format!(
                        "Market spread of {} {}. Preferred {} sits at p{percentile}.",
                        self.market.len(),
                        self.unit,
                        format(preferred)
                    ))
                    .child(plot),
            )
            .child(track)
            .child(axis);

        let aside = h_flex()
            .id(part("edits"))
            .gap_1()
            .rounded_full()
            .px(px(10.))
            .py(px(4.))
            .text_caption()
            .font_family(mono.clone())
            .role(Role::Status)
            .aria_label(if edits == 0 {
                "No edits".to_string()
            } else {
                format!("{edits} {}", if edits == 1 { "edit" } else { "edits" })
            })
            .map(|this| {
                if edits == 0 {
                    this.bg(ink.opacity(0.06))
                        .text_color(quiet)
                        .child("No edits")
                } else {
                    this.bg(brand_fill)
                        .text_color(brand)
                        .child(RollingNumber::grouped(part("edit-count"), edits as u64))
                        .child(if edits == 1 { "edit" } else { "edits" })
                }
            });

        let title = h_flex()
            .min_w_0()
            .when_some(self.number.clone(), |this, number| {
                this.child(
                    div()
                        .mr(px(6.))
                        .font_family(mono.clone())
                        .text_color(quiet)
                        .child(format!("§ {number}")),
                )
            })
            .child(div().truncate().child(self.title.clone()));

        let footer = (self.on_apply.is_some() || self.on_discard.is_some()).then(|| {
            let discard_state = state.clone();
            let apply_state = state.clone();
            let on_discard = self.on_discard.clone();
            let on_apply = self.on_apply.clone();
            let discard_change = self.on_marks_change.clone();
            h_flex()
                .gap_2()
                .pl_3()
                .pr_1()
                .pt_2()
                .pb(px(2.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_caption()
                        .text_color(quiet)
                        .child(if edits > 0 {
                            "Not live until applied"
                        } else {
                            "Live in the playbook"
                        }),
                )
                .when(self.on_discard.is_some(), |this| {
                    this.child(
                        Button::new(part("discard"))
                            .ghost()
                            .h(px(32.))
                            .px(px(14.))
                            .rounded_full()
                            .label("Discard")
                            .disabled(edits == 0)
                            .on_click(move |_, window, cx| {
                                let base = discard_state.read(cx).base;
                                discard_state.update(cx, |state, cx| {
                                    state.marks = base;
                                    state.moving = Moving::Idle;
                                    cx.notify();
                                });
                                if let Some(change) = &discard_change {
                                    change(base.0, base.1, window, cx);
                                }
                                if let Some(discard) = &on_discard {
                                    discard(window, cx);
                                }
                            }),
                    )
                })
                .when(self.on_apply.is_some(), |this| {
                    this.child(
                        Button::new(part("apply"))
                            .primary()
                            .h(px(32.))
                            .px(px(14.))
                            .rounded_full()
                            .icon(Icon::new(CatalogIcon::Checkmark))
                            .label("Apply")
                            .disabled(edits == 0)
                            .on_click(move |_, window, cx| {
                                let marks = apply_state.read(cx).marks;
                                apply_state.update(cx, |state, cx| {
                                    state.base = marks;
                                    cx.notify();
                                });
                                if let Some(apply) = &on_apply {
                                    apply(marks.0, marks.1, window, cx);
                                }
                            }),
                    )
                })
        });

        shell(cx)
            .id(self.id.clone())
            .max_w(px(672.))
            .child(shell_header(
                Some(Icon::new(CatalogIcon::Scales)),
                title,
                self.subtitle.clone().map(|line| line.into_any_element()),
                Some(aside.into_any_element()),
                cx,
            ))
            .child(
                panel(cx)
                    .p_4()
                    .children(note)
                    .child(caption)
                    .child(chart)
                    .child(legend),
            )
            .children(footer)
            .refine_style(&self.style)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_snap_to_the_step_inside_the_domain() {
        assert_eq!(snap(13.4, 0., 24., 1.), 13.);
        assert_eq!(snap(13.6, 0., 24., 1.), 14.);
        assert_eq!(snap(-3., 0., 24., 1.), 0.);
        assert_eq!(snap(30., 0., 24., 1.), 24.);
        assert_eq!(snap(101_200., 90_000., 160_000., 2_500.), 100_000.);
    }

    #[test]
    fn handles_keep_their_gap() {
        let marks = (6., 12.);
        assert_eq!(move_handle(marks, 0, 15., (0., 24.), 1., 1.), (11., 12.));
        assert_eq!(move_handle(marks, 1, 2., (0., 24.), 1., 1.), (6., 7.));
        assert_eq!(move_handle(marks, 1, 30., (0., 24.), 1., 1.), (6., 24.));
        assert_eq!(nearer_handle(8., marks), 0);
        assert_eq!(nearer_handle(9., marks), 1);
        assert_eq!(nearer_handle(20., marks), 1);
    }

    #[test]
    fn the_market_lands_on_the_step_grid() {
        let counts = bucket_counts(&[0., 0.4, 0.6, 2., 9.], 0., 1., 4);
        assert_eq!(counts, [2, 1, 1, 1]);
    }

    #[test]
    fn edits_count_moved_handles() {
        assert_eq!(edit_count((6., 12.), (6., 12.)), 0);
        assert_eq!(edit_count((7., 12.), (6., 12.)), 1);
        assert_eq!(edit_count((7., 13.), (6., 12.)), 2);
    }
}
