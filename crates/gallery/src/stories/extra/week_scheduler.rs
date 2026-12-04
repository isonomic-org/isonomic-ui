// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the week and day scheduler.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _, button::Button, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div,
};
use isonomic_ui_extra::week_scheduler::{ScheduleEvent, WeekScheduler, clock};

/// A meeting room's bookings for a week, with a day view.
pub struct WeekSchedulerStory {
    events: Vec<ScheduleEvent>,
    selected: Option<SharedString>,
    day_view: bool,
    note: String,
}

impl WeekSchedulerStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let theme = cx.theme();
            let (green, magenta) = (theme.green, theme.magenta);
            Self {
                events: vec![
                    ScheduleEvent::new("standup-0", "Standup", 0, 9 * 60, 9 * 60 + 15),
                    ScheduleEvent::new("review", "Quarter review", 0, 10 * 60, 12 * 60),
                    ScheduleEvent::new("audit", "Audit prep", 0, 11 * 60, 12 * 60 + 30)
                        .color(magenta),
                    ScheduleEvent::new("standup-1", "Standup", 1, 9 * 60, 9 * 60 + 15),
                    ScheduleEvent::new("lunch", "Team lunch", 2, 12 * 60, 13 * 60 + 30)
                        .color(green),
                    ScheduleEvent::new("close", "Month-end close", 3, 13 * 60, 17 * 60),
                    ScheduleEvent::new("vendor", "Vendor call", 3, 14 * 60, 14 * 60 + 45)
                        .color(magenta),
                    ScheduleEvent::new("payroll", "Payroll check", 3, 14 * 60 + 30, 15 * 60 + 30)
                        .color(green),
                    ScheduleEvent::new("retro", "Retro", 4, 16 * 60, 17 * 60),
                ],
                selected: None,
                day_view: false,
                note: "Press an empty slot to book it, or an event to select it.".into(),
            }
        })
    }
}

impl Story for WeekSchedulerStory {
    fn title() -> &'static str {
        "Week scheduler"
    }

    fn description() -> &'static str {
        "A time grid with a column per day and a row per hour, the day's events placed on it, for booking rooms, shifts or meetings."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

const DAYS: [&str; 5] = ["Mon 7", "Tue 8", "Wed 9", "Thu 10", "Fri 11"];

impl Render for WeekSchedulerStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let (slot_view, event_view, toggle) = (cx.entity(), cx.entity(), cx.entity());
        let (days, events): (Vec<SharedString>, Vec<ScheduleEvent>) = if self.day_view {
            (
                vec![DAYS[3].into()],
                self.events
                    .iter()
                    .filter(|e| e.day == 3)
                    .map(|e| ScheduleEvent {
                        day: 0,
                        ..e.clone()
                    })
                    .collect(),
            )
        } else {
            (
                DAYS.iter().map(|d| SharedString::from(*d)).collect(),
                self.events.clone(),
            )
        };
        let day_view = self.day_view;
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .child(div().text_xs().text_color(quiet).child(self.note.clone()))
                    .child(
                        Button::new("scheduler-view")
                            .outline()
                            .small()
                            .label(if day_view { "Week" } else { "Thursday" })
                            .on_click(move |_, _, cx| {
                                toggle.update(cx, |this, cx| {
                                    this.day_view = !this.day_view;
                                    cx.notify();
                                })
                            }),
                    ),
            )
            .child(
                WeekScheduler::new("room", days, events)
                    .hours(8, 18)
                    .hour_height(44.)
                    .today(if day_view { 0 } else { 3 }, Some(14 * 60 + 10))
                    .selected(self.selected.clone())
                    .on_slot_click(move |day, minute, _, cx| {
                        slot_view.update(cx, |this, cx| {
                            let day = if this.day_view { 3 } else { day };
                            let id = format!("new-{}", this.events.len());
                            this.events.push(ScheduleEvent::new(
                                id.clone(),
                                "New booking",
                                day,
                                minute,
                                minute + 30,
                            ));
                            this.selected = Some(id.into());
                            this.note = format!("Booked {} at {}.", DAYS[day], clock(minute));
                            cx.notify();
                        })
                    })
                    .on_event_click(move |id, _, cx| {
                        event_view.update(cx, |this, cx| {
                            if let Some(e) = this.events.iter().find(|e| e.id == id) {
                                this.note =
                                    format!("{}: {} to {}.", e.title, clock(e.start), clock(e.end));
                            }
                            this.selected = Some(id);
                            cx.notify();
                        })
                    }),
            )
    }
}
