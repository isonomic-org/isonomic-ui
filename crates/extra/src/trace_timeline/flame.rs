// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The flame graph and the breakdown list.

use std::{cell::Cell, rc::Rc, time::Duration};

use isonomic_ui::base::{Easing, PressableExt as _, transition};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, Div, Stateful, canvas, ease_in_out, hsla, white,
};

use super::*;
use crate::common::over;

/// One lane of the flame graph: a 28px block and a 2px gap.
pub(super) const LANE: f32 = 30.;
/// Rough widths at 11px, for deciding whether a name and a time fit in a block.
const NAME_PX: f32 = 6.3;
const MONO_PX: f32 = 6.7;
const PAD_PX: f32 = 16.;

/// What a block of `width` pixels can show: the name when it fits whole,
/// and the duration too when both fit.
pub fn block_fits(width: f32, name: &str, duration: &str, failed: bool) -> (bool, bool) {
    let name_width = PAD_PX + if failed { 8. } else { 0. } + name.chars().count() as f32 * NAME_PX;
    let name = width >= name_width;
    let both = width >= name_width + 4. + duration.chars().count() as f32 * MONO_PX;
    (name, both)
}

fn zoom_curve() -> Easing {
    Easing::cubic_bezier(0.77, 0., 0.175, 1.).expect("static curve is valid")
}

/// A span kind's fill, and the ink that reads on it.
pub(super) fn kind_colors(span: &TraceSpan, depth: usize, cx: &App) -> (Hsla, Hsla) {
    let theme = cx.theme();
    let fill = if span.failed {
        theme.danger
    } else {
        match span.kind {
            SpanKind::Model => theme.chart_1,
            SpanKind::Tool => look::mix(theme.chart_1, white(), 0.35),
            SpanKind::Agent => theme.chart_5,
            SpanKind::Retrieval => theme.chart_3,
            SpanKind::Other => depth_color(depth, cx),
        }
    };
    let ink = if fill.l > 0.62 {
        hsla(0., 0., 0., 0.8)
    } else {
        white()
    };
    (fill, ink)
}

fn duration(span: &TraceSpan, now: u32) -> String {
    match span.end {
        Some(end) => span_time(end - span.start),
        None => span_time(now.saturating_sub(span.start)),
    }
}

