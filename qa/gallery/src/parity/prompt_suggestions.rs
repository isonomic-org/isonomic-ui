// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Prompt suggestions with the reference's sample data: four starter cards,
//! and follow-up chips under an answer, with a refresh that swaps the set.

use std::time::Duration;

use isonomic_ui::assets::IconName;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use isonomic_ui_extra::prompt_suggestions::{PromptSuggestions, Suggestion};

const HEADING: &str = "What should we work on?";
const STARTERS: [(&str, &str, &str, IconName); 4] = [
    (
        "a",
        "Localize the onboarding flow",
        "German and Japanese, with the glossary",
        IconName::Globe,
    ),
    (
        "b",
        "Chart last month's signups",
        "By plan and by country",
        IconName::ChartBar,
    ),
    (
        "c",
        "Draft the 2.4 release email",
        "From the merged pull requests",
        IconName::Email,
    ),
    (
        "d",
        "Find unused feature flags",
        "Across web and api",
        IconName::Search,
    ),
];
const FOLLOW_UPS: [[&str; 3]; 2] = [
    [
        "Send test emails to me",
        "Add Japanese next",
        "Show the German subject lines",
    ],
    [
        "Compare open rates by locale",
        "Schedule for Monday 9:00",
        "Review the plan names",
    ],
];
const ANSWER: &str =
    "All four onboarding emails now have German versions, with product names kept in English.";

struct Fixture {
    chips: bool,
    set: usize,
    refreshing: bool,
    sent: Option<SharedString>,
}

pub fn cards(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture::new(false)).into()
}

pub fn chips(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture::new(true)).into()
}

impl Fixture {
    fn new(chips: bool) -> Self {
        Self {
            chips,
            set: 0,
            refreshing: false,
            sent: None,
        }
    }
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        if !self.chips {
            let starters = STARTERS
                .iter()
                .map(|(id, title, hint, icon)| Suggestion::new(*id, *title).hint(*hint).icon(*icon))
                .collect();
            return div()
                .w_full()
                .when_some(self.sent.as_ref(), |el, _| el.opacity(0.6))
                .child(
                    PromptSuggestions::new("starters", starters)
                        .heading(HEADING)
                        .columns(2)
                        .on_select(move |_, text, _, cx| {
                            this.update(cx, |this, cx| {
                                this.sent = Some(text.clone());
                                cx.notify();
                            })
                        }),
                )
                .into_any_element();
        }
        let refresh = cx.entity();
        let chips = FOLLOW_UPS[self.set]
            .iter()
            .enumerate()
            .map(|(ix, title)| Suggestion::new(format!("f{}", self.set * 3 + ix + 1), *title))
            .collect();
        let quiet = cx.theme().muted_foreground;
        v_flex()
            .w_full()
            .max_w(px(576.))
            .gap_3()
            .child(div().text_sm().child(ANSWER))
            .child(
                PromptSuggestions::new("follow-ups", chips)
                    .chips()
                    .refreshing(self.refreshing)
                    .on_select(move |_, text, _, cx| {
                        this.update(cx, |this, cx| {
                            this.sent = Some(text.clone());
                            cx.notify();
                        })
                    })
                    .on_refresh(move |_, cx| {
                        refresh.update(cx, |this, cx| {
                            this.refreshing = true;
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                cx.background_executor()
                                    .timer(Duration::from_millis(700))
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    this.set = (this.set + 1) % FOLLOW_UPS.len();
                                    this.refreshing = false;
                                    cx.notify();
                                });
                            })
                            .detach();
                        })
                    }),
            )
            .when_some(self.sent.clone(), |el, sent| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(quiet)
                        .child(format!("Sent: {sent}")),
                )
            })
            .into_any_element()
    }
}
