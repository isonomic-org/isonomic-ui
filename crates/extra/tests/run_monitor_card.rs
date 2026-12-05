// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The run monitor card's Tab stops, checked in a headless window.

use isonomic_ui::{
    AppContext as _, Bounds, Context, ElementId, IntoElement, ParentElement as _, Point, Render,
    Role, Styled as _, TestAppContext, Window, WindowBounds, WindowOptions, base::Root,
    component::v_flex, px, size, test::TestWindowExt as _,
};
use isonomic_ui_extra::run_monitor_card::{FinishedStep, MonitorState, RunMonitorCard};

struct Harness {
    folded: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .p_4()
            .gap_4()
            .child(
                RunMonitorCard::new("live", "Reconcile March")
                    .state(MonitorState::Running, "Match payouts")
                    .usage(12, 40)
                    .budget(25)
                    .steps(vec![FinishedStep::new("Pull payouts", 2)], Some(4))
                    .folded(self.folded)
                    .on_fold(|_, _| {})
                    .on_pause(|_, _| {})
                    .on_stop(|_, _| {}),
            )
            .child(
                RunMonitorCard::new("failed", "Chase invoices")
                    .state(MonitorState::Failed, "The mail service refused it")
                    .usage(80, 61)
                    .on_fold(|_, _| {}),
            )
    }
}

fn part(card: &'static str, part: &'static str) -> ElementId {
    ElementId::NamedChild(ElementId::from(card).into(), part.into())
}

/// Tab from the first stop and record, at each stop, the expected control:
/// that it holds focus and is a named button in the accessibility tree.
fn walk(cx: &mut TestAppContext, folded: bool, stops: &[(ElementId, &str)]) {
    cx.update(isonomic_ui::init);
    let window = cx.update(|cx| {
        isonomic_ui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point::default(),
                    size: size(px(800.), px(700.)),
                })),
                ..Default::default()
            },
            cx,
            move |_, cx| cx.new(|_| Harness { folded }),
        )
        .expect("open test window")
        .0
        .downcast::<Root>()
        .expect("Base Root")
    });
    cx.update_window(window.into(), |_, window, cx| window.focus_next(cx))
        .unwrap();
    // Twice round, so the last stop is seen to lead back to the first.
    for (ix, (id, name)) in stops.iter().chain(stops).enumerate() {
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            let stop = window.find(id.clone());
            assert_eq!(stop.focused(), Some(true), "stop {ix} is {id:?}");
            assert_eq!(stop.role(), Some(Role::Button), "{id:?} is a button");
            assert_eq!(stop.label(), Some(*name), "{id:?} is named");
            window.press("tab", cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

#[isonomic_ui::test]
fn every_tab_stop_of_an_open_card_is_a_named_button(cx: &mut TestAppContext) {
    walk(
        cx,
        false,
        &[
            (part("live", "fold"), "Fold run to a bar"),
            (part("live", "stop"), "Stop"),
            (part("live", "pause"), "Pause"),
            (part("failed", "fold"), "Fold run to a bar"),
        ],
    );
}

#[isonomic_ui::test]
fn a_folded_card_keeps_one_named_tab_stop(cx: &mut TestAppContext) {
    walk(
        cx,
        true,
        &[
            (part("live", "fold"), "Show run details"),
            (part("failed", "fold"), "Fold run to a bar"),
        ],
    );
}