impl TraceTimeline {
    pub(super) fn part(&self, name: String) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), name.into())
    }

    /// The trail of pills back out of a zoom, always starting at the whole
    /// run.
    pub(super) fn render_crumbs(&self, trail: &[&TraceSpan], cx: &App) -> Stateful<Div> {
        let quiet = cx.theme().muted_foreground;
        let ink = cx.theme().foreground;
        let mono = cx.theme().mono_font_family.clone();
        let mut items: Vec<(String, SharedString, Option<SharedString>)> =
            vec![("whole".into(), "Whole run".into(), None)];
        items.extend(
            trail
                .iter()
                .map(|s| (format!("to-{}", s.id), s.label.clone(), Some(s.id.clone()))),
        );
        let last = items.len() - 1;
        h_flex()
            .id(self.part("crumbs".into()))
            .flex_wrap()
            .gap(px(2.))
            .text_caption()
            .role(Role::Navigation)
            .aria_label("Zoom path")
            .children(
                items
                    .into_iter()
                    .enumerate()
                    .map(|(ix, (key, label, target))| {
                        let here = ix == last;
                        let zoom_to = self.on_zoom.clone();
                        h_flex()
                            .gap(px(2.))
                            .when(ix > 0, |this| {
                                this.child(
                                    Icon::new(IconName::ChevronRight)
                                        .size(px(12.))
                                        .text_color(quiet),
                                )
                            })
                            .child(
                                div()
                                    .id(self.part(format!("crumb-{key}")))
                                    .px_2()
                                    .py(px(2.))
                                    .rounded_full()
                                    .font_family(mono.clone())
                                    .when(here, |this| this.bg(ink.opacity(0.06)))
                                    .text_color(if here { ink } else { quiet })
                                    .role(Role::Link)
                                    .aria_label(if here {
                                        format!("{label}, current")
                                    } else {
                                        format!("Zoom out to {label}")
                                    })
                                    .pressable(!here && zoom_to.is_some())
                                    .when(!here, |this| {
                                        this.on_click(move |_, window, cx| {
                                            if let Some(zoom_to) = &zoom_to {
                                                zoom_to(target.as_ref(), window, cx);
                                            }
                                        })
                                    })
                                    .child(label),
                            )
                    }),
            )
    }

    pub(super) fn render_flame(
        &self,
        roots: &[TraceSpan],
        zoomed: Option<&TraceSpan>,
        trail: &[&TraceSpan],
        (w0, w1): (u32, u32),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let now = self.now;
        let blocks = flame_blocks(roots, (w0, w1), now);
        let lanes = blocks.iter().map(|b| b.depth + 1).max().unwrap_or(1);
        let at = self.selected.as_ref().and_then(|id| find(roots, id));
        let spoken = flame_words(zoomed, at, now);
        let width_cell = window
            .use_keyed_state(self.part("flame-width".into()), cx, |_, _| {
                Rc::new(Cell::new(600.0_f32))
            })
            .read(cx)
            .clone();
        let hovered = window.use_keyed_state(self.part("flame-hovered".into()), cx, |_, _| {
            None::<SharedString>
        });
        let hover_id = hovered.read(cx).clone();
        let box_width = width_cell.get();
        let parent = trail.len().checked_sub(2).map(|ix| trail[ix].id.clone());

        let mut tiles = Vec::new();
        for block in &blocks {
            let Some(span) = find(roots, &block.id) else {
                continue;
            };
            let move_to = over(350, zoom_curve());
            let left = transition(
                self.part(format!("flame-left-{}", span.id)),
                block.from,
                move_to.clone(),
                window,
                cx,
            );
            let wide = transition(
                self.part(format!("flame-wide-{}", span.id)),
                (block.to - block.from).max(0.),
                move_to.clone(),
                window,
                cx,
            );
            let top = transition(
                self.part(format!("flame-top-{}", span.id)),
                block.depth as f32 * LANE,
                move_to,
                window,
                cx,
            );
            let dim = transition(
                self.part(format!("flame-dim-{}", span.id)),
                if hover_id.as_ref().is_some_and(|h| h != &span.id) {
                    0.7_f32
                } else {
                    1.
                },
                over(150, crate::common::ease()),
                window,
                cx,
            );
            let (fill, ink) = kind_colors(span, block.depth, cx);
            let ring = cx.theme().ring;
            let time = if span.end.is_none() {
                "\u{2026}".to_string()
            } else {
                duration(span, now)
            };
            let px_wide = wide * box_width;
            let (show_name, show_time) = block_fits(px_wide, &span.label, &time, span.failed);
            let is_selected = self.selected.as_ref() == Some(&span.id);
            let select = self.on_select.clone();
            let zoom_to = self.on_zoom.clone();
            let is_zoomed = zoomed.is_some_and(|z| z.id == span.id);
            let out = parent.clone();
            let id = span.id.clone();
            let hover_state = hovered.clone();
            let hover_id_for = span.id.clone();
            let (tokens, _) = span.totals();
            let tile = h_flex()
                .id(self.part(format!("flame-{}", span.id)))
                .absolute()
                .top(px(top))
                .left(relative(left))
                .w(relative(wide))
                .min_w(px(4.))
                .h(px(28.))
                .px_2()
                .gap_1()
                .rounded(px(12.))
                .overflow_hidden()
                .bg(fill)
                .opacity(dim)
                .text_color(ink)
                .text_size(px(11.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .when(is_selected, |this| this.border_2().border_color(ring))
                .pressable(zoom_to.is_some() || select.is_some())
                .role(Role::Button)
                .aria_label(format!(
                    "{}, {}, {}{}",
                    span.label,
                    span.kind.words(),
                    if span.end.is_none() {
                        "running".to_string()
                    } else {
                        time.clone()
                    },
                    if span.failed { ", failed" } else { "" }
                ))
                .tooltip({
                    let words = format!(
                        "{} \u{b7} {}{}",
                        span.label,
                        duration(span, now),
                        if tokens > 0 {
                            format!(" \u{b7} {} tok", token_words(tokens))
                        } else {
                            String::new()
                        }
                    );
                    move |window, cx| Tooltip::new(words.clone()).build(window, cx)
                })
                .on_hover(move |over, window, cx| {
                    hover_state.update(cx, |state, cx| {
                        let next = over.then(|| hover_id_for.clone());
                        if *state != next && (*over || state.as_ref() == Some(&hover_id_for)) {
                            *state = next;
                            cx.notify();
                        }
                    });
                    window.refresh();
                })
                .on_click(move |_, window, cx| {
                    if let Some(select) = &select {
                        select(&id, window, cx);
                    }
                    if let Some(zoom_to) = &zoom_to {
                        if is_zoomed {
                            zoom_to(out.as_ref(), window, cx);
                        } else {
                            zoom_to(Some(&id), window, cx);
                        }
                    }
                })
                .when(span.failed && px_wide >= PAD_PX + 6., |this| {
                    this.child("!")
                })
                .when(show_name, |this| {
                    this.child(div().min_w_0().truncate().child(span.label.clone()))
                })
                .when(show_time, |this| {
                    this.child(
                        div()
                            .flex_none()
                            .font_family(cx.theme().mono_font_family.clone())
                            .opacity(0.75)
                            .child(time.clone()),
                    )
                });
            tiles.push(if span.end.is_none() {
                tile.with_animation(
                    self.part(format!("flame-pulse-{}", span.id)),
                    Animation::new(Duration::from_millis(2000))
                        .repeat()
                        .with_easing(ease_in_out),
                    |this, t| this.opacity(1. - 0.5 * (1. - (t * 2. - 1.).abs())),
                )
                .into_any_element()
            } else {
                tile.into_any_element()
            });
        }

        // What the line under the graph says: the block under the pointer,
        // or the zoomed span, or how to use it.
        let focus = hover_id.as_ref().and_then(|id| find(roots, id)).or(zoomed);
        let quiet = cx.theme().muted_foreground;
        let ink = cx.theme().foreground;
        let danger = cx.theme().danger;
        let focus_line = match focus {
            Some(span) => {
                let (tokens, cost) = span.totals();
                let mut rest = format!(" \u{b7} {}", span.kind.words());
                if let Some(model) = &span.model {
                    rest.push_str(&format!(" \u{b7} {model}"));
                }
                rest.push_str(&format!(" \u{b7} {}", duration(span, now)));
                if tokens > 0 {
                    rest.push_str(&format!(" \u{b7} {} tokens", token_words(tokens)));
                }
                if cost > 0 {
                    rest.push_str(&format!(" \u{b7} {}", cost_words(cost)));
                }
                h_flex()
                    .min_w_0()
                    .child(div().flex_none().text_color(ink).child(span.label.clone()))
                    .child(div().min_w_0().truncate().child(rest))
                    .when(span.failed, |this| {
                        this.child(div().flex_none().text_color(danger).child(" \u{b7} failed"))
                    })
            }
            None => h_flex().child("Click a block to zoom in, Escape to zoom out"),
        };

        let key_roots = roots.to_vec();
        let key_trail: Vec<SharedString> = trail.iter().map(|s| s.id.clone()).collect();
        let key_at = self.selected.clone();
        let key_select = self.on_select.clone();
        let key_zoom = self.on_zoom.clone();
        let ring = cx.theme().ring;
        let mono = cx.theme().mono_font_family.clone();
        v_flex()
            .child(self.render_crumbs(trail, cx).mb_2())
            .child(
                h_flex()
                    .mb_1()
                    .justify_between()
                    .font_family(mono)
                    .text_size(px(10.))
                    .line_height(px(14.))
                    .text_color(quiet)
                    .child(span_time(w0))
                    .child(span_time(w0 + (w1 - w0) / 2))
                    .child(span_time(w1)),
            )
            .child(
                div()
                    .id(self.part("flame".into()))
                    .test_support()
                    .relative()
                    .w_full()
                    .h(px(lanes as f32 * LANE))
                    .rounded(px(16.))
                    .overflow_hidden()
                    .role(Role::Group)
                    .aria_label(spoken)
                    .tab_index(0)
                    .focus_visible(move |s| s.border_2().border_color(ring))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        match key {
                            "enter" => {
                                if let (Some(zoom), Some(at)) = (&key_zoom, &key_at) {
                                    zoom(Some(at), window, cx);
                                }
                            }
                            "escape" => {
                                let Some(zoom) = &key_zoom else { return };
                                if key_trail.is_empty() {
                                    return;
                                }
                                let out = key_trail.len().checked_sub(2).map(|ix| &key_trail[ix]);
                                zoom(out, window, cx);
                            }
                            _ => {
                                let Some(next) = flame_step(&key_roots, key_at.as_deref(), key)
                                else {
                                    return;
                                };
                                if let Some(select) = &key_select {
                                    select(&next, window, cx);
                                }
                            }
                        }
                        cx.stop_propagation();
                    })
                    .child(
                        canvas(
                            move |bounds, window, _| {
                                let w = f32::from(bounds.size.width);
                                if (width_cell.get() - w).abs() > 0.5 {
                                    width_cell.set(w);
                                    window.refresh();
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .children(tiles),
            )
            .child(
                div()
                    .mt_3()
                    .text_caption()
                    .text_color(quiet)
                    .child(focus_line),
            )
            .into_any_element()
    }

    /// The breakdown: where the zoomed span's time, tokens or cost went, one
    /// row per step with a striped share bar, largest first.
    pub(super) fn render_breakdown(
        &self,
        zoomed: Option<&TraceSpan>,
        metric: TraceMetric,
        cx: &mut App,
    ) -> Stateful<Div> {
        let mut parts = breakdown_parts(&self.spans, zoomed, metric, self.now);
        parts.sort_by_key(|p| std::cmp::Reverse(p.value));
        let shares = breakdown_shares(&parts);
        let total: u64 = parts.iter().map(|p| p.value).sum();
        let quiet = cx.theme().muted_foreground;
        let ink = cx.theme().foreground;
        let mono = cx.theme().mono_font_family.clone();
        let danger = cx.theme().danger;
        let rows = parts
            .iter()
            .zip(&shares)
            .enumerate()
            .map(|(ix, (p, share))| {
                let span = p.id.as_ref().and_then(|id| find(&self.spans, id));
                let color = span.map_or(quiet, |span| kind_colors(span, ix, cx).0);
                let kind = span.map_or("Own work", |s| s.kind.words());
                let failed = span.is_some_and(|s| s.failed);
                let fraction = p.value as f32 / total.max(1) as f32;
                h_flex()
                    .id(self.part(format!("share-{ix}")))
                    .gap_3()
                    .px_2()
                    .py_2()
                    .rounded(px(16.))
                    .role(Role::ListItem)
                    .aria_label(format!(
                        "{}, {}, {share} percent of the {}",
                        p.label,
                        metric.amount(p.value),
                        metric.words().to_lowercase()
                    ))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .truncate()
                                            .font_family(mono.clone())
                                            .text_caption()
                                            .child(p.label.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_none()
                                            .text_size(px(11.))
                                            .line_height(px(16.))
                                            .text_color(quiet)
                                            .child(kind),
                                    )
                                    .when(failed, |this| {
                                        this.child(
                                            div()
                                                .flex_none()
                                                .h(px(16.))
                                                .px(px(6.))
                                                .rounded_full()
                                                .bg(danger.opacity(0.12))
                                                .text_color(danger)
                                                .text_size(px(10.))
                                                .line_height(px(16.))
                                                .child("failed"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .mt(px(6.))
                                    .h(px(6.))
                                    .w_full()
                                    .rounded_full()
                                    .bg(ink.opacity(0.06))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(relative(fraction))
                                            .rounded_full()
                                            .bg(color)
                                            .child(
                                                canvas(
                                                    |_, _, _| {},
                                                    move |bounds, _, window, _| {
                                                        paint_stripes(bounds, window)
                                                    },
                                                )
                                                .size_full(),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .w(px(72.))
                            .flex_none()
                            .items_end()
                            .font_family(mono.clone())
                            .child(div().text_caption().child(metric.amount(p.value)))
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .line_height(px(14.))
                                    .text_color(quiet)
                                    .child(format!("{share}%")),
                            ),
                    )
            });
        let on_metric = self.on_breakdown.clone();
        v_flex()
            .id(self.part("breakdown".into()))
            .role(Role::List)
            .aria_label(format!(
                "{} breakdown of {}",
                metric.words(),
                zoomed.map_or("the whole run".into(), |z| z.label.clone())
            ))
            .child(
                h_flex()
                    .mb_3()
                    .gap_3()
                    .justify_between()
                    .child(div().text_caption().text_color(quiet).child(format!(
                        "{} by step \u{b7} {}",
                        metric.words(),
                        metric.amount(total)
                    )))
                    .when_some(on_metric, |this, on_metric| {
                        this.child(
                            TabBar::new(self.part("metric".into()))
                                .segmented()
                                .small()
                                .selected_index(
                                    TraceMetric::EVERY
                                        .iter()
                                        .position(|m| *m == metric)
                                        .unwrap_or(0),
                                )
                                .on_click(move |ix: &usize, window, cx| {
                                    on_metric(TraceMetric::EVERY[(*ix).min(2)], window, cx)
                                })
                                .children(
                                    TraceMetric::EVERY
                                        .iter()
                                        .map(|m| Tab::new().label(m.words())),
                                ),
                        )
                    }),
            )
            .child(v_flex().gap_1().children(rows))
    }
}

/// Faint diagonal stripes over a meter's fill.
fn paint_stripes(bounds: isonomic_ui::Bounds<isonomic_ui::Pixels>, window: &mut Window) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let color = hsla(0., 0., 1., 0.22);
    let mut x = -h;
    while x < w {
        let mut line = isonomic_ui::PathBuilder::stroke(px(2.));
        line.move_to(isonomic_ui::point(
            bounds.origin.x + px(x.max(0.)),
            bounds.origin.y + px(h - (x.max(0.) - x)),
        ));
        let end = (x + h).min(w);
        line.line_to(isonomic_ui::point(
            bounds.origin.x + px(end),
            bounds.origin.y + px(h - (end - x)),
        ));
        if let Ok(path) = line.build() {
            window.paint_path(path, color);
        }
        x += 6.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_siblings_take_their_own_rows() {
        let spans = vec![
            TraceSpan::new("a", "A", 0, 100)
                .child(TraceSpan::new("b", "B", 10, 80))
                .child(TraceSpan::new("c", "C", 20, 60)),
            TraceSpan::new("d", "D", 50, 150),
        ];
        let rows: Vec<(String, usize)> = flame_blocks(&spans, (0, 150), 150)
            .into_iter()
            .map(|b| (b.id.to_string(), b.depth))
            .collect();
        assert_eq!(
            rows,
            [
                ("a".into(), 0),
                ("b".into(), 1),
                ("c".into(), 2),
                ("d".into(), 3),
            ],
            "D overlaps A, B and C, so it drops below them"
        );
    }

    #[test]
    fn a_block_shows_what_fits() {
        assert_eq!(block_fits(20., "plan", "1.2 s", false), (false, false));
        assert_eq!(block_fits(50., "plan", "1.2 s", false), (true, false));
        assert_eq!(block_fits(90., "plan", "1.2 s", false), (true, true));
        assert_eq!(
            block_fits(41., "plan", "1.2 s", true),
            (false, false),
            "a failed block keeps room for its mark"
        );
    }
}
