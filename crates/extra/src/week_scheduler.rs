// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Week and day scheduler: a time grid with a column per day and a row per hour, the day's events placed on it, for booking rooms, shifts or meetings.
//!
//! Give it seven day labels for a week or one for a day. Events sit in
//! their day's column from their start to their end; events that overlap
//! share the column in side-by-side lanes. Pressing an empty slot reports
//! the day and the slot's start minute, for "new event here"; pressing an
//! event reports its id. Times are minutes from midnight, so the grid
//! needs no calendar library and the caller keeps the dates.

use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, PressTintExt as _, StyledExt as _, h_flex, press_fills, v_flex,
};
use isonomic_ui::{
    App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, prelude::FluentBuilder as _, px, relative,
};

/// One booking on the grid.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleEvent {
    /// A stable id, reported when pressed.
    pub id: SharedString,
    /// The text on the event.
    pub title: SharedString,
    /// The column, counting from zero.
    pub day: usize,
    /// Minutes from midnight.
    pub start: u16,
    /// Minutes from midnight, after `start`.
    pub end: u16,
    /// The event's colour; the theme's primary colour when unset.
    pub color: Option<Hsla>,
}

impl ScheduleEvent {
    /// An event on `day` from `start` to `end`, in minutes from midnight.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        day: usize,
        start: u16,
        end: u16,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            day,
            start,
            end: end.max(start.saturating_add(1)),
            color: None,
        }
    }

    /// Draw the event in this colour.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

/// "9:05" for 545 minutes.
pub fn clock(minute: u16) -> String {
    format!("{}:{:02}", minute / 60, minute % 60)
}

/// Where each event sits across its day's column: its lane and how many
/// lanes its group of overlapping events needs. Indexed like `events`.
///
/// Only the part of each event inside the shown hours, `first_hour` to
/// `last_hour`, counts: an event wholly outside them takes no lane and
/// gets `(0, 1)`, and two events that overlap only outside them do not
/// share the column.
pub fn lanes(events: &[ScheduleEvent], first_hour: u8, last_hour: u8) -> Vec<(usize, usize)> {
    let (top, bottom) = (u16::from(first_hour) * 60, u16::from(last_hour) * 60);
    // Each event clipped to the shown hours, or `None` when it is hidden.
    let shown: Vec<Option<(u16, u16)>> = events
        .iter()
        .map(|e| {
            let (s, end) = (e.start.max(top), e.end.min(bottom));
            (s < end).then_some((s, end))
        })
        .collect();
    let mut result = vec![(0, 1); events.len()];
    let mut days: Vec<usize> = events.iter().map(|e| e.day).collect();
    days.sort_unstable();
    days.dedup();
    for day in days {
        let mut order: Vec<(usize, u16, u16)> = (0..events.len())
            .filter(|&i| events[i].day == day)
            .filter_map(|i| shown[i].map(|(s, e)| (i, s, e)))
            .collect();
        order.sort_by_key(|&(_, s, e)| (s, std::cmp::Reverse(e)));
        // Walk groups of events that overlap one another, directly or
        // through a chain, and give each the lowest free lane.
        let mut group: Vec<usize> = Vec::new();
        let mut lane_ends: Vec<u16> = Vec::new();
        let mut group_end = 0u16;
        fn finish(result: &mut [(usize, usize)], group: &mut Vec<usize>, lane_ends: &mut Vec<u16>) {
            for &i in group.iter() {
                result[i].1 = lane_ends.len();
            }
            group.clear();
            lane_ends.clear();
        }
        for (i, start, end) in order {
            if !group.is_empty() && start >= group_end {
                finish(&mut result, &mut group, &mut lane_ends);
            }
            let lane = match lane_ends.iter().position(|&free| free <= start) {
                Some(free) => {
                    lane_ends[free] = end;
                    free
                }
                None => {
                    lane_ends.push(end);
                    lane_ends.len() - 1
                }
            };
            result[i].0 = lane;
            group_end = if group.is_empty() {
                end
            } else {
                group_end.max(end)
            };
            group.push(i);
        }
        finish(&mut result, &mut group, &mut lane_ends);
    }
    result
}

