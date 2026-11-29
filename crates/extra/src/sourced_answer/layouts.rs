// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The two other ways to lay a sourced answer out: footnotes, where each
//! numbered marker jumps to its row in a list under the answer and flashes
//! it, and a panel that groups the sources by site with the claims each one
//! backs.

use std::{ops::Range, rc::Rc, time::Duration};

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::{Button as Pressable, transition};
use isonomic_ui::component::{
    ActiveTheme as _, Icon, StyledExt as _, ThemeStyled as _, h_flex, look, v_flex,
};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, FocusHandle, HighlightStyle, Hsla,
    InteractiveElement as _, InteractiveText, IntoElement, ParentElement as _, Pixels, Point, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, StyledText, Task, Window, anchored,
    deferred, div, point, prelude::FluentBuilder as _, px, relative,
};

use super::text::{initial, paragraphs, snippet};
use super::{AnswerSource, SourceHandler, SourcedAnswer};
use crate::common::{ease, faded, hover_wash, over, panel, shell, shell_header};

/// How long a row stays lit after its marker is pressed.
const FLASH_FOR: Duration = Duration::from_millis(1200);
/// How long a group takes to settle in, and how far each later one waits.
const ENTER_MS: u64 = 200;
const STAGGER_MS: u64 = 40;

/// How the answer and its sources are laid out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SourceLayout {
    /// Markers in the text, a chip per source and the passage unfolded below.
    #[default]
    Inline,
    /// Markers that jump to a numbered list of sources under the answer.
    Footnotes,
    /// The sources alone, grouped by site, each with the claims it backs.
    BySite,
}

/// Where a source is from: its site, else the host of its address, else
/// its name.
pub(super) fn site_of(source: &AnswerSource) -> SharedString {
    if let Some(site) = &source.site {
        return site.clone();
    }
    if let Some(url) = &source.url {
        let rest = url.split_once("://").map_or(url.as_ref(), |(_, rest)| rest);
        let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
        let host = host.strip_prefix("www.").unwrap_or(host);
        if !host.is_empty() {
            return host.to_string().into();
        }
    }
    source.name.clone()
}

/// The sources grouped by site, largest group first, each source by its
/// place in the list. Ties keep the order the sites first appear in.
pub(super) fn by_site(sources: &[AnswerSource]) -> Vec<(SharedString, Vec<usize>)> {
    let mut groups: Vec<(SharedString, Vec<usize>)> = Vec::new();
    for (ix, source) in sources.iter().enumerate() {
        let site = site_of(source);
        match groups.iter_mut().find(|(name, _)| *name == site) {
            Some((_, members)) => members.push(ix),
            None => groups.push((site, vec![ix])),
        }
    }
    groups.sort_by_key(|(_, members)| std::cmp::Reverse(members.len()));
    groups
}

/// The panel's line under its title: "2 sites · 3 claims cited".
pub(super) fn summary(sites: usize, claims: usize) -> String {
    let plural = |n: usize, one: &str| {
        if n == 1 {
            format!("1 {one}")
        } else {
            format!("{n} {one}s")
        }
    };
    format!(
        "{} · {} cited",
        plural(sites, "site"),
        plural(claims, "claim")
    )
}

/// The colour slot of `site`: the order sites first appear in, so the
/// first five sites never share a colour.
fn tint_slot(sources: &[AnswerSource], site: &str) -> usize {
    let mut seen: Vec<SharedString> = Vec::new();
    for source in sources {
        let name = site_of(source);
        if name.as_ref() == site {
            return seen.len() % 5;
        }
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    seen.len() % 5
}

/// A letter tile for a site: its first letter on its own tint.
fn site_tile(site: &str, slot: usize, size: f32, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    // The theme's hue colours, so sites stay apart at a glance.
    let color = [
        theme.blue,
        theme.green,
        theme.magenta,
        theme.yellow,
        theme.cyan,
    ][slot % 5];
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(size * 0.3))
        .bg(color.opacity(0.18))
        .text_color(color)
        .text_size(px(if size > 18. { 10. } else { 9. }))
        .font_semibold()
        .child(initial(site))
}

