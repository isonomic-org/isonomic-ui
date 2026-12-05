// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gantt chart: a project's tasks as bars along a day scale, with how far each has got, its milestones and what each waits on.
//!
//! Each task is a row: its name on the left, its bar on the right from its
//! first day to the day it ends, filled as far as its progress. A task of
//! no length is a milestone, drawn as a diamond. A task that waits on
//! another is joined to it by an elbow from the other's end to its start.
//! Days are whole numbers, so the chart needs no calendar library; the
//! caller names them with [`GanttChart::day_label`]. Pressing a bar or a
//! name reports the task's id.

use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{ActiveTheme as _, PressTintExt as _, h_flex, press_fills, v_flex};
use isonomic_ui::{
    App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, prelude::FluentBuilder as _, px,
};

/// One task.
#[derive(Debug, Clone, PartialEq)]
pub struct GanttTask {
    /// A stable id, reported when pressed and named by dependants.
    pub id: SharedString,
    /// The task's name.
    pub name: SharedString,
    /// The first day.
    pub start: i32,
    /// The day after the last, so a one-day task ends at `start + 1`; equal
    /// to `start` for a milestone.
    pub end: i32,
    /// How far it has got, from 0 to 1.
    pub progress: f32,
    /// The ids of the tasks it waits on.
    pub depends_on: Vec<SharedString>,
    /// The bar's colour; the theme's primary colour when unset.
    pub color: Option<Hsla>,
}

impl GanttTask {
    /// A task from `start` to `end`, the day after its last.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        start: i32,
        end: i32,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            start,
            end: end.max(start),
            progress: 0.,
            depends_on: Vec::new(),
            color: None,
        }
    }

    /// A milestone on `day`.
    pub fn milestone(id: impl Into<SharedString>, name: impl Into<SharedString>, day: i32) -> Self {
        Self::new(id, name, day, day)
    }

    /// How far the task has got, from 0 to 1.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0., 1.);
        self
    }

    /// The task waits on these.
    pub fn depends_on(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.depends_on = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Draw the bar in this colour.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Whether the task is a milestone.
    pub fn is_milestone(&self) -> bool {
        self.end == self.start
    }

    /// The task's length in days.
    pub fn days(&self) -> i32 {
        self.end - self.start
    }
}

/// The days the chart covers: from the earliest start to the latest end,
/// with a day of margin either side, or `0..1` with no tasks.
pub fn chart_range(tasks: &[GanttTask]) -> (i32, i32) {
    let first = tasks.iter().map(|t| t.start).min();
    let last = tasks.iter().map(|t| t.end.max(t.start + 1)).max();
    match (first, last) {
        (Some(first), Some(last)) => (first - 1, last + 1),
        _ => (0, 1),
    }
}

/// One straight piece of a dependency elbow, in chart pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    /// The left end, or the top for a vertical piece.
    pub x: f32,
    /// The top.
    pub y: f32,
    /// The width; zero for a vertical piece.
    pub w: f32,
    /// The height; zero for a horizontal piece.
    pub h: f32,
}

/// The elbow from the end of a bar at (`from_x`, `from_y`) to the start of
/// a later row's bar at (`to_x`, `to_y`): out to the right, down, then in.
/// When the dependant starts before the other ends, the elbow goes round:
/// out, down half a row, back, down, then in.
pub fn elbow(from_x: f32, from_y: f32, to_x: f32, to_y: f32, row: f32) -> Vec<Segment> {
    const OUT: f32 = 8.;
    let h = |x1: f32, x2: f32, y: f32| Segment {
        x: x1.min(x2),
        y,
        w: (x2 - x1).abs(),
        h: 0.,
    };
    let v = |x: f32, y1: f32, y2: f32| Segment {
        x,
        y: y1.min(y2),
        w: 0.,
        h: (y2 - y1).abs(),
    };
    let turn = from_x + OUT;
    if to_x - OUT >= turn {
        vec![
            h(from_x, to_x - OUT, from_y),
            v(to_x - OUT, from_y, to_y),
            h(to_x - OUT, to_x, to_y),
        ]
    } else {
        let mid = from_y + row / 2. * (to_y - from_y).signum();
        let back = to_x - OUT;
        vec![
            h(from_x, turn, from_y),
            v(turn, from_y, mid),
            h(back, turn, mid),
            v(back, mid, to_y),
            h(back, to_x, to_y),
        ]
    }
}

