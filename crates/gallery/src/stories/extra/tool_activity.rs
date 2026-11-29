// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the tool activity card.

use crate::Story;
use isonomic_ui::component::v_flex;
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
};
use isonomic_ui_extra::tool_activity::{ActivityDay, ActivityTool, ToolActivity};

/// A made-up fortnight: per day, calls to search, files, browser, calendar
/// and email.
const FORTNIGHT: [(&str, [u64; 5]); 14] = [
    ("12", [40, 12, 0, 3, 8]),
    ("13", [52, 9, 4, 2, 10]),
    ("14", [61, 20, 0, 0, 12]),
    ("15", [12, 2, 0, 0, 1]),
    ("16", [8, 0, 0, 0, 0]),
    ("17", [70, 31, 9, 5, 14]),
    ("18", [88, 26, 12, 4, 20]),
    ("19", [94, 40, 6, 7, 18]),
    ("20", [73, 35, 0, 3, 16]),
    ("21", [66, 22, 2, 6, 11]),
    ("22", [20, 3, 0, 0, 2]),
    ("23", [14, 0, 0, 1, 0]),
    ("24", [81, 44, 15, 8, 23]),
    ("25", [57, 19, 7, 2, 9]),
];

/// A research agent's fortnight across five tools, and a new agent's week.
pub struct ToolActivityStory;

impl ToolActivityStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self)
    }
}

impl Story for ToolActivityStory {
    fn title() -> &'static str {
        "Tool activity"
    }

    fn description() -> &'static str {
        "Which tools an agent used, day by day, as a field of dots that light up the busier the day."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for ToolActivityStory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ids = ["search", "files", "browser", "calendar", "email"];
        let tools = [
            ActivityTool::new("search", "Web search"),
            ActivityTool::new("files", "Read files"),
            ActivityTool::new("browser", "Browser"),
            ActivityTool::new("calendar", "Calendar"),
            ActivityTool::new("email", "Send email"),
        ];
        let days = FORTNIGHT.iter().map(|(label, counts)| {
            ids.iter().zip(counts).fold(
                ActivityDay::new(format!("Nov {label}")),
                |day, (id, calls)| day.count(*id, *calls),
            )
        });
        let research = ToolActivity::new("research", tools.clone(), days)
            .title("Research agent tools")
            .on_action("Open", |_, _| {});

        let week = FORTNIGHT[7..].iter().map(|(label, counts)| {
            ActivityDay::new(*label)
                .count("search", counts[0] / 4)
                .count("files", counts[1] / 3)
        });
        let new_agent = ToolActivity::new("new-agent", tools[..2].to_vec(), week)
            .title("New agent, first week")
            .unit("uses");

        v_flex().gap_6().child(research).child(new_agent)
    }
}
