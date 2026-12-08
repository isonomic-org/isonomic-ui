// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A step trail whose steps carry a status line without a timer draws, in a
//! headless window, and asks for no timer.

use isonomic_ui::{
    AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Point, Render, Styled as _,
    TestAppContext, Window, WindowBounds, WindowOptions, div, px, size, test::TestWindowExt as _,
};
use isonomic_ui_extra::step_trail::{StepTrail, TrailState, TrailStep};

struct Harness;

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p_4().child(
            StepTrail::new("plan")
                .title("Move to the new laptop")
                .step(
                    TrailStep::new("backup", "Back up the old laptop")
                        .done(std::time::Duration::from_secs(40))
                        .status("Everything but the downloads folder"),
                )
                .step(
                    TrailStep::new("copy", "Copy the files")
                        .state(TrailState::Running)
                        .status("Use a USB drive or the local network"),
                )
                .step(TrailStep::new("check", "Check the apps").status("Sign in to each once")),
        )
    }
}

#[isonomic_ui::test]
fn status_lines_draw_on_every_kind_of_step(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let window = cx.update(|cx| {
        let bounds = Bounds {
            origin: Point::default(),
            size: size(px(600.), px(400.)),
        };
        isonomic_ui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Harness),
        )
        .expect("open test window")
    });
    cx.update_window(window.0, |_, window, cx| window.render_frame(cx))
        .unwrap();
    // Nothing runs with a start, so nothing keeps redrawing.
    cx.run_until_parked();
}