/// How a bar is read: "Design, day 3 to day 7, 40 per cent done".
pub fn spoken_task(task: &GanttTask, label: &dyn Fn(i32) -> SharedString) -> String {
    if task.is_milestone() {
        format!("{}, milestone, {}", task.name, label(task.start))
    } else if task.days() == 1 {
        format!(
            "{}, {}, {} per cent done",
            task.name,
            label(task.start),
            (task.progress * 100.).round() as i32
        )
    } else {
        format!(
            "{}, {} to {}, {} per cent done",
            task.name,
            label(task.start),
            label(task.end - 1),
            (task.progress * 100.).round() as i32
        )
    }
}

type LabelFn = Rc<dyn Fn(i32) -> SharedString>;
type TaskHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// Tasks as bars along a day scale.
#[derive(IntoElement)]
pub struct GanttChart {
    id: ElementId,
    tasks: Vec<GanttTask>,
    day_width: f32,
    row_height: f32,
    name_width: f32,
    today: Option<i32>,
    selected: Option<SharedString>,
    label: LabelFn,
    on_task: Option<TaskHandler>,
}

impl GanttChart {
    /// A chart of `tasks`, one row each, in the order given.
    pub fn new(id: impl Into<ElementId>, tasks: Vec<GanttTask>) -> Self {
        Self {
            id: id.into(),
            tasks,
            day_width: 28.,
            row_height: 32.,
            name_width: 180.,
            today: None,
            selected: None,
            label: Rc::new(|day| format!("Day {day}").into()),
            on_task: None,
        }
    }

    /// The width of a day in pixels. Defaults to 28.
    pub fn day_width(mut self, width: f32) -> Self {
        self.day_width = width.max(8.);
        self
    }

    /// Name each day, such as "Mon 7", for the scale and the screen reader.
    /// Defaults to "Day 3".
    pub fn day_label(mut self, label: impl Fn(i32) -> SharedString + 'static) -> Self {
        self.label = Rc::new(label);
        self
    }

    /// Draw a line down this day.
    pub fn today(mut self, day: i32) -> Self {
        self.today = Some(day);
        self
    }

    /// Draw this task as selected.
    pub fn selected(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected = id.map(Into::into);
        self
    }

    /// Run with the id of a pressed task.
    pub fn on_task_click(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_task = Some(Rc::new(handler));
        self
    }

    fn part(&self, part: impl Into<SharedString>) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), part.into())
    }
}

const SCALE_HEIGHT: f32 = 28.;

impl RenderOnce for GanttChart {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (border, quiet, primary, danger, muted, selected_fill, radius) = (
            theme.border,
            theme.muted_foreground,
            theme.primary,
            theme.danger,
            theme.muted,
            theme.list_active,
            theme.radius,
        );
        let (first, last) = chart_range(&self.tasks);
        let days = (last - first) as usize;
        let (dw, rh) = (self.day_width, self.row_height);
        let x_of = |day: i32| (day - first) as f32 * dw;
        let width = days as f32 * dw;
        let height = self.tasks.len() as f32 * rh;
        // Label every day when there is room, else every seventh.
        let every = if dw >= 40. { 1 } else { 7 };

        let names = v_flex()
            .w(px(self.name_width))
            .flex_none()
            .border_r_1()
            .border_color(border)
            .child(div().h(px(SCALE_HEIGHT)).border_b_1().border_color(border))
            .children(self.tasks.iter().map(|task| {
                let selected = self.selected.as_ref() == Some(&task.id);
                let handler = self.on_task.clone();
                let id = task.id.clone();
                let pressable = handler.is_some();
                h_flex()
                    .id(self.part(format!("name-{}", task.id)))
                    .test_support()
                    .when(pressable, |this| this.role(Role::Button))
                    .aria_label(task.name.clone())
                    .aria_selected(selected)
                    .h(px(rh))
                    .px_3()
                    .text_body()
                    .truncate()
                    .when(selected, |this| this.bg(selected_fill))
                    .child(task.name.clone())
                    .when_some(handler, |this, handler| {
                        this.pressable(true)
                            .map(|this| {
                                if selected {
                                    this.press_tint_on(selected_fill, cx)
                                } else {
                                    this.press_tint(cx)
                                }
                            })
                            .on_click(move |_, window, cx| handler(id.clone(), window, cx))
                    })
            }));

