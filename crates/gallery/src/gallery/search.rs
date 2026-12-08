// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sidebar's search: the field, the list of what it finds and the demo
//! of the highlighted result beside it.

use super::chrome::{Chrome, Glyph, text};
use super::doc_pages::search_shortcut;
use super::*;
use crate::categories::Category;
use isonomic_ui::component::input::Input;

/// The results list's tallest, a result's height and the room between
/// results.
const RESULTS_MAX_HEIGHT: f32 = 600.;
pub(super) const RESULT_HEIGHT: f32 = 49.;
pub(super) const RESULT_GAP: f32 = 12.;

/// Where the first result starts in the list: under the list's top room, the
/// scope row and the room under it.
pub(super) const FIRST_RESULT_TOP: f32 = 5. + 30. + 8.;

/// Scrolls the results list just far enough to show the result at `row`.
pub(super) fn scroll_to_result(scroll: &ScrollHandle, row: usize) {
    let view = f32::from(scroll.bounds().size.height);
    if view <= 0. {
        return;
    }
    let top = FIRST_RESULT_TOP + row as f32 * (RESULT_HEIGHT + RESULT_GAP);
    let bottom = top + RESULT_HEIGHT;
    let mut offset = scroll.offset();
    let at = -f32::from(offset.y);
    if top < at {
        offset.y = px(-(top - FIRST_RESULT_TOP).max(0.));
    } else if bottom > at + view {
        // The list's room under the last result shows with it.
        offset.y = px(-(bottom + 6. - view));
    } else {
        return;
    }
    scroll.set_offset(offset);
}

