// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Time slot picker: picks a start time from slots at a set step within working hours, greys out booked slots, and writes times the 12- or 24-hour way.
//!
//! The field shows the picked time, and the end time too when a length is
//! set, such as "9:30 – 10:00 am". Its menu lists every slot from the first
//! to the last and ticks the picked one; booked slots show but can't be
//! picked.
//!
//! Given days, it opens up into a card instead: five days side by side,
//! each a column of pill-shaped slots. Booked slots are hatched and struck
//! through, recommended ones carry a sparkle, and the picked one fills
//! with the selection colour. A switch in the header flips every time to
//! the guest's zone (a menu when there are more than two zones). Picking a
//! slot slides in a bar that says it back with Confirm; once confirmed the
//! card becomes a summary with Pick another time. The grid is one Tab stop:
//! the arrow keys move up and down a day and across days, and Enter or
//! Space picks.

use std::rc::Rc;

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::{MotionReveal, PressableExt as _, transition};
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex, look,
    menu::{DropdownMenu as _, PopupMenuItem},
    switch::Switch,
    v_flex,
};
use isonomic_ui::{
    App, Bounds, ElementId, FocusHandle, Hsla, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, PathBuilder, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder as _, px, white,
};

use crate::common::{ease_out, over, panel, shell, shell_header};

/// A day to offer slots on.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotDay {
    /// Identifies it.
    pub id: SharedString,
    /// Its weekday, short: "Tue".
    pub weekday: SharedString,
    /// Its date, short: "18".
    pub date: SharedString,
    /// The whole day in words, for the confirm step: "Tuesday 18 November".
    pub long: SharedString,
    /// Start times already taken.
    pub booked: Vec<u32>,
    /// Start times recommended, marked with a sparkle.
    pub suggested: Vec<u32>,
}

impl SlotDay {
    /// Create a day with nothing booked.
    pub fn new(
        id: impl Into<SharedString>,
        weekday: impl Into<SharedString>,
        date: impl Into<SharedString>,
        long: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            weekday: weekday.into(),
            date: date.into(),
            long: long.into(),
            booked: Vec::new(),
            suggested: Vec::new(),
        }
    }

    /// Mark these start times as recommended.
    pub fn suggested(mut self, starts: impl IntoIterator<Item = u32>) -> Self {
        self.suggested = starts.into_iter().collect();
        self
    }

    /// Mark these start times as taken.
    pub fn booked(mut self, starts: impl IntoIterator<Item = u32>) -> Self {
        self.booked = starts.into_iter().collect();
        self
    }
}

/// A time zone to show the times in.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotZone {
    /// Its name: "London".
    pub name: SharedString,
    /// Minutes ahead of the zone the slots are given in; negative behind.
    pub offset: i32,
}

impl SlotZone {
    /// Create a zone that many minutes ahead of the slots' own zone.
    pub fn new(name: impl Into<SharedString>, offset: i32) -> Self {
        Self {
            name: name.into(),
            offset,
        }
    }
}

/// The start times of a day that aren't booked.
pub fn free_slots(slots: &[u32], booked: &[u32]) -> Vec<u32> {
    slots
        .iter()
        .copied()
        .filter(|start| !booked.contains(start))
        .collect()
}

/// A time moved by a zone's offset: the time on that clock and how many
/// days it moved, -1, 0 or 1.
pub fn zone_shift(minutes: u32, offset: i32) -> (u32, i32) {
    let day = 24 * 60;
    let at = minutes as i32 + offset;
    (at.rem_euclid(day) as u32, at.div_euclid(day))
}

/// A slot written on a zone's clock, saying when it falls on another day:
/// "9:30 – 10:00 pm, the day before".
pub fn zoned_span(start: u32, length: Option<u32>, offset: i32, twelve_hour: bool) -> String {
    let (at, days) = zone_shift(start, offset);
    let mut words = match length {
        Some(len) => write_span(at, len, twelve_hour),
        None => write_time(at, twelve_hour),
    };
    match days {
        d if d > 0 => words.push_str(", the next day"),
        d if d < 0 => words.push_str(", the day before"),
        _ => {}
    }
    words
}

