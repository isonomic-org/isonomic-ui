// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Segmented switchers with the reference's sample data: a three-way mode
//! switch starting on its middle option, and two sizes, one with a disabled
//! option.

use isonomic_ui::component::{Sizable as _, Size, v_flex};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
};
use isonomic_ui_extra::segmented_switcher::{Segment, SegmentedSwitcher};

struct Fixture {
    sizes: bool,
    mode: usize,
    period: usize,
    metric: usize,
}

pub fn modes(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture::new(false)).into()
}

pub fn sizes(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture::new(true)).into()
}

impl Fixture {
    fn new(sizes: bool) -> Self {
        Self {
            sizes,
            mode: 1,
            period: 0,
            metric: 0,
        }
    }
}

/// A switcher's select handler that stores the choice with `set`.
fn select(
    cx: &mut Context<Fixture>,
    set: fn(&mut Fixture, usize),
) -> impl Fn(usize, &mut Window, &mut App) + 'static {
    let this = cx.entity();
    move |ix, _, cx| {
        this.update(cx, |this, cx| {
            set(this, ix);
            cx.notify();
        })
    }
}

fn segments(labels: &[&str]) -> Vec<Segment> {
    labels.iter().map(|l| Segment::new(l.to_string())).collect()
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.sizes {
            return v_flex().items_center().child(
                SegmentedSwitcher::new("mode", segments(&["Ask", "Plan", "Act"]), self.mode)
                    .label("Mode")
                    .with_size(Size::Small)
                    .on_select(select(cx, |this, ix| this.mode = ix)),
            );
        }
        let mut metrics = segments(&["Time", "Tokens", "Cost"]);
        metrics.push(Segment::new("Calls").disabled(true));
        v_flex()
            .items_center()
            .gap_3()
            .child(
                SegmentedSwitcher::new("period", segments(&["Week", "Month"]), self.period)
                    .label("Period")
                    .with_size(Size::Small)
                    .on_select(select(cx, |this, ix| this.period = ix)),
            )
            .child(
                SegmentedSwitcher::new("metric", metrics, self.metric)
                    .label("Metric")
                    .on_select(select(cx, |this, ix| this.metric = ix)),
            )
    }
}
