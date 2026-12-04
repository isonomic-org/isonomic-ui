// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the back to top button.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window,
    div, px,
};
use isonomic_ui_extra::back_to_top::BackToTop;

/// A long ledger that scrolls, with the button in its corner.
pub struct BackToTopStory {
    scroll: ScrollHandle,
}

impl BackToTopStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            scroll: ScrollHandle::new(),
        })
    }
}

impl Story for BackToTopStory {
    fn title() -> &'static str {
        "Back to top"
    }

    fn description() -> &'static str {
        "A round button that appears once a long page has scrolled down, and takes it back to the top."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for BackToTopStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (quiet, border) = (theme.muted_foreground, theme.border);
        v_flex()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .text_color(quiet)
                    .child("Scroll the ledger past 200 px to show the button."),
            )
            .child(
                div()
                    .relative()
                    .w(px(420.))
                    .h(px(360.))
                    .border_1()
                    .border_color(border)
                    .rounded_md()
                    .child(
                        v_flex()
                            .id("ledger")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .children((1..=60).map(|n| {
                                div()
                                    .px_3()
                                    .py_2()
                                    .border_b_1()
                                    .border_color(border)
                                    .text_sm()
                                    .child(format!(
                                        "Line {n}: bank transfer, \u{a3}{}.00",
                                        120 + n * 7
                                    ))
                            })),
                    )
                    .child(BackToTop::new("to-top", &self.scroll).threshold(px(200.))),
            )
    }
}