impl Gallery {
    /// The search across the sidebar: a white field with the search icon
    /// leading and the shortcut that reaches it at its end.
    pub(super) fn render_search(
        &self,
        chrome: &Chrome,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let results = self.search_results(cx);
        let searching = self.search_open(cx);
        let chrome = *chrome;
        h_flex()
            .id("sidebar-search")
            .relative()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                // Put-away results take no arrows.
                let open = this.search_open(cx);
                match event.keystroke.key.as_str() {
                    "up" | "down" if !open => return,
                    "up" => this.move_search_highlight(-1, cx),
                    "down" => this.move_search_highlight(1, cx),
                    // With nothing typed, Escape is left to the window.
                    "escape" if this.search_input.read(cx).value().is_empty() => return,
                    "escape" => this
                        .search_input
                        .update(cx, |input, cx| input.set_value("", window, cx)),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            // A press in the field brings put-away results back; one
            // anywhere but the field and the results puts them away.
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| {
                if this.search_dismissed {
                    this.search_dismissed = false;
                    cx.notify();
                }
            }))
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                let on_results = this
                    .search_overlay_bounds
                    .borrow()
                    .iter()
                    .any(|bounds| bounds.contains(&event.position));
                if !on_results && !this.search_dismissed {
                    this.search_dismissed = true;
                    cx.notify();
                }
            }))
            .when(searching, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(px(32.))
                        .left(px(-0.5))
                        .child(self.search_results_panel(results, &chrome, cx)),
                )
            })
            .when(cfg!(test), |this| {
                this.debug_selector(|| "sidebar-search".into())
            })
            .h(px(32.))
            .w_full()
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(6.))
            .rounded(px(7.))
            .bg(chrome.raised)
            .border(px(0.5))
            .border_color(chrome.raised_border)
            .shadow(chrome.raised_shadow())
            .cursor_text()
            .hover(move |this| this.border_color(chrome.raised_border_hover))
            .child(Glyph::Search.icon(16., chrome.icon_soft))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.search_input)
                        .appearance(false)
                        .cleanable(false)
                        .px_0()
                        .text_size(px(13.))
                        .text_color(chrome.ink),
                ),
            )
            .child(
                div()
                    .h(px(20.))
                    .px(px(5.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .rounded(px(5.))
                    .bg(hsla(0., 0., 0., if chrome.dark { 0.10 } else { 0.07 }))
                    .border(px(0.5))
                    .border_color(hsla(0., 0., 0., if chrome.dark { 0.08 } else { 0.06 }))
                    .child(text(12., 14., FontWeight::MEDIUM, chrome.ink).child(search_shortcut())),
            )
    }

    /// The list of what the search finds, under the search field: the scope
    /// it searches, then each story found with its category.
    fn search_results_panel(
        &self,
        results: Vec<usize>,
        chrome: &Chrome,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let chrome = *chrome;
        let highlight = self.search_highlight;
        let nothing = results.is_empty();
        let items = results.into_iter().enumerate().map(|(row, ix)| {
            let story = &self.stories[ix];
            let name = story.read(cx).name.clone();
            let place = match self.shelf(story) {
                Shelf::DesignSystem => "Design System",
                _ => self.category_of(story).map_or("Other", Category::label),
            };
            let on = row == highlight;
            div()
                .id(ElementId::NamedInteger("search-result".into(), ix as u64))
                .h(px(RESULT_HEIGHT))
                .flex_none()
                .px(px(10.))
                .pt(px(6.))
                .rounded(px(8.))
                .cursor_pointer()
                .when(on, |this| this.bg(chrome.tray))
                .hover(move |this| this.bg(chrome.tray))
                .active(move |this| this.bg(chrome.pressed))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered && this.search_highlight != row {
                        this.search_highlight = row;
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_search_result(Some(row), window, cx)
                }))
                .child(
                    text(
                        13.,
                        20.,
                        FontWeight::NORMAL,
                        if on { chrome.strong } else { chrome.soft },
                    )
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(name),
                )
                .child(
                    text(12., 16., FontWeight::NORMAL, chrome.dim)
                        .mt(px(1.))
                        .whitespace_nowrap()
                        .child(place),
                )
        });
        let preview = self
            .search_preview(cx)
            .and_then(|ix| self.stories[ix].read(cx).story.clone());
        deferred(
            anchored().snap_to_window().child(
                h_flex()
                    // Where the results and the demo are drawn, so that a
                    // press on them does not put them away.
                    .on_children_prepainted({
                        let overlay = self.search_overlay_bounds.clone();
                        move |bounds, _, _| *overlay.borrow_mut() = bounds
                    })
                    .items_start()
                    .gap(px(22.))
                    .child(
                        v_flex()
                            .id("search-results")
                            .when(cfg!(test), |this| {
                                this.debug_selector(|| "search-results".into())
                            })
                            .occlude()
                            .mt(px(6.))
                            .w(px(236.))
                            .max_h(px(RESULTS_MAX_HEIGHT))
                            .overflow_y_scroll()
                            .track_scroll(&self.search_scroll)
                            .pt(px(5.))
                            .pb(px(6.))
                            .pl(px(5.))
                            .pr(px(1.))
                            .bg(chrome.raised)
                            .border_1()
                            .border_color(chrome.raised_border)
                            .rounded(px(12.))
                            .shadow(vec![BoxShadow {
                                color: hsla(0., 0., 0., if chrome.dark { 0.4 } else { 0.10 }),
                                offset: point(px(0.), px(8.)),
                                blur_radius: px(24.),
                                spread_radius: px(0.),
                                inset: false,
                            }])
                            .child(
                                div()
                                    .h(px(30.))
                                    .flex_none()
                                    .flex()
                                    .pl(px(2.))
                                    .pt(px(2.))
                                    .child(
                                        div()
                                            .h(px(24.))
                                            .px(px(7.5))
                                            .flex()
                                            .items_center()
                                            .flex_none()
                                            .rounded(px(6.))
                                            .bg(chrome.selected)
                                            .border(px(0.5))
                                            .border_color(chrome.rule)
                                            .child(
                                                text(12., 16., FontWeight::MEDIUM, chrome.strong)
                                                    .child("All"),
                                            ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .pt(px(8.))
                                    .pl(px(6.))
                                    .gap(px(RESULT_GAP))
                                    .children(items)
                                    .when(nothing, |this| {
                                        this.child(
                                            text(13., 20., FontWeight::NORMAL, chrome.faint)
                                                .px(px(10.))
                                                .pb(px(6.))
                                                .child("Nothing found"),
                                        )
                                    }),
                            ),
                    )
                    .when_some(preview, |this, view| {
                        // The highlighted result's demo, live, beside the
                        // list.
                        this.child(
                            div()
                                .id("search-preview")
                                .occlude()
                                .mt(px(-4.))
                                .w(px(360.))
                                .h(px(224.))
                                .p(px(16.))
                                .overflow_hidden()
                                .bg(chrome.raised)
                                .border_1()
                                .border_color(chrome.raised_border)
                                .rounded(px(12.))
                                .shadow(chrome.menu_shadow())
                                .child(view),
                        )
                    }),
            ),
        )
        .with_priority(1)
    }
}
