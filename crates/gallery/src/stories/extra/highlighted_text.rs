// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for highlighted text.

use crate::Story;
use isonomic_ui::component::{
    ActiveTheme as _,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, px,
};
use isonomic_ui_extra::highlighted_text::{HighlightedText, match_ranges};

const ENTRIES: &[&str] = &[
    "Invoice INV-204 for Northgate Books, due 30 April",
    "Credit note CN-17 against invoice INV-198",
    "Bank transfer from Tally & Rowe, matched to INV-204",
    "Quarterly VAT return for Northgate Holdings",
    "Payroll run for March, 14 employees",
];

/// Searching a ledger, with each match marked.
pub struct HighlightedTextStory {
    query: Entity<InputState>,
    _changes: Subscription,
}

impl HighlightedTextStory {
    /// Create the story view.
    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let query = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Search the ledger")
                    .default_value("north inv-204")
            });
            let _changes = cx.subscribe(&query, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
            Self { query, _changes }
        })
    }
}

impl Story for HighlightedTextStory {
    fn title() -> &'static str {
        "Highlighted text"
    }

    fn description() -> &'static str {
        "Text with the words of a search marked where they appear, for search results and filtered lists."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for HighlightedTextStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query: SharedString = self.query.read(cx).value();
        let theme = cx.theme();
        let (quiet, border) = (theme.muted_foreground, theme.border);
        let hits = ENTRIES
            .iter()
            .filter(|e| !match_ranges(e, &query).is_empty())
            .count();
        v_flex()
            .gap_3()
            .w(px(520.))
            .child(Input::new(&self.query).aria_label("Search the ledger"))
            .child(
                div()
                    .text_xs()
                    .text_color(quiet)
                    .child(format!("{hits} of {} entries match", ENTRIES.len())),
            )
            .child(
                v_flex()
                    .border_1()
                    .border_color(border)
                    .rounded_md()
                    .children(ENTRIES.iter().map(|entry| {
                        div()
                            .px_3()
                            .py_2()
                            .border_b_1()
                            .border_color(border)
                            .text_sm()
                            .child(HighlightedText::new(*entry, query.clone()))
                    })),
            )
            .child(div().text_xs().text_color(quiet).child("Bold marks"))
            .child(
                HighlightedText::new("Reconciled 42 of 44 bank lines for March", "march bank")
                    .bold(true)
                    .text_sm(),
            )
    }
}