/// The part of `start..end` inside the shown hours, as fractions of the
/// shown span from its top, or `None` when it falls outside.
pub fn visible_span(start: u16, end: u16, first_hour: u8, last_hour: u8) -> Option<(f32, f32)> {
    let (top, bottom) = (u16::from(first_hour) * 60, u16::from(last_hour) * 60);
    let (s, e) = (start.max(top), end.min(bottom));
    if e <= s {
        return None;
    }
    let span = f32::from(bottom - top);
    Some((f32::from(s - top) / span, f32::from(e - s) / span))
}

type SlotHandler = Rc<dyn Fn(usize, u16, &mut Window, &mut App)>;
type EventHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A grid of days and hours with events on it.
#[derive(IntoElement)]
pub struct WeekScheduler {
    id: ElementId,
    days: Vec<SharedString>,
    events: Vec<ScheduleEvent>,
    hours: (u8, u8),
    hour_height: f32,
    slot: u16,
    today: Option<usize>,
    now: Option<u16>,
    selected: Option<SharedString>,
    on_slot: Option<SlotHandler>,
    on_event: Option<EventHandler>,
}

impl WeekScheduler {
    /// A grid with a column for each of `days`, labelled such as "Mon 7".
    pub fn new(
        id: impl Into<ElementId>,
        days: Vec<SharedString>,
        events: Vec<ScheduleEvent>,
    ) -> Self {
        Self {
            id: id.into(),
            days,
            events,
            hours: (8, 18),
            hour_height: 48.,
            slot: 30,
            today: None,
            now: None,
            selected: None,
            on_slot: None,
            on_event: None,
        }
    }

    /// The hours shown, from `first` to `last` (0 to 24). Defaults to 8 to 18.
    pub fn hours(mut self, first: u8, last: u8) -> Self {
        let last = last.clamp(1, 24);
        self.hours = (first.min(last - 1), last);
        self
    }

    /// The height of an hour in pixels. Defaults to 48.
    pub fn hour_height(mut self, height: f32) -> Self {
        self.hour_height = height.max(16.);
        self
    }

    /// The length of a pressable slot in minutes: 15, 30 or 60. Defaults to 30.
    pub fn slot_minutes(mut self, minutes: u16) -> Self {
        self.slot = if matches!(minutes, 15 | 30 | 60) {
            minutes
        } else {
            30
        };
        self
    }

    /// Mark a column as today and, with `now`, draw the current time on it.
    pub fn today(mut self, day: usize, now: Option<u16>) -> Self {
        self.today = Some(day);
        self.now = now;
        self
    }

    /// Draw this event as selected.
    pub fn selected(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected = id.map(Into::into);
        self
    }

    /// Run with the day and the start minute of a pressed empty slot.
    pub fn on_slot_click(
        mut self,
        handler: impl Fn(usize, u16, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_slot = Some(Rc::new(handler));
        self
    }

    /// Run with the id of a pressed event.
    pub fn on_event_click(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_event = Some(Rc::new(handler));
        self
    }

    fn part(&self, part: impl Into<SharedString>) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), part.into())
    }
}

const GUTTER: f32 = 52.;

impl RenderOnce for WeekScheduler {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (border, quiet, primary, danger, fg, radius) = (
            theme.border,
            theme.muted_foreground,
            theme.primary,
            theme.danger,
            theme.foreground,
            theme.radius,
        );
        let (first, last) = self.hours;
        let hours = usize::from(last - first);
        let body_height = self.hour_height * hours as f32;
        let slots_per_hour = 60 / self.slot;
        let slot_height = self.hour_height / f32::from(slots_per_hour);
        let placed = lanes(&self.events, first, last);

        let header = h_flex()
            .border_b_1()
            .border_color(border)
            .child(div().w(px(GUTTER)).flex_none())
            .children(self.days.iter().enumerate().map(|(day, label)| {
                let today = self.today == Some(day);
                div()
                    .flex_1()
                    .min_w(px(80.))
                    .py_2()
                    .text_center()
                    .text_label()
                    .when(today, |this| this.text_color(primary))
                    .border_l_1()
                    .border_color(border)
                    .child(label.clone())
            }));

