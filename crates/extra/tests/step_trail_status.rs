// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A step trail draws a status line on any step, and a timer only on a
//! running step with a start, in a headless window.

use std::time::{Duration, Instant};

use isonomic_ui::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext, Window, div,
};
use isonomic_ui_extra::step_trail::{StepTrail, TrailState, TrailStep};

struct Harness {
    started: Instant,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(isonomic_ui::px(420.)).p_4().child(
            StepTrail::new("plan")
                .title("Move to the new laptop")
                .step(
                    TrailStep::new("backup", "Back up the old laptop")
                        .done(Duration::from_secs(40))
                        .status("Everything but the downloads folder"),
                )
                .step(
                    TrailStep::new("copy", "Copy the files")
                        .state(TrailState::Running)
                        .status(
                            "Use a USB drive or the local network, whichever is nearer, and keep the old laptop plugged in until every folder has arrived on the new one",
                        ),
                )
                .step(TrailStep::new("sync", "Sync the mail").running("Syncing", self.started))
                .step(TrailStep::new("check", "Check the apps").status("Sign in to each once")),
        )
    }
}

#[isonomic_ui::test]
fn status_lines_draw_on_any_step_and_only_a_started_step_times(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let started = Instant::now();
    let (_, cx) = cx.add_window_view(move |_, _| Harness { started });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    for step in ["backup", "copy", "check"] {
        let line = cx.debug_bounds(Box::leak(format!("trail-line-{step}").into_boxed_str()));
        assert!(line.is_some(), "{step} draws its status line");
    }
    assert!(cx.debug_bounds("trail-line-sync").is_none());
    // The running step without a start draws no timer; the started one does.
    assert!(cx.debug_bounds("trail-elapsed-copy").is_none());
    assert!(cx.debug_bounds("trail-elapsed-sync").is_some());
    // A long line stays on one line.
    let line = cx.debug_bounds("trail-line-copy").expect("the line");
    let short = cx.debug_bounds("trail-line-check").expect("the line");
    assert_eq!(line.size.height, short.size.height);
}