        let scale = div()
            .relative()
            .h(px(SCALE_HEIGHT))
            .w(px(width))
            .border_b_1()
            .border_color(border)
            .children(
                (first..last)
                    .filter(|d| (d - first) % every == 0)
                    .map(|day| {
                        div()
                            .absolute()
                            .left(px(x_of(day)))
                            .top_0()
                            .h_full()
                            .pl_1()
                            .flex()
                            .items_center()
                            .border_l_1()
                            .border_color(border)
                            .text_caption()
                            .text_color(quiet)
                            .whitespace_nowrap()
                            .child((self.label)(day))
                    }),
            );

        let grid = (first..last)
            .filter(|d| (d - first) % every == 0)
            .map(|day| {
                div()
                    .absolute()
                    .left(px(x_of(day)))
                    .top_0()
                    .h(px(height))
                    .w(px(1.))
                    .bg(border.opacity(0.5))
            });

        let row_of = |id: &SharedString| self.tasks.iter().position(|t| &t.id == id);
        let mut links = Vec::new();
        for (row, task) in self.tasks.iter().enumerate() {
            for dep in &task.depends_on {
                let Some(from_row) = row_of(dep) else {
                    continue;
                };
                let from = &self.tasks[from_row];
                let mid = |r: usize| r as f32 * rh + rh / 2.;
                links.extend(elbow(
                    x_of(from.end),
                    mid(from_row),
                    x_of(task.start),
                    mid(row),
                    rh,
                ));
            }
        }
        let link_color = quiet.opacity(0.8);
        let link_views = links.into_iter().map(|s| {
            div()
                .absolute()
                .left(px(s.x))
                .top(px(s.y))
                .w(px(s.w.max(1.)))
                .h(px(s.h.max(1.)))
                .bg(link_color)
        });

        let bars = self.tasks.iter().enumerate().map(|(row, task)| {
            let color = task.color.unwrap_or(primary);
            let selected = self.selected.as_ref() == Some(&task.id);
            let handler = self.on_task.clone();
            let id = task.id.clone();
            let spoken = spoken_task(task, self.label.as_ref());
            let top = row as f32 * rh;
            // The bar's own fills follow its hover and press too, so the
            // tint shows over a filled diamond or a bar that is done.
            let pressable = handler.is_some();
            let group: SharedString = format!("{}-bar-{}", self.id, task.id).into();
            let (hover, held) = press_fills(color, cx);
            let fill_id = self.part(format!("bar-{}-fill", task.id));
            let tinted = |this: isonomic_ui::Div| {
                this.id(fill_id.clone()).when(pressable, |this| {
                    this.group_hover(group.clone(), move |s| s.bg(hover))
                        .group_active(group.clone(), move |s| s.bg(held))
                })
            };
            let bar = if task.is_milestone() {
                let side = rh * 0.45;
                div()
                    .id(self.part(format!("bar-{}", task.id)))
                    .test_support()
                    .absolute()
                    .left(px(x_of(task.start) - side / 2.))
                    .top(px(top + (rh - side) / 2.))
                    .size(px(side))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(tinted(
                        // A square turned a quarter is a diamond; GPUI turns
                        // no boxes, so the diamond is a rounded square of
                        // the same weight.
                        div()
                            .size(px(side * 0.8))
                            .rounded(px(side * 0.2))
                            .bg(color)
                            .border_2()
                            .border_color(if selected { danger } else { color }),
                    ))
            } else {
                let w = (task.days() as f32 * dw - 2.).max(4.);
                let done = w * task.progress;
                div()
                    .id(self.part(format!("bar-{}", task.id)))
                    .test_support()
                    .absolute()
                    .left(px(x_of(task.start) + 1.))
                    .top(px(top + rh * 0.2))
                    .w(px(w))
                    .h(px(rh * 0.6))
                    .rounded(radius)
                    .overflow_hidden()
                    .bg(color.opacity(0.3))
                    .when(selected, |this| this.border_2().border_color(color))
                    .child(tinted(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .h_full()
                            .w(px(done))
                            .bg(color),
                    ))
            };
            // A bar keeps its colour under the hover and press tint.
            let rest = if task.is_milestone() {
                isonomic_ui::transparent_black()
            } else {
                color.opacity(0.3)
            };
            bar.group(group.clone())
                .role(Role::Button)
                .aria_label(spoken)
                .aria_selected(selected)
                .when_some(handler, |this, handler| {
                    this.pressable(true)
                        .press_tint_on(rest, cx)
                        .on_click(move |_, window, cx| handler(id.clone(), window, cx))
                })
        });