        let gutter = v_flex()
            .w(px(GUTTER))
            .flex_none()
            .children((first..last).map(|hour| {
                div()
                    .h(px(self.hour_height))
                    .pr_2()
                    .text_right()
                    .text_caption()
                    .text_color(quiet)
                    .child(clock(u16::from(hour) * 60))
            }));

        let columns = self.days.iter().enumerate().map(|(day, label)| {
            let slots = (0..hours * usize::from(slots_per_hour)).map(|ix| {
                let minute = u16::from(first) * 60 + ix as u16 * self.slot;
                let on_hour = minute % 60 == 0;
                let handler = self.on_slot.clone();
                let enabled = handler.is_some();
                div()
                    .id(self.part(format!("slot-{day}-{minute}")))
                    .test_support()
                    .role(Role::GridCell)
                    .aria_label(format!("{label}, {}", clock(minute)))
                    .h(px(slot_height))
                    .w_full()
                    .when(on_hour && ix > 0, |this| {
                        this.border_t_1().border_color(border)
                    })
                    .when_some(handler, |this, handler| {
                        this.pressable(enabled)
                            .press_tint(cx)
                            .on_click(move |_, window, cx| handler(day, minute, window, cx))
                    })
            });
            let events = self
                .events
                .iter()
                .zip(&placed)
                .filter(|(e, _)| e.day == day)
                .filter_map(|(event, &(lane, lanes))| {
                    let (top, height) = visible_span(event.start, event.end, first, last)?;
                    let color = event.color.unwrap_or(primary);
                    let fill = color.opacity(0.16);
                    let (hover, held) = press_fills(fill, cx);
                    let group: SharedString = format!("{}-event-{}", self.id, event.id).into();
                    let pressable = self.on_event.is_some();
                    let selected = self.selected.as_ref() == Some(&event.id);
                    let handler = self.on_event.clone();
                    let id = event.id.clone();
                    let short = height * body_height < 34.;
                    Some(
                        v_flex()
                            .id(self.part(format!("event-{}", event.id)))
                            .test_support()
                            .role(if pressable { Role::Button } else { Role::Group })
                            .aria_label(format!(
                                "{}, {label}, {} to {}",
                                event.title,
                                clock(event.start),
                                clock(event.end)
                            ))
                            .aria_selected(selected)
                            .absolute()
                            .top(px(top * body_height))
                            .h(px((height * body_height - 2.).max(10.)))
                            .left(relative(lane as f32 / lanes as f32))
                            .w(relative(1. / lanes as f32))
                            .p_0p5()
                            .group(group.clone())
                            .child(
                                v_flex()
                                    .id(self.part(format!("event-{}-card", event.id)))
                                    .size_full()
                                    .overflow_hidden()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded(radius)
                                    .bg(fill)
                                    .border_l_2()
                                    .border_color(color)
                                    .when(selected, |this| this.border_1().border_l_2())
                                    // The card carries the fill, so it shows the
                                    // hover and press of the event around it.
                                    .when(pressable, |this| {
                                        this.group_hover(group.clone(), move |s| s.bg(hover))
                                            .group_active(group.clone(), move |s| s.bg(held))
                                    })
                                    .text_color(fg)
                                    .child(div().text_caption().font_semibold().truncate().child(
                                        if short {
                                            format!("{} {}", clock(event.start), event.title)
                                        } else {
                                            event.title.to_string()
                                        },
                                    ))
                                    .when(!short, |this| {
                                        this.child(div().text_caption().text_color(quiet).child(
                                            format!(
                                                "{} \u{2013} {}",
                                                clock(event.start),
                                                clock(event.end)
                                            ),
                                        ))
                                    }),
                            )
                            .when_some(handler, |this, handler| {
                                this.pressable(true).on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    handler(id.clone(), window, cx)
                                })
                            }),
                    )
                });
            let now_line = (self.today == Some(day))
                .then_some(self.now)
                .flatten()
                .and_then(|now| visible_span(now, now.saturating_add(1), first, last))
                .map(|(top, _)| {
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(top * body_height))
                        .h(px(2.))
                        .bg(danger)
                });
            div()
                .id(self.part(format!("day-{day}")))
                .test_support()
                .role(Role::Group)
                .aria_label(label.clone())
                .relative()
                .flex_1()
                .min_w(px(80.))
                .h(px(body_height))
                .border_l_1()
                .border_color(border)
                .children(slots)
                .children(events)
                .children(now_line)
        });

        v_flex()
            .id(self.id.clone())
            .test_support()
            .role(Role::Grid)
            .aria_label(if self.days.len() == 1 {
                format!("Day: {}", self.days[0])
            } else {
                "Week".into()
            })
            .w_full()
            .border_1()
            .border_color(border)
            .rounded(theme.radius_lg)
            .overflow_hidden()
            .child(header)
            .child(
                h_flex()
                    .id(self.part("body"))
                    .items_start()
                    .overflow_y_scroll()
                    .child(gutter)
                    .children(columns),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(id: &str, day: usize, start: u16, end: u16) -> ScheduleEvent {
        ScheduleEvent::new(id.to_string(), id.to_string(), day, start, end)
    }

    #[test]
    fn clock_reads_hours_and_minutes() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(545), "9:05");
        assert_eq!(clock(23 * 60 + 59), "23:59");
    }

    #[test]
    fn separate_events_get_the_whole_column() {
        let events = [
            at("a", 0, 540, 600),
            at("b", 0, 600, 660),
            at("c", 1, 540, 600),
        ];
        assert_eq!(lanes(&events, 8, 18), vec![(0, 1), (0, 1), (0, 1)]);
    }

    #[test]
    fn overlapping_events_share_lanes_and_reuse_free_ones() {
        // a 9-11, b 9:30-10, c 10-10:30: b and c fit one lane beside a.
        let events = [
            at("a", 0, 540, 660),
            at("b", 0, 570, 600),
            at("c", 0, 600, 630),
        ];
        assert_eq!(lanes(&events, 8, 18), vec![(0, 2), (1, 2), (1, 2)]);
        // Three at once need three lanes; the next group starts afresh.
        let events = [
            at("a", 2, 540, 600),
            at("b", 2, 540, 600),
            at("c", 2, 550, 590),
            at("d", 2, 700, 720),
        ];
        assert_eq!(lanes(&events, 8, 18), vec![(0, 3), (1, 3), (2, 3), (0, 1)]);
    }

    #[test]
    fn events_outside_the_shown_hours_take_no_lane() {
        // Shown 8 to 18. a is wholly before 8 and d wholly after 18, so
        // b, which a overlaps, keeps the whole column; c overlaps e only
        // before 8, so they do not share either, and f runs past 18 but
        // shows its first ten minutes.
        let events = [
            at("a", 0, 420, 470),
            at("b", 0, 450, 540),
            at("d", 0, 1090, 1150),
            at("c", 1, 400, 470),
            at("e", 1, 420, 600),
            at("f", 1, 1070, 1100),
        ];
        assert_eq!(lanes(&events, 8, 18), vec![(0, 1); 6]);
        // Shown from 7, a and b overlap and share the column.
        assert_eq!(lanes(&events[..2], 7, 18), vec![(0, 2), (1, 2)]);
        // Clipped to the shown hours, c and e still overlap from 8 to 8:20.
        // Both now start at 8, so the longer, e, takes the first lane.
        let clipped = [at("c", 1, 400, 500), at("e", 1, 420, 600)];
        assert_eq!(lanes(&clipped, 8, 18), vec![(1, 2), (0, 2)]);
    }

    #[test]
    fn spans_are_clipped_to_the_shown_hours() {
        assert_eq!(visible_span(480, 540, 8, 18), Some((0., 0.1)));
        assert_eq!(visible_span(420, 510, 8, 18), Some((0., 0.05)));
        assert_eq!(visible_span(1050, 1200, 8, 18), Some((0.95, 0.05)));
        assert_eq!(visible_span(300, 420, 8, 18), None);
    }

    #[test]
    fn an_event_always_ends_after_it_starts() {
        assert_eq!(at("z", 0, 600, 600).end, 601);
    }
}
