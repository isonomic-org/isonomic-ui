// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Progress bars with the reference's sample data, held at the reference's
//! starting state: five single bars in different tones and sizes, and two
//! segmented bars.

use isonomic_ui::component::{
    ActiveTheme as _, Sizable as _, Size,
    progress::{BarSegment, Progress, SegmentedBar},
    v_flex,
};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, Hsla, IntoElement, ParentElement as _, Render,
    Styled as _, Window, px,
};

struct Fixture {
    segmented: bool,
}

pub fn single(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { segmented: false }).into()
}

pub fn segmented(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { segmented: true }).into()
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let column = v_flex().w_full().max_w(px(384.));
        if self.segmented {
            let part = |label: &str, value: f64, color: Hsla| {
                BarSegment::new(label.to_string(), value, color)
            };
            return column
                .gap_2()
                .child(
                    SegmentedBar::new("context", 200_000.)
                        .label("Context window")
                        .segments([
                            part("Conversation", 52_000., t.primary),
                            part("Files", 31_400., t.chart_2),
                            part("Tools", 11_800., t.chart_3),
                        ]),
                )
                .child(
                    SegmentedBar::new("spend", 600.)
                        .label("Spend by model")
                        .striped(true)
                        .with_size(Size::Small)
                        .segments([
                            part("Opus", 216., t.primary),
                            part("Sonnet", 180., t.chart_3),
                            part("Haiku", 97., t.chart_4),
                        ]),
                );
        }
        let bar = |id: &'static str, label: &'static str, value: f32| {
            Progress::new(id).accessibility_label(label).value(value)
        };
        column
            .gap_3()
            .child(bar("upload", "Upload", 20.))
            .child(
                bar("requests", "Requests left", 82.)
                    .color(t.success)
                    .striped(true),
            )
            .child(bar("budget", "Budget", 88.).color(t.warning).striped(true))
            .child(
                bar("output", "Output tokens", 4.)
                    .color(t.danger)
                    .with_size(Size::Small),
            )
            .child(
                bar("queued", "Queued", 35.)
                    .color(t.muted_foreground)
                    .with_size(Size::Large),
            )
    }
}
