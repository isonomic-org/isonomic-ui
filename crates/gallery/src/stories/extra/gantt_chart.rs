// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the Gantt chart.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div,
};
use isonomic_ui_extra::gantt_chart::{GanttChart, GanttTask};

/// Moving a finance team to a new ledger over five weeks.
pub struct GanttChartStory {
    selected: Option<SharedString>,
}

impl GanttChartStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { selected: None })
    }
}

impl Story for GanttChartStory {
    fn title() -> &'static str {
        "Gantt chart"
    }

    fn description() -> &'static str {
        "A project's tasks as bars along a day scale, with how far each has got, its milestones and what each waits on."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

/// Day 0 is Monday 2 November.
fn day_name(day: i32) -> SharedString {
    const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let date = day + 2;
    let (month, date) = if date > 30 {
        ("Dec", date - 30)
    } else {
        ("Nov", date)
    };
    format!("{} {date} {month}", WEEKDAYS[day.rem_euclid(7) as usize]).into()
}

impl Render for GanttChartStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (quiet, green, magenta) = (theme.muted_foreground, theme.green, theme.magenta);
        let tasks = vec![
            GanttTask::new("scope", "Scope the move", 0, 5)
                .progress(1.)
                .color(green),
            GanttTask::new("map", "Map the chart of accounts", 5, 12)
                .progress(0.8)
                .depends_on(["scope"]),
            GanttTask::new("export", "Export history", 7, 14)
                .progress(0.5)
                .depends_on(["scope"]),
            GanttTask::new("import", "Import and reconcile", 14, 23)
                .progress(0.1)
                .depends_on(["map", "export"]),
            GanttTask::new("train", "Train the team", 19, 26).color(magenta),
            GanttTask::milestone("live", "Go live", 28).depends_on(["import", "train"]),
        ];
        let view = cx.entity();
        let note = match &self.selected {
            Some(id) => format!("Selected: {id}"),
            None => "Press a bar or a name to select a task.".into(),
        };
        v_flex()
            .gap_3()
            .child(div().text_xs().text_color(quiet).child(note))
            .child(
                GanttChart::new("ledger-move", tasks)
                    .day_width(24.)
                    .day_label(day_name)
                    .today(16)
                    .selected(self.selected.clone())
                    .on_task_click(move |id, _, cx| {
                        view.update(cx, |this, cx| {
                            this.selected = Some(id);
                            cx.notify();
                        })
                    }),
            )
    }
}