/// A zone's offset from the slots' own zone in words: "same time",
/// "+5:30", "-8".
pub fn offset_words(offset: i32) -> String {
    if offset == 0 {
        return "same time".into();
    }
    let sign = if offset > 0 { '+' } else { '-' };
    let (h, m) = (offset.abs() / 60, offset.abs() % 60);
    if m == 0 {
        format!("{sign}{h}h")
    } else {
        format!("{sign}{h}:{m:02}")
    }
}

/// Start times from `first` up to but not past `last`, `step` minutes apart, all in minutes after midnight.
pub fn day_slots(first: u32, last: u32, step: u32) -> Vec<u32> {
    let step = step.max(1);
    (first..=last.min(24 * 60 - 1))
        .step_by(step as usize)
        .collect()
}

/// A time in minutes after midnight, written "9:30 am" or "09:30".
pub fn write_time(minutes: u32, twelve_hour: bool) -> String {
    let minutes = minutes % (24 * 60);
    let (h, m) = (minutes / 60, minutes % 60);
    if twelve_hour {
        let half = if h < 12 { "am" } else { "pm" };
        let h = match h % 12 {
            0 => 12,
            h => h,
        };
        format!("{h}:{m:02} {half}")
    } else {
        format!("{h:02}:{m:02}")
    }
}

/// A start and end, writing the am or pm once when both share it: "9:30 – 10:00 am".
pub fn write_span(start: u32, length: u32, twelve_hour: bool) -> String {
    let end = start + length;
    let (a, b) = (write_time(start, twelve_hour), write_time(end, twelve_hour));
    if twelve_hour && a.ends_with(&b[b.len() - 2..]) {
        format!("{} \u{2013} {b}", &a[..a.len() - 3])
    } else {
        format!("{a} \u{2013} {b}")
    }
}

type PickHandler = Rc<dyn Fn(u32, &mut Window, &mut App)>;
type ConfirmHandler = Rc<dyn Fn(&SharedString, u32, &mut Window, &mut App)>;
type DayHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ZoneHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Picks a start time.
#[derive(IntoElement)]
pub struct TimeSlotPicker {
    id: ElementId,
    style: StyleRefinement,
    picked: Option<u32>,
    first: u32,
    last: u32,
    step: u32,
    length: Option<u32>,
    booked: Vec<u32>,
    twelve_hour: bool,
    label: SharedString,
    on_pick: Option<PickHandler>,
    days: Vec<SlotDay>,
    day: Option<SharedString>,
    zones: Vec<SlotZone>,
    zone: usize,
    confirming: bool,
    confirmed: bool,
    on_day: Option<DayHandler>,
    on_zone: Option<ZoneHandler>,
    on_confirm: Option<ConfirmHandler>,
    on_back: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl TimeSlotPicker {
    /// Create a picker over 9 am to 5 pm in half hours.
    pub fn new(id: impl Into<ElementId>, picked: Option<u32>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            picked,
            first: 9 * 60,
            last: 17 * 60,
            step: 30,
            length: None,
            booked: Vec::new(),
            twelve_hour: true,
            label: "Start time".into(),
            on_pick: None,
            days: Vec::new(),
            day: None,
            zones: Vec::new(),
            zone: 0,
            confirming: false,
            confirmed: false,
            on_day: None,
            on_zone: None,
            on_confirm: None,
            on_back: None,
        }
    }

    /// Open up into a panel over these days, each with its own bookings.
    pub fn days(mut self, days: Vec<SlotDay>) -> Self {
        self.days = days;
        self
    }

    /// The day showing, by id. The first day with a free slot otherwise.
    pub fn day(mut self, id: Option<SharedString>) -> Self {
        self.day = id;
        self
    }

    /// Run with a day's id when it is chosen in the strip.
    pub fn on_day(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_day = Some(Rc::new(handler));
        self
    }

    /// Offer these time zones in a menu; the first is the slots' own.
    pub fn zones(mut self, zones: Vec<SlotZone>) -> Self {
        self.zones = zones;
        self
    }

    /// The zone the times show in, by place in the list.
    pub fn zone(mut self, ix: usize) -> Self {
        self.zone = ix;
        self
    }

    /// Run with a zone's place in the list when it is picked.
    pub fn on_zone(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_zone = Some(Rc::new(handler));
        self
    }

    /// Show the confirm step for the picked slot.
    pub fn confirming(mut self, confirming: bool) -> Self {
        self.confirming = confirming;
        self
    }