        let today = self.today.filter(|d| (first..last).contains(d)).map(|day| {
            div()
                .absolute()
                .left(px(x_of(day)))
                .top_0()
                .h(px(height))
                .w(px(2.))
                .bg(danger)
        });

        let rows = (0..self.tasks.len()).map(|row| {
            div()
                .absolute()
                .left_0()
                .top(px(row as f32 * rh))
                .w(px(width))
                .h(px(rh))
                .when(row % 2 == 1, |this| this.bg(muted.opacity(0.4)))
        });

        h_flex()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label("Gantt chart")
            .items_start()
            .w_full()
            .border_1()
            .border_color(border)
            .rounded(theme.radius_lg)
            .overflow_hidden()
            .child(names)
            .child(
                v_flex()
                    .id(self.part("timeline"))
                    .flex_1()
                    .overflow_x_scroll()
                    .child(scale)
                    .child(
                        div()
                            .relative()
                            .w(px(width))
                            .h(px(height))
                            .children(rows)
                            .children(grid)
                            .children(link_views)
                            .children(today)
                            .children(bars),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_range_pads_a_day_either_side() {
        let tasks = [
            GanttTask::new("a", "A", 3, 8),
            GanttTask::milestone("m", "M", 12),
        ];
        assert_eq!(chart_range(&tasks), (2, 14));
        assert_eq!(chart_range(&[]), (0, 1));
    }

    #[test]
    fn milestones_have_no_length_and_progress_is_clamped() {
        let m = GanttTask::milestone("m", "Launch", 5);
        assert!(m.is_milestone());
        assert_eq!(m.days(), 0);
        assert_eq!(GanttTask::new("a", "A", 1, 4).progress(1.5).progress, 1.);
        assert_eq!(
            GanttTask::new("a", "A", 4, 1).end,
            4,
            "an end before the start is a milestone"
        );
    }

    #[test]
    fn an_elbow_turns_down_then_in() {
        let path = elbow(100., 16., 160., 48., 32.);
        assert_eq!(path.len(), 3);
        assert_eq!(
            path[0],
            Segment {
                x: 100.,
                y: 16.,
                w: 52.,
                h: 0.
            }
        );
        assert_eq!(
            path[1],
            Segment {
                x: 152.,
                y: 16.,
                w: 0.,
                h: 32.
            }
        );
        assert_eq!(
            path[2],
            Segment {
                x: 152.,
                y: 48.,
                w: 8.,
                h: 0.
            }
        );
    }

    #[test]
    fn an_overlapping_dependant_is_reached_round_the_back() {
        let path = elbow(100., 16., 90., 80., 32.);
        assert_eq!(path.len(), 5);
        let last = path[4];
        assert_eq!(
            (last.x + last.w, last.y),
            (90., 80.),
            "ends at the bar's start"
        );
        assert_eq!(path[1].h, 16., "half a row down first");
    }

    #[test]
    fn bars_are_read_with_their_days_and_progress() {
        let label = |day: i32| SharedString::from(format!("Mon {day}"));
        let task = GanttTask::new("d", "Design", 3, 8).progress(0.4);
        assert_eq!(
            spoken_task(&task, &label),
            "Design, Mon 3 to Mon 7, 40 per cent done"
        );
        let m = GanttTask::milestone("m", "Launch", 9);
        assert_eq!(spoken_task(&m, &label), "Launch, milestone, Mon 9");
        let one = GanttTask::new("r", "Review", 5, 6).progress(1.);
        assert_eq!(
            spoken_task(&one, &label),
            "Review, Mon 5, 100 per cent done"
        );
    }
}
