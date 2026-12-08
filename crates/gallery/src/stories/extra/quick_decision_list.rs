// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the quick decision list.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _, button::Button, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div,
};
use isonomic_ui_extra::quick_decision_list::{DecisionAnswer, QuickDecision, QuickDecisionList};

/// Shows two open decisions and a folded one, and reports the last answer.
pub struct QuickDecisionListStory {
    last: SharedString,
    moved_on: bool,
}

/// The button that stands in for the person writing a new message instead
/// of answering, or brings the question back.
fn moved_on_button(id: &'static str, moved_on: bool) -> Button {
    Button::new(id).outline().small().label(if moved_on {
        "Bring the question back"
    } else {
        "Send a new message instead"
    })
}

impl QuickDecisionListStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            last: "No answer yet".into(),
            moved_on: false,
        })
    }
}

impl Story for QuickDecisionListStory {
    fn title() -> &'static str {
        "Quick decision list"
    }

    fn description() -> &'static str {
        "Open questions that each take one of two answers."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for QuickDecisionListStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let skipped = cx.entity();

        v_flex()
            .gap_3()
            .child(
                QuickDecisionList::new("decisions")
                    .decision(
                        QuickDecision::new("refund", "Refund order 4417 in full?")
                            .detail("Arrived damaged · 86.40 · customer since 2021")
                            .answers("Refund", "Offer credit"),
                    )
                    .decision(
                        QuickDecision::new("invite", "Let Dana invite outside reviewers?")
                            .detail("Applies to the Contracts workspace only"),
                    )
                    .decision(
                        QuickDecision::new("archive", "Archive 14 projects idle for a year?")
                            .answers("Archive", "Keep")
                            .collapsed(true),
                    )
                    .moved_on(self.moved_on)
                    .on_skip(move |id, _, cx| {
                        let line = format!("{id}: skipped");
                        skipped.update(cx, |this, cx| {
                            this.last = line.into();
                            cx.notify();
                        })
                    })
                    .on_decide(move |id, answer, _, cx| {
                        let picked = match answer {
                            DecisionAnswer::Primary => "main answer",
                            DecisionAnswer::Secondary => "other answer",
                        };
                        let line = format!("{id}: {picked}");
                        view.update(cx, |this, cx| {
                            this.last = line.into();
                            cx.notify();
                        })
                    }),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.last.clone()),
            )
            .child(
                moved_on_button("moved-on", self.moved_on).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.moved_on = !this.moved_on;
                        cx.notify();
                    },
                )),
            )
    }
}
