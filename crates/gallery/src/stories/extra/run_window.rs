// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the run window.

use crate::Story;
use isonomic_ui::component::v_flex;
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
};
use isonomic_ui_extra::run_window::RunWindow;

/// A morning digest window that can be moved while the agent runs, and a
/// fixed overnight backup window that runs past midnight.
pub struct RunWindowStory {
    start: u32,
    end: u32,
}

impl RunWindowStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            start: 9 * 60,
            end: 10 * 60 + 15,
        })
    }
}

impl Story for RunWindowStory {
    fn title() -> &'static str {
        "Run window"
    }

    fn description() -> &'static str {
        "When an agent may run, as a block on a time ruler that can be dragged or moved with the arrow keys."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for RunWindowStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let story = cx.entity();
        let digest = RunWindow::new("digest", (8 * 60 + 30, 11 * 60 + 30), self.start, self.end)
            .title("Morning digest")
            .agent("digest-agent", "Digest writer")
            .label("Digest")
            .now(9 * 60 + 40)
            .on_change(move |start, end, _, cx| {
                story.update(cx, |story, cx| {
                    story.start = start;
                    story.end = end;
                    cx.notify();
                });
            })
            .on_action("Open", |_, _| {});

        let backup = RunWindow::new("backup", (22 * 60, 30 * 60), 23 * 60 + 30, 26 * 60)
            .title("Nightly backup")
            .agent("backup-agent", "Backup")
            .label("Backup")
            .step(15)
            .now(21 * 60 + 10);

        v_flex().gap_6().child(digest).child(backup)
    }
}
