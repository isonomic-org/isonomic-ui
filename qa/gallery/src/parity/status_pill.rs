// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Status badges with the reference's sample data: five statuses at the
//! regular size, three at the small size, and a row of plain tags.

use isonomic_ui::assets::IconName;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, ElementId, IntoElement, ParentElement as _, Render,
    Styled as _, Window,
};
use isonomic_ui_extra::common::Tone;
use isonomic_ui_extra::status_badge::StatusBadge;

/// The first row: label, tone and leading icon, at the regular size.
const REGULAR: [(&str, Tone, Option<IconName>); 5] = [
    ("Queued", Tone::Neutral, None),
    ("Running", Tone::Info, None),
    ("Done", Tone::Success, Some(IconName::CheckmarkFilled)),
    ("Failed", Tone::Danger, Some(IconName::CloseFilled)),
    (
        "Needs review",
        Tone::Warning,
        Some(IconName::WarningAltFilled),
    ),
];
/// The second row, at the small size.
const SMALL: [(&str, Tone, Option<IconName>); 3] = [
    ("Waiting", Tone::Neutral, Some(IconName::TimeFilled)),
    ("Healthy", Tone::Success, None),
    ("High risk", Tone::Danger, None),
];
const TAGS: [&str; 5] = ["opus-5.5", "http", "stdio", "feat/onboarding-de", ".tsx"];

struct Fixture {
    tags: bool,
}

pub fn statuses(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { tags: false }).into()
}

pub fn tags(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { tags: true }).into()
}

fn badge(row: &str, ix: usize, (label, tone, icon): (&str, Tone, Option<IconName>)) -> StatusBadge {
    let badge = StatusBadge::new(
        ElementId::Name(format!("{row}-{ix}").into()),
        label.to_string(),
    )
    .tone(tone);
    match icon {
        Some(icon) => badge.icon(icon),
        None => badge,
    }
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = || h_flex().flex_wrap().items_center().justify_center().gap_2();
        if self.tags {
            return v_flex()
                .items_center()
                .child(row().children(TAGS.iter().enumerate().map(|(ix, tag)| {
                    StatusBadge::new(ElementId::Name(format!("tag-{ix}").into()), *tag)
                })));
        }
        v_flex()
            .items_center()
            .gap_4()
            .child(
                row().children(
                    REGULAR
                        .into_iter()
                        .enumerate()
                        .map(|(ix, b)| badge("regular", ix, b).medium()),
                ),
            )
            .child(
                row().children(
                    SMALL
                        .into_iter()
                        .enumerate()
                        .map(|(ix, b)| badge("small", ix, b)),
                ),
            )
    }
}
