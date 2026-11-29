// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The field itself: the dotted disc, its rings and labels, the centre mark
//! and one avatar per candidate with its score pill.

use std::time::Duration;

use isonomic_ui::base::{Easing, PressableExt as _, transition};
use isonomic_ui::{
    AnyElement, KeyDownEvent, PathBuilder, Pixels, canvas, fill, point, relative, size, white,
};

use super::*;
use crate::common::{ease, ease_out, over};

/// How long one ring of dots takes to fade in, and the wait between rings.
const RING_FADE: f32 = 300.;
const RING_STAGGER: f32 = 20.;
/// How long one avatar takes to arrive, when the first starts, and the wait
/// between avatars.
const AVATAR_IN: f32 = 250.;
const AVATAR_START: f32 = 200.;
const AVATAR_STAGGER: f32 = 40.;

/// How far into its own entrance something is, eased, at `elapsed` ms.
fn arrived(elapsed: f32, start: f32, length: f32) -> f32 {
    ease_out().sample(((elapsed - start) / length).clamp(0., 1.))
}

/// A zero-sized box at a point of the field, for centring things on it.
fn anchor(x: f32, y: f32) -> Div {
    div()
        .absolute()
        .left(relative(x / W))
        .top(relative(y / H))
        .size_0()
        .flex()
        .items_center()
        .justify_center()
}