    /// Say the pick is confirmed: the confirm step shows it done.
    pub fn confirmed(mut self, confirmed: bool) -> Self {
        self.confirmed = confirmed;
        self
    }

    /// Run with the day and start when Confirm is pressed.
    pub fn on_confirm(
        mut self,
        handler: impl Fn(&SharedString, u32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Run when the confirm step's Change is pressed, to go back to picking.
    pub fn on_back(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(handler));
        self
    }

    /// Offer slots from `first` to `last`, `step` minutes apart, in minutes after midnight.
    pub fn hours(mut self, first: u32, last: u32, step: u32) -> Self {
        self.first = first;
        self.last = last.max(first);
        self.step = step.max(1);
        self
    }

    /// Show the end time for a slot this many minutes long.
    pub fn length(mut self, minutes: u32) -> Self {
        self.length = Some(minutes);
        self
    }

    /// Grey out these start times.
    pub fn booked(mut self, starts: impl IntoIterator<Item = u32>) -> Self {
        self.booked = starts.into_iter().collect();
        self
    }

    /// Write times the 24-hour way.
    pub fn twenty_four_hour(mut self) -> Self {
        self.twelve_hour = false;
        self
    }

    /// Name the field for screen readers.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Run with the start time picked, in minutes after midnight.
    pub fn on_pick(mut self, handler: impl Fn(u32, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

impl Styled for TimeSlotPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Where an arrow key moves the focus in the week grid: up and down within
/// a day, left and right across days, held at the edges. Days with no slots
/// are skipped over sideways.
pub fn grid_step(
    (col, row): (usize, usize),
    key: &str,
    lengths: &[usize],
) -> Option<(usize, usize)> {
    let fit = |col: usize, row: usize| (col, row.min(lengths[col].saturating_sub(1)));
    match key {
        "up" => Some(fit(col, row.saturating_sub(1))),
        "down" => Some(fit(col, row + 1)),
        "left" => (0..col)
            .rev()
            .find(|c| lengths[*c] > 0)
            .map(|c| fit(c, row))
            .or(Some((col, row))),
        "right" => (col + 1..lengths.len())
            .find(|c| lengths[*c] > 0)
            .map(|c| fit(c, row))
            .or(Some((col, row))),
        _ => None,
    }
}

/// A slot's spoken name: "Tuesday 18 November 10:30 – 11:00 am, busy,
/// suggested, selected".
pub fn slot_words(day: &str, time: &str, busy: bool, suggested: bool, picked: bool) -> String {
    format!(
        "{day} {time}{}{}{}",
        if busy { ", busy" } else { "" },
        if suggested && !busy {
            ", suggested"
        } else {
            ""
        },
        if picked { ", selected" } else { "" }
    )
}

/// Diagonal hatching inside a pill-shaped box: 3px strokes 7px apart,
/// clipped to the rounded ends.
fn paint_hatch(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let r = h / 2.;
    let inside = |x: f32, y: f32| {
        let cx = x.clamp(r, (w - r).max(r));
        (x - cx).powi(2) + (y - r).powi(2) <= r * r
    };
    let spacing = 7. * std::f32::consts::SQRT_2;
    let mut c = -h;
    while c < w + h {
        // The stroke runs up and to the right: x = c + (h - y).
        let mut run: Option<(f32, f32)> = None;
        let mut flush = |from: (f32, f32), to: (f32, f32)| {
            let mut line = PathBuilder::stroke(px(3.));
            line.move_to(point(
                bounds.origin.x + px(from.0),
                bounds.origin.y + px(from.1),
            ));
            line.line_to(point(
                bounds.origin.x + px(to.0),
                bounds.origin.y + px(to.1),
            ));
            if let Ok(path) = line.build() {
                window.paint_path(path, color);
            }
        };
        let mut y = h;
        while y >= 0. {
            let x = c + (h - y);
            if inside(x, y) {
                if run.is_none() {
                    run = Some((x, y));
                }
            } else if let Some(from) = run.take() {
                flush(from, (x - 1., y + 1.));
            }
            y -= 1.;
        }
        if let Some(from) = run.take() {
            flush(from, (c + h, 0.));
        }
        c += spacing;
    }
}

impl TimeSlotPicker {
    fn part(&self, name: String) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), name.into())
    }

    fn render_confirmed(&self, day: &SlotDay, start: u32, cx: &App) -> isonomic_ui::AnyElement {
        let quiet = cx.theme().muted_foreground;
        let success = cx.theme().success;
        let zone = self.zones.get(self.zone).cloned();
        let offset = zone.as_ref().map_or(0, |z| z.offset);
        let time = zoned_span(start, self.length, offset, self.twelve_hour);
        let on_back = self.on_back.clone();
        let mono = cx.theme().mono_font_family.clone();
        shell(cx)
            .id(self.id.clone())
            .max_w(px(448.))
            .role(Role::Group)
            .aria_label(format!("Meeting time: confirmed {} {time}", day.long))
            .child(
                panel(cx)
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(36.))
                            .rounded(px(16.))
                            .bg(success.opacity(0.15))
                            .text_color(success)
                            .child(Icon::new(CatalogIcon::EventSchedule).size(px(16.))),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .line_height(px(22.))
                                    .font_medium()
                                    .child(day.long.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.))
                                    .line_height(px(20.))
                                    .font_family(mono)
                                    .text_color(quiet)
                                    .child(format!(
                                        "{time} \u{b7} {}",
                                        zone.as_ref().map(|z| z.name.clone()).unwrap_or_default()
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_none()
                            .gap_1()
                            .h(px(24.))
                            .px(px(10.))
                            .rounded_full()
                            .bg(success.opacity(0.12))
                            .text_color(success)
                            .text_label_small()
                            .child(Icon::new(CatalogIcon::CheckmarkFilled).size(px(12.)))
                            .child("Invite sent"),
                    ),
            )
            .child(
                h_flex().justify_end().pt(px(6.)).child(
                    Button::new(self.part("pick-another".into()))
                        .ghost()
                        .h(px(32.))
                        .px(px(14.))
                        .rounded_full()
                        .label("Pick another time")
                        .on_click(move |_, window, cx| {
                            if let Some(on_back) = &on_back {
                                on_back(window, cx);
                            }
                        }),
                ),
            )
            .refine_style(&self.style)
            .into_any_element()
    }

