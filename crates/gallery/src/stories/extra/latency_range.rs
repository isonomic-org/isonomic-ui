// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the latency range.

use crate::Story;
use isonomic_ui::component::h_flex;
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
};
use isonomic_ui_extra::latency_range::{LatencyPoint, LatencyRange};

/// A made-up day of answer times: hour, median and 95th percentile in ms,
/// and how many runs the hour had.
const DAY: [(&str, f64, f64, u32); 18] = [
    ("6", 410., 980., 22),
    ("7", 430., 1_050., 31),
    ("8", 520., 1_320., 64),
    ("9", 610., 1_740., 92),
    ("10", 580., 1_610., 88),
    ("11", 560., 1_480., 81),
    ("12", 470., 1_190., 57),
    ("13", 540., 1_560., 73),
    ("14", 690., 2_380., 96),
    ("15", 640., 1_920., 90),
    ("16", 600., 1_700., 84),
    ("17", 520., 1_380., 66),
    ("18", 480., 6_900., 49),
    ("19", 440., 1_140., 38),
    ("20", 420., 1_020., 30),
    ("21", 400., 960., 24),
    ("22", 390., 920., 17),
    ("23", 450., 1_210., 12),
];

/// A support agent's day against a 1.5s target, and a quiet night without one.
pub struct LatencyRangeStory;

impl LatencyRangeStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self)
    }
}

impl Story for LatencyRangeStory {
    fn title() -> &'static str {
        "Latency range"
    }

    fn description() -> &'static str {
        "How fast an agent answers, hour by hour, as bars from p50 to p95 with a target line."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for LatencyRangeStory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let day = LatencyRange::new(
            "support-day",
            DAY.iter()
                .map(|(hour, p50, p95, runs)| LatencyPoint::new(*hour, *p50, *p95).runs(*runs)),
        )
        .title("Support agent answers")
        .target(1_500.)
        .on_action("Open", |_, _| {});

        let night = LatencyRange::new(
            "night",
            DAY[..8].iter().enumerate().map(|(ix, (_, p50, p95, _))| {
                LatencyPoint::new(format!("{}", ix), p50 * 0.6, p95 * 0.5)
            }),
        )
        .title("Night batch");

        h_flex()
            .flex_wrap()
            .items_start()
            .gap_6()
            .child(day)
            .child(night)
    }
}