impl FitField {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_field(
        &self,
        totals: &[f64],
        spots: &[Spot],
        colors: &[Hsla],
        floor: f64,
        state: &Entity<FieldState>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let count = spots.len();
        let sectors = self.categories.len().max(1);
        let strong = self.strong();
        let now = *state.read(cx);
        let focused = focus.is_focused(window);
        // A keyboard pick lets go when focus leaves the field.
        let active = now
            .picked
            .filter(|ix| *ix < self.candidates.len())
            .filter(|_| !now.keyboard || focused);
        let measured = window
            .use_keyed_state(self.part("bounds"), cx, |_, _| {
                Rc::new(Cell::new(Bounds::<Pixels>::default()))
            })
            .read(cx)
            .clone();
        let width = f32::from(measured.get().size.width);
        let width = if width > 0. { width } else { W };

        let mut counts = vec![0usize; sectors];
        for one in &self.candidates {
            if let Some(slot) = counts.get_mut(one.category) {
                *slot += 1;
            }
        }
        let rows = dot_field(&counts);
        let entrance = (RING_FADE + RING_STAGGER * rows.len() as f32)
            .max(AVATAR_START + AVATAR_STAGGER * count as f32 + AVATAR_IN);
        let elapsed = Presence::new(self.part("appear"), true)
            .transition(
                Transition::new(Duration::from_millis(entrance as u64)).easing(Easing::Linear),
            )
            .sample(window, cx)
            .progress
            * entrance;

        // Per avatar: brought forward, dimmed behind another, and named.
        struct Look {
            on: f32,
            dim: f32,
            pill: f32,
        }
        let looks: Vec<Look> = spots
            .iter()
            .map(|spot| {
                let ix = spot.candidate;
                let on = active == Some(ix);
                let named = on || totals[ix] >= strong;
                Look {
                    on: look::hover_fade(self.part(format!("avatar-on-{ix}")), on, window, cx),
                    dim: transition(
                        self.part(format!("avatar-dim-{ix}")),
                        if active.is_some() && !on { 1. } else { 0. },
                        over(150, ease()),
                        window,
                        cx,
                    ),
                    pill: transition(
                        self.part(format!("avatar-pill-{ix}")),
                        if named { 1. } else { 0. },
                        over(if named { 200 } else { 140 }, ease_out()),
                        window,
                        cx,
                    ),
                }
            })
            .collect();

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let brand = theme.table_active_border;
        let inset = theme.background;
        let raised = look::mix(theme.background, theme.foreground, 0.08);
        let ring = theme.ring;
        let mono = theme.mono_font_family.clone();

        // Unique ring scores, high to low; the first is the strong line.
        let mut scores: Vec<f64> = self.thresholds.iter().map(|one| one.score).collect();
        scores.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let strong_r = radius_at(strong, floor);
        let ring_radii: Vec<(f32, bool)> = scores
            .iter()
            .map(|score| (radius_at(*score, floor), (*score - strong).abs() < 1e-9))
            .collect();

        let seen = measured;
        let paint = canvas(
            move |bounds, _, _| seen.set(bounds),
            move |bounds, _, window, _| {
                let scale = f32::from(bounds.size.width) / W;
                let at = |(x, y): (f32, f32)| {
                    point(bounds.left() + px(x * scale), bounds.top() + px(y * scale))
                };
                let circle_points = |r: f32| -> Vec<_> {
                    let steps = 160;
                    (0..=steps)
                        .map(|step| {
                            let angle = step as f32 / steps as f32 * TAU;
                            at((CX + r * angle.cos(), CY + r * angle.sin()))
                        })
                        .collect()
                };
                let stroke = |window: &mut Window, r: f32, width: f32, dash: bool, color: Hsla| {
                    let points = circle_points(r);
                    let mut path = PathBuilder::stroke(px(width * scale));
                    if dash {
                        path = path.dash_array(&[px(3. * scale), px(4. * scale)]);
                    }
                    path.move_to(points[0]);
                    for spot in &points[1..] {
                        path.line_to(*spot);
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                };

                stroke(window, R, 1., false, ink.opacity(0.1));
                let mut disc = PathBuilder::fill();
                disc.add_polygon(&circle_points(strong_r), true);
                if let Ok(disc) = disc.build() {
                    window.paint_path(disc, ink.opacity(0.04));
                }

                for (ring, (r, dots)) in rows.iter().enumerate() {
                    let shown = arrived(elapsed, ring as f32 * RING_STAGGER, RING_FADE);
                    if shown <= 0. {
                        continue;
                    }
                    let lit = if *r <= strong_r {
                        brand.opacity(0.75)
                    } else {
                        ink.opacity(0.3)
                    };
                    let unlit = ink.opacity(0.15);
                    for dot in dots {
                        let color = if dot.on { lit } else { unlit };
                        let half = dot.size * scale;
                        let centre = at((dot.x, dot.y));
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(centre.x - px(half), centre.y - px(half)),
                                    size(px(half * 2.), px(half * 2.)),
                                ),
                                color.opacity(color.a * shown),
                            )
                            .corner_radii(px(half)),
                        );
                    }
                }

                for (r, is_strong) in &ring_radii {
                    let color = if *is_strong {
                        brand.opacity(0.7)
                    } else {
                        ink.opacity(0.25)
                    };
                    stroke(window, *r, 1.25, true, color);
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        let current_sector = active.map(|ix| self.candidates[ix].category);
        let sector_labels = self.categories.iter().enumerate().map(|(s, name)| {
            let turn = s as f32 / sectors as f32;
            let (x, y) = field_point(turn, R + 14.);
            let angle = turn * TAU - TAU / 4.;
            let (cos, sin) = (angle.cos(), angle.sin());
            anchor(x, y)
                .when(cos > 0.3, |this| this.justify_start())
                .when(cos < -0.3, |this| this.justify_end())
                .when(sin > 0.3, |this| this.items_start())
                .when(sin < -0.3, |this| this.items_end())
                .child(
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .text_caption()
                        .text_color(if current_sector == Some(s) {
                            ink
                        } else {
                            quiet
                        })
                        .child(name.clone()),
                )
        });

        // Ring labels sit on the sector gap nearest seven o'clock, where no
        // avatar does.
        let gap = ((0.62 * sectors as f32 - 0.5).round() + 0.5) / sectors as f32;
        let ring_labels = scores.iter().map(|score| {
            let (x, y) = field_point(gap, radius_at(*score, floor));
            let is_strong = (*score - strong).abs() < 1e-9;
            anchor(x, y).child(
                div()
                    .flex_none()
                    .rounded_full()
                    .bg(inset)
                    .px(px(4.))
                    .font_family(mono.clone())
                    .text_size(px(10.))
                    .line_height(px(14.))
                    .text_color(if is_strong { brand } else { quiet })
                    .child(percent(*score)),
            )
        });

        let centre = anchor(CX, CY).child(
            div()
                .flex_none()
                .size(px(36.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(brand)
                .text_color(white())
                .child(Icon::new(self.icon).size(px(16.))),
        );

        let ids: Rc<Vec<SharedString>> =
            Rc::new(self.candidates.iter().map(|one| one.id.clone()).collect());
        let mut avatars: Vec<(bool, Div, Option<Div>)> = spots
            .iter()
            .zip(&looks)
            .enumerate()
            .map(|(turn, (spot, look))| {
                let ix = spot.candidate;
                let candidate = &self.candidates[ix];
                let shown = arrived(
                    elapsed,
                    AVATAR_START + AVATAR_STAGGER * turn as f32,
                    AVATAR_IN,
                );
                let grow = 0.85 + 0.15 * shown;
                let initials: SharedString = candidate
                    .initials
                    .clone()
                    .unwrap_or_else(|| initials_of(&candidate.name).into());
                let right = pill_on_right(spot.x, candidate.name.chars().count(), width);
                let above = totals[ix] >= strong;
                let pill = (look.pill > 0.).then(|| {
                    let side = div()
                        .absolute()
                        .top(px(-12.))
                        .h(px(24.))
                        .flex()
                        .items_center();
                    if right {
                        side.left(px(22.))
                    } else {
                        side.right(px(22.))
                    }
                    .opacity(look.pill * (1. - 0.6 * look.dim))
                    .child(
                        h_flex()
                            .flex_none()
                            .gap(px(6.))
                            .rounded_full()
                            .bg(raised)
                            .px(px(10.))
                            .py(px(4.))
                            .text_caption()
                            .text_color(ink)
                            .whitespace_nowrap()
                            .child(
                                div()
                                    .max_w(px(128.))
                                    .truncate()
                                    .child(candidate.name.clone()),
                            )
                            .child(
                                div()
                                    .font_family(mono.clone())
                                    .text_color(if above { brand } else { quiet })
                                    .child(percent(totals[ix])),
                            ),
                    )
                });
                let hover_state = state.clone();
                let click_state = state.clone();
                let click_ids = ids.clone();
                let click_select = self.on_select.clone();
                let click_focus = focus.clone();
                let avatar = div()
                    .id(self.part(format!("avatar-{ix}")))
                    .test_support()
                    .relative()
                    .flex_none()
                    .pressable(true)
                    .opacity(shown * (1. - 0.6 * look.dim))
                    .on_hover(move |over, _, cx| {
                        if *over {
                            hover_state.update(cx, |state, cx| {
                                if state.picked != Some(ix) || state.keyboard {
                                    state.picked = Some(ix);
                                    state.keyboard = false;
                                    cx.notify();
                                }
                            });
                        }
                    })
                    .on_click(move |_, window, cx| {
                        window.focus(&click_focus, cx);
                        set_picked(
                            &click_state,
                            Some(ix),
                            false,
                            &click_ids,
                            click_select.as_ref(),
                            window,
                            cx,
                        );
                    })
                    .child(
                        div()
                            .rounded_full()
                            .p(px(2. * grow))
                            .bg(look::mix(inset, ink, look.on))
                            .child(
                                div()
                                    .size(px(28. * grow))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(colors[ix])
                                    .text_color(white())
                                    .text_size(px(11. * grow))
                                    .line_height(px(14.))
                                    .font_medium()
                                    .child(initials),
                            ),
                    );
                (
                    active == Some(ix),
                    anchor(spot.x, spot.y).child(avatar),
                    pill.map(|pill| anchor(spot.x, spot.y).child(pill)),
                )
            })
            .collect();
        // The one brought forward is drawn last, over its neighbours.
        avatars.sort_by_key(|(on, _, _)| *on);
        // Pills ride above every avatar, so a name is never hidden.
        let pills: Vec<Div> = avatars
            .iter_mut()
            .filter_map(|(_, _, pill)| pill.take())
            .collect();

        let best = ranked(totals).first().copied();
        let summary = match best {
            Some(best) => format!(
                "{}: {} of {} above {}. Best fit {}, {}. Arrow keys step round the field.",
                self.title,
                totals.iter().filter(|total| **total >= strong).count(),
                count,
                percent(strong),
                self.candidates[best].name,
                percent(totals[best]),
            ),
            None => format!("{}: no candidates yet.", self.title),
        };
        let status = active.filter(|_| now.keyboard).map(|ix| {
            format!(
                "{}, {}, {}",
                self.candidates[ix].name,
                self.category_name(ix),
                percent(totals[ix])
            )
        });

        let order: Vec<usize> = spots.iter().map(|spot| spot.candidate).collect();
        let key_state = state.clone();
        let key_ids = ids;
        let key_select = self.on_select.clone();
        let leave_state = state.clone();
        div()
            .id(self.part("field"))
            .test_support()
            .track_focus(focus)
            .relative()
            .w_full()
            .aspect_ratio(W / H)
            .rounded(px(12.))
            .border_2()
            .border_color(ring.opacity(0.))
            .focus_visible(move |style| style.border_color(ring))
            .role(Role::Group)
            .aria_label(summary)
            .on_hover(move |over, _, cx| {
                if !*over {
                    leave_state.update(cx, |state, cx| {
                        if !state.keyboard && state.picked.is_some() {
                            state.picked = None;
                            cx.notify();
                        }
                    });
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if count == 0 {
                    return;
                }
                let now = key_state.read(cx).picked;
                let at = now.and_then(|ix| order.iter().position(|one| *one == ix));
                let last = count - 1;
                let next = match event.keystroke.key.as_str() {
                    "right" | "down" => Some(at.map_or(0, |at| (at + 1) % count)),
                    "left" | "up" => Some(at.map_or(last, |at| (at + last) % count)),
                    "home" => Some(0),
                    "end" => Some(last),
                    "escape" => None,
                    _ => return,
                };
                let next = next.map(|at| order[at]);
                set_picked(
                    &key_state,
                    next,
                    true,
                    &key_ids,
                    key_select.as_ref(),
                    window,
                    cx,
                );
                cx.stop_propagation();
            })
            .child(paint)
            .children(sector_labels)
            .children(ring_labels)
            .child(centre)
            .children(avatars.into_iter().map(|(_, avatar, _)| avatar))
            .children(pills)
            .child(
                div()
                    .id(self.part("status"))
                    .absolute()
                    .size_0()
                    .overflow_hidden()
                    .role(Role::Status)
                    .aria_label(status.unwrap_or_default()),
            )
            .into_any_element()
    }
}