    fn render_panel(self, window: &mut Window, cx: &mut App) -> isonomic_ui::AnyElement {
        let slots = day_slots(self.first, self.last, self.step);
        let picked_day = self
            .day
            .as_ref()
            .and_then(|id| self.days.iter().find(|d| &d.id == id))
            .cloned();
        let picked = picked_day.zip(self.picked);
        if self.confirmed
            && let Some((day, start)) = &picked
        {
            return self.render_confirmed(day, *start, cx);
        }
        let zone = self.zones.get(self.zone).cloned();
        let offset = zone.as_ref().map_or(0, |z| z.offset);
        let (twelve, length) = (self.twelve_hour, self.length);
        let words = move |start: u32| zoned_span(start, length, offset, twelve);
        let week: Vec<SlotDay> = self.days.iter().take(5).cloned().collect();
        let lengths: Vec<usize> = week.iter().map(|_| slots.len()).collect();

        // One focus handle per slot; the picked slot, or the first free one,
        // is the grid's Tab stop and the arrows move from there.
        let handles: Vec<Vec<FocusHandle>> = week
            .iter()
            .enumerate()
            .map(|(col, _)| {
                (0..slots.len())
                    .map(|row| {
                        window
                            .use_keyed_state(self.part(format!("cell-{col}-{row}")), cx, |_, cx| {
                                cx.focus_handle()
                            })
                            .read(cx)
                            .clone()
                    })
                    .collect()
            })
            .collect();
        let entry = picked
            .as_ref()
            .and_then(|(day, start)| {
                let col = week.iter().position(|d| d.id == day.id)?;
                Some((col, slots.iter().position(|s| s == start)?))
            })
            .unwrap_or((0, 0));

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let brand = theme.table_active_border;
        let ring = theme.ring;
        let mono = theme.mono_font_family.clone();
        let hatch = quiet.alpha(0.2);

        let mut columns = Vec::new();
        for (col, day) in week.iter().enumerate() {
            let mut pills = Vec::new();
            for (row, start) in slots.iter().copied().enumerate() {
                let busy = day.booked.contains(&start);
                let suggested = day.suggested.contains(&start);
                let here = picked
                    .as_ref()
                    .is_some_and(|(d, s)| d.id == day.id && *s == start);
                let (fade, listener) = look::tracked_hover(
                    self.part(format!("slot-hover-{col}-{row}")),
                    !busy,
                    window,
                    cx,
                );
                let pick = self.on_pick.clone();
                let on_day = self.on_day.clone();
                let day_id = day.id.clone();
                let handle = handles[col][row].clone();
                let rest = ink.opacity(0.06);
                pills.push(
                    div()
                        .id(self.part(format!("slot-{}-{start}", day.id)))
                        .track_focus(&handle.tab_stop((col, row) == entry))
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(36.))
                        .px_2()
                        .rounded_full()
                        .font_family(mono.clone())
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .map(|this| {
                            if busy {
                                this.text_color(quiet.opacity(0.6)).line_through().child(
                                    canvas(
                                        |_, _, _| {},
                                        move |bounds, _, window, _| {
                                            paint_hatch(bounds, hatch, window)
                                        },
                                    )
                                    .absolute()
                                    .inset_0(),
                                )
                            } else if here {
                                this.bg(brand).text_color(white())
                            } else {
                                this.bg(look::mix(rest, ink.opacity(0.1), fade))
                            }
                        })
                        .focus_visible(move |s| s.border_2().border_color(ring))
                        .pressable(!busy)
                        .on_hover(listener)
                        .role(Role::Button)
                        .aria_label(slot_words(&day.long, &words(start), busy, suggested, here))
                        .on_click(move |_, window, cx| {
                            if busy {
                                return;
                            }
                            if let Some(on_day) = &on_day {
                                on_day(&day_id, window, cx);
                            }
                            if let Some(pick) = &pick {
                                pick(start, window, cx);
                            }
                        })
                        .child(
                            div()
                                .truncate()
                                .child(write_time(zone_shift(start, offset).0, twelve)),
                        )
                        .when(suggested && !busy, |this| {
                            this.child(
                                div()
                                    .absolute()
                                    .top(px(4.))
                                    .right(px(4.))
                                    .text_color(if here { white() } else { brand })
                                    .child(Icon::new(CatalogIcon::Sparkles).size(px(10.))),
                            )
                        }),
                );
            }
            columns.push(
                v_flex()
                    .id(self.part(format!("day-{}", day.id)))
                    .flex_1()
                    .min_w_0()
                    .gap(px(6.))
                    .role(Role::Group)
                    .aria_label(day.long.clone())
                    .child(
                        v_flex()
                            .items_center()
                            .pb_1()
                            .text_caption()
                            .text_color(quiet)
                            .child(
                                div()
                                    .font_medium()
                                    .text_color(ink)
                                    .child(day.weekday.clone()),
                            )
                            .child(day.date.clone()),
                    )
                    .children(pills),
            );
        }