/// Open a source: the owner's handler, else its address.
fn open_source(
    source: &AnswerSource,
    handler: &Option<SourceHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    match (handler, &source.url) {
        (Some(handler), _) => handler(&source.id, window, cx),
        (None, Some(url)) => cx.open_url(url),
        (None, None) => {}
    }
}

#[derive(Default)]
struct LayoutState {
    /// The marker under the pointer, as its source, and where the pointer
    /// came onto it.
    pointed: Option<usize>,
    peek_at: Option<Point<Pixels>>,
    /// The row lit after a jump.
    flash: Option<usize>,
    _flash_reset: Option<Task<()>>,
}

impl SourcedAnswer {
    /// The answer with markers that jump to a numbered list under it.
    pub(super) fn footnotes(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let child_id = |name: String| ElementId::NamedChild(self.id.clone().into(), name.into());
        let state = window.use_keyed_state(child_id("footnotes".into()), cx, |_, _| {
            LayoutState::default()
        });
        let (pointed, peek_at, flash) = {
            let state = state.read(cx);
            (state.pointed, state.peek_at, state.flash)
        };
        let count = self.sources.len();
        let handles: Rc<Vec<FocusHandle>> = Rc::new(
            (0..count)
                .map(|n| {
                    window
                        .use_keyed_state(child_id(format!("row-focus-{n}")), cx, |_, cx| {
                            cx.focus_handle()
                        })
                        .read(cx)
                        .clone()
                })
                .collect(),
        );
        let hovers: Vec<_> = (0..count)
            .map(|n| look::tracked_hover(child_id(format!("row-hover-{n}")), true, window, cx))
            .collect();
        let flashes: Vec<f32> = (0..count)
            .map(|n| {
                let on = if flash == Some(n) { 1_f32 } else { 0. };
                if cx.reduce_motion() {
                    on
                } else {
                    transition(
                        child_id(format!("row-flash-{n}")),
                        on,
                        over(200, ease()),
                        window,
                        cx,
                    )
                }
            })
            .collect();

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let accent = theme.info;
        let popover = theme.popover;

        // Pressing a marker moves focus to its row and lights the row.
        let jump: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let state = state.clone();
            let handles = handles.clone();
            Rc::new(move |n, window, cx| {
                if let Some(handle) = handles.get(n) {
                    handle.focus(window, cx);
                }
                state.update(cx, |state, cx| {
                    state.flash = Some(n);
                    state._flash_reset = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(FLASH_FOR).await;
                        this.update(cx, |state, cx| {
                            if state.flash == Some(n) {
                                state.flash = None;
                                cx.notify();
                            }
                        })
                        .ok();
                    }));
                    cx.notify();
                })
            })
        };

        let body: Vec<_> = paragraphs(&self.segments, &self.sources)
            .into_iter()
            .enumerate()
            .map(|(n, paragraph)| {
                let mut highlights: Vec<(Range<usize>, HighlightStyle)> = paragraph
                    .markers
                    .iter()
                    .map(|marker| {
                        let lit = pointed == Some(marker.source);
                        (
                            marker.range.clone(),
                            HighlightStyle {
                                color: Some(accent),
                                background_color: Some(accent.opacity(if lit {
                                    0.25
                                } else {
                                    0.15
                                })),
                                font_weight: Some(isonomic_ui::FontWeight::MEDIUM),
                                ..Default::default()
                            },
                        )
                    })
                    .collect();
                highlights.sort_by_key(|(range, _)| range.start);
                let ranges: Vec<Range<usize>> =
                    paragraph.markers.iter().map(|m| m.range.clone()).collect();
                let markers = Rc::new(paragraph.markers);
                div().text_size(px(15.)).line_height(px(28.)).child(
                    InteractiveText::new(
                        child_id(format!("note-paragraph-{n}")),
                        StyledText::new(paragraph.text).with_highlights(highlights),
                    )
                    .on_click(ranges, {
                        let jump = jump.clone();
                        let markers = markers.clone();
                        move |ix, window, cx| {
                            if let Some(marker) = markers.get(ix) {
                                jump(marker.source, window, cx);
                            }
                        }
                    })
                    .on_hover({
                        let state = state.clone();
                        move |ix, event, _, cx| {
                            let source = ix
                                .and_then(|ix| markers.iter().find(|m| m.range.contains(&ix)))
                                .map(|m| m.source);
                            state.update(cx, |state, cx| {
                                if state.pointed != source {
                                    state.pointed = source;
                                    state.peek_at = source.map(|_| event.position);
                                    cx.notify();
                                }
                            })
                        }
                    }),
                )
            })
            .collect();

        let rows: Vec<_> = self
            .sources
            .iter()
            .enumerate()
            .zip(hovers)
            .zip(flashes)
            .map(|(((n, source), (fade, listener)), lit)| {
                let site = site_of(source);
                let handler = self.on_open_source.clone();
                let opened = source.clone();
                let focused = handles[n].is_focused(window);
                Pressable::new(child_id(format!("note-{n}")))
                    .track_focus(&handles[n])
                    .accessibility_label(format!(
                        "Source {}: {}, {}",
                        n + 1,
                        source.page_title.as_ref().unwrap_or(&source.name),
                        site
                    ))
                    .on_hover(listener)
                    .on_click(move |_, window, cx| open_source(&opened, &handler, window, cx))
                    .cursor_pointer()
                    .gap(px(10.))
                    .px_2()
                    .py(px(6.))
                    .rounded(px(12.))
                    .text_size(px(13.))
                    .bg(hover_wash(fade * (1. - lit), cx))
                    .when(lit > 0.01, |this| this.bg(faded(accent.opacity(0.1), lit)))
                    .when(focused && lit < 0.01, |this| {
                        this.focus_ring_style(window, cx)
                    })
                    .child(
                        div()
                            .w(px(16.))
                            .flex_none()
                            .text_right()
                            .font_family(theme.mono_font_family.clone())
                            .text_xs()
                            .text_color(quiet)
                            .child((n + 1).to_string()),
                    )
                    .child(site_tile(&site, tint_slot(&self.sources, &site), 20., cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(source.page_title.clone().unwrap_or(source.name.clone())),
                    )
                    .child(div().flex_none().text_xs().text_color(quiet).child(site))
            })
            .collect();

        // A preview floats under the marker the pointer rests on.
        let peek = pointed
            .zip(peek_at)
            .and_then(|(n, at)| self.sources.get(n).map(|source| (n, source, at)))
            .map(|(n, source, at)| {
                let site = site_of(source);
                let card = v_flex()
                    .id(child_id(format!("note-peek-{n}")))
                    .role(Role::Tooltip)
                    .w(px(240.))
                    .gap_1()
                    .px_3()
                    .py_2()
                    .rounded(px(12.))
                    .bg(popover)
                    .shadow(look::surface::floating(cx))
                    .text_xs()
                    .line_height(px(16.))
                    .child(
                        h_flex()
                            .gap_2()
                            .text_color(quiet)
                            .child(site_tile(&site, tint_slot(&self.sources, &site), 16., cx))
                            .child(div().flex_1().min_w_0().truncate().child(site.clone()))
                            .children(source.date.clone()),
                    )
                    .child(div().font_medium().text_color(ink).child(format!(
                        "{}. {}",
                        n + 1,
                        source.page_title.as_ref().unwrap_or(&source.name)
                    )))
                    .when_some(source.quote.clone(), |this, quote| {
                        this.child(div().text_color(quiet).child(snippet(&quote, 140)))
                    });
                deferred(
                    anchored()
                        .position(at)
                        .offset(point(px(-12.), px(18.)))
                        .snap_to_window_with_margin(px(8.))
                        .child(card),
                )
                .with_priority(1)
            });

        v_flex()
            .id(self.id.clone())
            .w_full()
            .max_w(px(576.))
            .gap_4()
            .text_color(ink)
            .on_hover({
                move |hovered, _, cx| {
                    if !hovered {
                        state.update(cx, |state, cx| {
                            if state.pointed.take().is_some() {
                                cx.notify();
                            }
                        })
                    }
                }
            })
            .child(v_flex().gap_3().children(body))
            .child(
                v_flex()
                    .id(child_id("notes".into()))
                    .role(Role::List)
                    .aria_label("Sources")
                    .gap_0p5()
                    .children(rows),
            )
            .children(peek)
            .refine_style(&self.style)
            .into_any_element()
    }

    /// The sources alone, grouped by site, with the claims each one backs.
    pub(super) fn by_site_panel(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let child_id = |name: String| ElementId::NamedChild(self.id.clone().into(), name.into());
        let still = cx.reduce_motion();
        let groups = by_site(&self.sources);
        let hovers: Vec<_> = (0..self.sources.len())
            .map(|n| look::tracked_hover(child_id(format!("site-row-{n}")), true, window, cx))
            .collect();
        let mut hovers: Vec<Option<_>> = hovers.into_iter().map(Some).collect();
        let claims = self
            .segments
            .iter()
            .filter(|segment| !segment.cites.is_empty())
            .count();

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let mono = theme.mono_font_family.clone();
        let tag_fill = look::ink::wash(cx);

        let sections: Vec<AnyElement> = groups
            .iter()
            .enumerate()
            .map(|(g, (site, members))| {
                let rows: Vec<_> = members
                    .iter()
                    .map(|&n| {
                        let source = &self.sources[n];
                        let (fade, listener) =
                            hovers[n].take().unwrap_or((0., Box::new(|_, _, _| {})));
                        let cited: Vec<SharedString> = self
                            .segments
                            .iter()
                            .filter(|segment| segment.cites.contains(&source.id))
                            .map(|segment| segment.text.trim().to_string().into())
                            .collect();
                        let handler = self.on_open_source.clone();
                        let opened = source.clone();
                        let arrow: Hsla = look::mix(quiet, ink, fade);
                        Pressable::new(child_id(format!("site-source-{n}")))
                            .accessibility_label(format!(
                                "Source {}: {}, opens the source",
                                n + 1,
                                source.page_title.as_ref().unwrap_or(&source.name)
                            ))
                            .on_hover(listener)
                            .on_click(move |_, window, cx| {
                                open_source(&opened, &handler, window, cx)
                            })
                            .cursor_pointer()
                            .items_start()
                            .gap_3()
                            .px(px(10.))
                            .py(px(10.))
                            .rounded(px(12.))
                            .bg(faded(ink.opacity(0.03), fade))
                            .child(
                                div()
                                    .w(px(16.))
                                    .flex_none()
                                    .pt(px(2.))
                                    .text_right()
                                    .font_family(mono.clone())
                                    .text_xs()
                                    .text_color(quiet)
                                    .child((n + 1).to_string()),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        h_flex()
                                            .items_baseline()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .truncate()
                                                    .text_sm()
                                                    .font_medium()
                                                    .child(
                                                        source
                                                            .page_title
                                                            .clone()
                                                            .unwrap_or(source.name.clone()),
                                                    ),
                                            )
                                            .children(source.date.clone().map(|date| {
                                                div()
                                                    .flex_none()
                                                    .text_xs()
                                                    .text_color(quiet)
                                                    .child(date)
                                            })),
                                    )
                                    .when_some(source.quote.clone(), |this, quote| {
                                        this.child(
                                            div()
                                                .mt(px(2.))
                                                .line_clamp(2)
                                                .text_size(px(13.))
                                                .line_height(relative(1.45))
                                                .text_color(quiet)
                                                .child(quote),
                                        )
                                    })
                                    .when(!cited.is_empty(), |this| {
                                        this.child(h_flex().mt_2().flex_wrap().gap_1().children(
                                            cited.into_iter().map(|claim| {
                                                div()
                                                    .max_w_full()
                                                    .truncate()
                                                    .h(px(20.))
                                                    .px(px(6.))
                                                    .rounded(px(6.))
                                                    .bg(tag_fill)
                                                    .text_xs()
                                                    .line_height(px(20.))
                                                    .text_color(quiet)
                                                    .child(claim)
                                            }),
                                        ))
                                    }),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .mt(px(2.))
                                    .relative()
                                    .left(px(2. * fade))
                                    .top(px(-2. * fade))
                                    .child(
                                        Icon::new(CatalogIcon::ArrowUpRight)
                                            .size(px(16.))
                                            .text_color(arrow),
                                    ),
                            )
                    })
                    .collect();
                let section = v_flex()
                    .id(child_id(format!("site-{g}")))
                    .role(Role::Group)
                    .aria_label(site.clone())
                    .child(
                        h_flex()
                            .gap_2()
                            .px(px(10.))
                            .pt(px(6.))
                            .pb_1()
                            .text_xs()
                            .text_color(quiet)
                            .child(site_tile(site, g, 16., cx))
                            .child(site.clone())
                            .child(
                                div()
                                    .font_family(mono.clone())
                                    .child(format!("· {}", members.len())),
                            ),
                    )
                    .child(v_flex().children(rows));
                if still {
                    section.into_any_element()
                } else {
                    let delay = STAGGER_MS * g as u64;
                    section
                        .with_animation(
                            child_id(format!("site-in-{g}")),
                            Animation::new(Duration::from_millis(ENTER_MS + delay)),
                            move |this, t| {
                                let total = (ENTER_MS + delay) as f32;
                                let local =
                                    ((t * total - delay as f32) / ENTER_MS as f32).clamp(0., 1.);
                                let e = 1. - (1. - local).powi(3);
                                this.relative().top(px(6. * (1. - e))).opacity(e)
                            },
                        )
                        .into_any_element()
                }
            })
            .collect();

        shell(cx)
            .id(self.id.clone())
            .role(Role::Region)
            .aria_label("Sources")
            .max_w(px(576.))
            .text_color(ink)
            .child(shell_header(
                Some(Icon::new(CatalogIcon::BookOpen)),
                format!("{} sources", self.sources.len()),
                Some(summary(groups.len(), claims).into_any_element()),
                None,
                cx,
            ))
            .child(
                panel(cx)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p(px(6.))
                    .children(sections),
            )
            .refine_style(&self.style)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_is_from_its_site_or_its_host() {
        let named = AnswerSource::new("a", "Ledger").site("books.example");
        assert_eq!(site_of(&named), "books.example");
        let linked = AnswerSource::new("b", "Rates").url("https://www.rates.example/a/b?c");
        assert_eq!(site_of(&linked), "rates.example");
        let bare = AnswerSource::new("c", "Notes");
        assert_eq!(site_of(&bare), "Notes");
    }

    #[test]
    fn sites_group_their_sources_largest_first() {
        let sources = vec![
            AnswerSource::new("a", "A").site("one.example"),
            AnswerSource::new("b", "B").site("two.example"),
            AnswerSource::new("c", "C").site("two.example"),
        ];
        let groups = by_site(&sources);
        assert_eq!(groups[0].0, "two.example");
        assert_eq!(groups[0].1, vec![1, 2]);
        assert_eq!(groups[1].1, vec![0]);
    }

    #[test]
    fn the_summary_counts_sites_and_claims() {
        assert_eq!(summary(1, 1), "1 site · 1 claim cited");
        assert_eq!(summary(3, 4), "3 sites · 4 claims cited");
    }

    #[test]
    fn a_site_keeps_its_tile_colour() {
        let sources = vec![
            AnswerSource::new("a", "A").site("one.example"),
            AnswerSource::new("b", "B").site("two.example"),
            AnswerSource::new("c", "C").site("one.example"),
        ];
        assert_eq!(tint_slot(&sources, "one.example"), 0);
        assert_eq!(tint_slot(&sources, "two.example"), 1);
    }
}
