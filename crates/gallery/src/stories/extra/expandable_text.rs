// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for expandable text.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div, px,
};
use isonomic_ui_extra::expandable_text::ExpandableText;

const NOTE: &str = "Northgate Books moved its year end from December to March this year, so the \
closing balances for the short period run from 1 January to 31 March. The opening balances were \
carried over from the audited December accounts. Two supplier invoices dated late December arrived \
in January and are accrued in the short period. The bank feed for the savings account was \
reconnected on 4 February; the eleven lines missed in between were entered by hand from the \
statement and are marked as such in the ledger.";

/// Notes on a client file, cut to a few lines.
pub struct ExpandableTextStory {
    controlled: bool,
}

impl ExpandableTextStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { controlled: false })
    }
}

impl Story for ExpandableTextStory {
    fn title() -> &'static str {
        "Expandable text"
    }

    fn description() -> &'static str {
        "A long passage cut to a few lines, with Show more to read the rest and Show less to fold it again."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for ExpandableTextStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let view = cx.entity();
        let caption = |text: &'static str| div().text_xs().text_color(quiet).child(text);
        v_flex()
            .gap_4()
            .child(caption("Three lines, the default"))
            .child(
                div()
                    .w(px(420.))
                    .text_sm()
                    .child(ExpandableText::new("note", NOTE)),
            )
            .child(caption("Two lines, held by the owner"))
            .child(
                div().w(px(320.)).text_sm().child(
                    ExpandableText::new("held", NOTE)
                        .lines(2)
                        .expanded(self.controlled)
                        .on_toggle(move |open, _, cx| {
                            view.update(cx, |this, cx| {
                                this.controlled = open;
                                cx.notify();
                            })
                        }),
                ),
            )
            .child(caption("Short text shows no toggle"))
            .child(
                div()
                    .w(px(420.))
                    .text_sm()
                    .child(ExpandableText::new("short", "Year end moved to March.")),
            )
    }
}