        let key_handles = handles;
        let grid = h_flex()
            .id(self.part("grid".into()))
            .items_start()
            .gap_2()
            .role(Role::Group)
            .aria_label("Available times")
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let Some(at) = key_handles.iter().enumerate().find_map(|(col, rows)| {
                    rows.iter()
                        .position(|h| h.is_focused(window))
                        .map(|row| (col, row))
                }) else {
                    return;
                };
                let Some((col, row)) = grid_step(at, event.keystroke.key.as_str(), &lengths) else {
                    return;
                };
                window.focus(&key_handles[col][row], cx);
                cx.stop_propagation();
            })
            .children(columns);

        let legend = h_flex()
            .mt_3()
            .px_1()
            .gap_3()
            .text_size(px(11.))
            .line_height(px(16.))
            .text_color(quiet)
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_color(brand)
                            .child(Icon::new(CatalogIcon::Sparkles).size(px(12.))),
                    )
                    .child("Suggested"),
            )
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(
                        div().w(px(12.)).h(px(8.)).rounded(px(2.)).child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| paint_hatch(bounds, hatch, window),
                            )
                            .size_full(),
                        ),
                    )
                    .child("Busy"),
            );

        // Two zones are the host's and the guest's: a switch flips between
        // them. More get a menu.
        let aside: Option<isonomic_ui::AnyElement> = match self.zones.len() {
            0 | 1 => None,
            2 => {
                let on_zone = self.on_zone.clone();
                Some(
                    h_flex()
                        .gap_2()
                        .child(
                            Switch::new(self.part("their-time".into()))
                                .checked(self.zone == 1)
                                .accessibility_label(format!("Their time, {}", self.zones[1].name))
                                .on_click(move |on, window, cx| {
                                    if let Some(on_zone) = &on_zone {
                                        on_zone(usize::from(*on), window, cx);
                                    }
                                }),
                        )
                        .child(div().text_body().text_color(quiet).child("Their time"))
                        .into_any_element(),
                )
            }
            _ => {
                let zones = self.zones.clone();
                let current = self.zone;
                let on_zone = self.on_zone.clone();
                Some(
                    Button::new(self.part("zone".into()))
                        .ghost()
                        .h(px(32.))
                        .rounded_full()
                        .icon(Icon::new(IconName::Globe))
                        .label(zone.as_ref().map(|z| z.name.clone()).unwrap_or_default())
                        .accessibility_label(format!(
                            "Time zone: {}",
                            zone.as_ref().map(|z| z.name.clone()).unwrap_or_default()
                        ))
                        .dropdown_menu(move |mut menu, _, _| {
                            for (ix, z) in zones.iter().enumerate() {
                                let on_zone = on_zone.clone();
                                menu = menu.item(
                                    PopupMenuItem::new(format!(
                                        "{}  \u{b7}  {}",
                                        z.name,
                                        offset_words(z.offset)
                                    ))
                                    .checked(ix == current)
                                    .on_click(
                                        move |_, window, cx| {
                                            if let Some(on_zone) = &on_zone {
                                                on_zone(ix, window, cx);
                                            }
                                        },
                                    ),
                                );
                            }
                            menu.min_w(px(200.))
                        })
                        .into_any_element(),
                )
            }
        };

        let open = picked.is_some();
        let height = transition(
            self.part("bar".into()),
            if open { 1.0_f32 } else { 0. },
            over(if open { 220 } else { 140 }, ease_out()),
            window,
            cx,
        );
        let bar = (height > 0.)
            .then(|| picked.clone())
            .flatten()
            .map(|(day, start)| {
                let on_confirm = self.on_confirm.clone();
                let day_id = day.id.clone();
                MotionReveal::new(
                    self.part("bar-reveal".into()),
                    height,
                    h_flex()
                        .w_full()
                        .justify_between()
                        .gap_3()
                        .pl_3()
                        .pr(px(1.))
                        .pt(px(6.))
                        .pb(px(1.))
                        .child(
                            h_flex()
                                .min_w_0()
                                .gap_1()
                                .text_body()
                                .child(div().font_medium().child(day.long))
                                .child(
                                    div()
                                        .truncate()
                                        .font_family(cx.theme().mono_font_family.clone())
                                        .text_color(quiet)
                                        .child(words(start)),
                                ),
                        )
                        .child(
                            Button::new(self.part("confirm-button".into()))
                                .primary()
                                .h(px(32.))
                                .px(px(14.))
                                .rounded_full()
                                .label("Confirm")
                                .on_click(move |_, window, cx| {
                                    if let Some(on_confirm) = &on_confirm {
                                        on_confirm(&day_id, start, window, cx);
                                    }
                                }),
                        )
                        .into_any_element(),
                )
            });

        let status = picked
            .as_ref()
            .map(|(day, start)| format!("Selected {} {}", day.long, words(*start)))
            .unwrap_or_default();
        shell(cx)
            .id(self.id.clone())
            .max_w(px(576.))
            .role(Role::Group)
            .aria_label(self.label.clone())
            .child(shell_header(
                Some(Icon::new(CatalogIcon::Calendar)),
                self.label.clone(),
                Some(
                    format!(
                        "Times in {}",
                        zone.as_ref()
                            .map(|z| z.name.clone())
                            .unwrap_or_else(|| "your time zone".into())
                    )
                    .into_any_element(),
                ),
                aside,
                cx,
            ))
            .child(panel(cx).p_3().text_color(ink).child(grid).child(legend))
            .children(bar)
            .child(
                div()
                    .id(self.part("status".into()))
                    .absolute()
                    .size_0()
                    .overflow_hidden()
                    .role(Role::Status)
                    .aria_label(status),
            )
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl RenderOnce for TimeSlotPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.days.is_empty() {
            return self.render_panel(window, cx);
        }
        let quiet = cx.theme().muted_foreground;
        let twelve = self.twelve_hour;
        let length = self.length;
        let write = move |start: u32| match length {
            Some(len) => write_span(start, len, twelve),
            None => write_time(start, twelve),
        };
        let shown = self
            .picked
            .map(write)
            .unwrap_or_else(|| "Pick a time".into());
        let slots = day_slots(self.first, self.last, self.step);
        let booked = self.booked.clone();
        let picked = self.picked;
        let pick = self.on_pick.clone();

        Button::new(self.id.clone())
            .outline()
            .refine_style(&self.style)
            .child(
                h_flex()
                    .gap_2()
                    .child(Icon::new(IconName::Time).xsmall().text_color(quiet))
                    .child(div().min_w(px(110.)).child(shown.clone())),
            )
            .accessibility_label(format!(
                "{}: {}",
                self.label,
                if picked.is_some() {
                    shown.as_str()
                } else {
                    "none picked"
                }
            ))
            .dropdown_menu(move |mut menu, _, _| {
                for start in &slots {
                    let start = *start;
                    let taken = booked.contains(&start);
                    let pick = pick.clone();
                    let text = if taken {
                        format!("{}  \u{b7}  booked", write(start))
                    } else {
                        write(start)
                    };
                    menu = menu.item(
                        PopupMenuItem::new(text)
                            .checked(picked == Some(start))
                            .disabled(taken)
                            .on_click(move |_, window, cx| {
                                if let Some(pick) = &pick {
                                    pick(start, window, cx);
                                }
                            }),
                    );
                }
                menu.min_w(px(200.)).max_h(px(280.)).scrollable(true)
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_and_times_are_written_plainly() {
        assert_eq!(day_slots(540, 600, 30), [540, 570, 600]);
        assert_eq!(day_slots(1410, 1500, 30), [1410]);
        assert_eq!(write_time(0, true), "12:00 am");
        assert_eq!(write_time(570, true), "9:30 am");
        assert_eq!(write_time(780, true), "1:00 pm");
        assert_eq!(write_time(570, false), "09:30");
        assert_eq!(write_span(570, 30, true), "9:30 \u{2013} 10:00 am");
        assert_eq!(write_span(690, 60, true), "11:30 am \u{2013} 12:30 pm");
        assert_eq!(write_span(570, 30, false), "09:30 \u{2013} 10:00");
    }

    #[test]
    fn free_slots_leave_out_the_booked() {
        let slots = day_slots(540, 660, 30);
        assert_eq!(free_slots(&slots, &[570, 630]), [540, 600, 660]);
        assert!(free_slots(&slots, &slots).is_empty());
    }

    #[test]
    fn zones_move_times_across_midnight() {
        assert_eq!(zone_shift(540, 330), (870, 0));
        assert_eq!(zone_shift(1380, 120), (60, 1));
        assert_eq!(zone_shift(60, -480), (1020, -1));
        assert_eq!(zoned_span(570, Some(30), 0, true), "9:30 \u{2013} 10:00 am");
        assert_eq!(
            zoned_span(570, Some(30), -660, true),
            "10:30 \u{2013} 11:00 pm, the day before"
        );
        assert_eq!(zoned_span(1380, None, 120, false), "01:00, the next day");
        assert_eq!(offset_words(0), "same time");
        assert_eq!(offset_words(330), "+5:30");
        assert_eq!(offset_words(-480), "-8h");
    }

    #[test]
    fn arrows_walk_the_week_grid() {
        let lengths = [4, 4, 0, 4];
        assert_eq!(grid_step((0, 0), "up", &lengths), Some((0, 0)));
        assert_eq!(grid_step((0, 3), "down", &lengths), Some((0, 3)));
        assert_eq!(grid_step((0, 1), "down", &lengths), Some((0, 2)));
        assert_eq!(
            grid_step((1, 2), "right", &lengths),
            Some((3, 2)),
            "skips an empty day"
        );
        assert_eq!(grid_step((3, 2), "right", &lengths), Some((3, 2)));
        assert_eq!(grid_step((1, 2), "left", &lengths), Some((0, 2)));
        assert_eq!(grid_step((1, 2), "enter", &lengths), None);
    }

    #[test]
    fn slots_say_their_state() {
        assert_eq!(
            slot_words("Tuesday 18 November", "9:30 am", false, true, true),
            "Tuesday 18 November 9:30 am, suggested, selected"
        );
        assert_eq!(
            slot_words("Mon", "9:00 am", true, true, false),
            "Mon 9:00 am, busy"
        );
    }
}
