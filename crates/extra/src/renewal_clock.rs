// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Renewal clock: the next twelve months as a dial, one ring per contract.
//!
//! Today sits at the top and the months run clockwise from it. Every ring
//! starts at today and sweeps to its contract's renewal, the soonest on the
//! outside: the term left, then the notice window hatched before the end
//! (once it opens it is too late to give notice), then a cross line at the
//! renewal. A faint wedge with a dotted edge marks the renewal window, the
//! days counted as up for renewal. Pick a contract on the dial, in the list
//! beside it, or with the arrow keys to read its dates and how many days are
//! left.

use std::{cell::Cell, f32::consts::TAU, rc::Rc};

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::{Presence, PressableExt as _, TestSupportExt as _, Transition, transition};
use isonomic_ui::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _, TextRole as _, h_flex, look, tag::Tag,
    v_flex,
};
use isonomic_ui::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement as _, PathBuilder, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder as _, px, relative,
};

use crate::common::{ease_out, over, panel, shell, shell_header};

/// The dial is laid out on a 320 box, month labels included, and scaled to
/// its width.
const BOX: f32 = 320.;
const PAD: f32 = 0.;
const CENTRE: f32 = 160.;
/// Where the month labels sit, the outermost ring, and the innermost a ring
/// may reach.
const LABELS: f32 = 151.;
const OUTER: f32 = 127.;
const INNER: f32 = 58.;
/// The most room between rings, and the widest a ring is drawn.
const STEP: f32 = 15.;
const WIDE: f32 = 8.;
/// How much a ring fades while another is picked.
const DIMMED: f32 = 0.32;
/// A contract renewing within this many days draws its term darker.
const RENEWAL_WINDOW_DAYS: i64 = 90;
/// A notice deadline this close reads as a warning.
pub const SOON_DAYS: i64 = 30;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A day on the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CalendarDate {
    /// Year, such as 2026.
    pub year: i32,
    /// Month, 1 to 12.
    pub month: u32,
    /// Day of the month, 1 to 31.
    pub day: u32,
}

impl CalendarDate {
    /// A date. The month and day are kept in range.
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            day: day.clamp(1, 31),
        }
    }

    /// Days since 1 January 1970.
    pub fn days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let of_era = year - era * 400;
        let month = i64::from(self.month);
        let of_year =
            (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let of_cycle = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
        era * 146_097 + of_cycle - 719_468
    }

    /// The date `days` after 1 January 1970.
    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let of_era = z - era * 146_097;
        let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let mp = (5 * of_year + 2) / 153;
        let day = (of_year - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (year_of_era + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// The date `days` later (or earlier, when negative).
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.days() + days)
    }

    /// The first day of the month `months` after this date's month.
    pub fn month_start(self, months: i32) -> Self {
        let index = self.year * 12 + self.month as i32 - 1 + months;
        Self::new(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1)
    }

    /// The same day `months` later, or the month's last day when it is
    /// shorter.
    pub fn add_months(self, months: i32) -> Self {
        let first = self.month_start(months);
        let last = first.month_start(1).add_days(-1).day;
        Self::new(first.year, first.month, self.day.min(last))
    }

    /// Written out, such as "14 Mar 2027".
    pub fn label(self) -> String {
        format!(
            "{} {} {}",
            self.day,
            MONTHS[self.month as usize - 1],
            self.year
        )
    }

    /// Written without the year, such as "14 Mar".
    pub fn short(self) -> String {
        format!("{} {}", self.day, MONTHS[self.month as usize - 1])
    }
}

/// One contract on the clock.
#[derive(Debug, Clone, PartialEq)]
pub struct Contract {
    /// Stable id, reported back when picked.
    pub id: SharedString,
    /// What the reader calls it.
    pub name: SharedString,
    /// When the current term began.
    pub start: CalendarDate,
    /// When it renews.
    pub renews: CalendarDate,
    /// How many days' notice it needs before renewal.
    pub notice_days: i64,
    /// A short extra line, such as its price.
    pub note: Option<SharedString>,
}

impl Contract {
    /// A contract with its current term. Thirty days' notice by default.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        start: CalendarDate,
        renews: CalendarDate,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            start,
            renews,
            notice_days: 30,
            note: None,
        }
    }

    /// How many days' notice it needs.
    pub fn notice_days(mut self, days: i64) -> Self {
        self.notice_days = days.max(0);
        self
    }

    /// A short extra line, such as its price.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The last day to give notice.
    pub fn deadline(&self) -> CalendarDate {
        self.renews.add_days(-self.notice_days)
    }
}

/// Where a contract stands today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenewalStatus {
    /// Notice can still be given, with this many days left.
    Open(i64),
    /// Notice can still be given, but the deadline is near.
    Soon(i64),
    /// Too late to give notice; it renews in this many days.
    Locked(i64),
    /// The renewal date has passed.
    Renewed,
}

impl RenewalStatus {
    /// A short pill label.
    pub fn pill(self) -> String {
        match self {
            RenewalStatus::Open(days) | RenewalStatus::Soon(days) => {
                format!("Notice in {}", day_count(days))
            }
            RenewalStatus::Locked(days) => format!("Renews in {}", day_count(days)),
            RenewalStatus::Renewed => "Renewed".into(),
        }
    }
}

/// Where a contract stands on `today`.
pub fn status(contract: &Contract, today: CalendarDate) -> RenewalStatus {
    let to_deadline = contract.deadline().days() - today.days();
    let to_renewal = contract.renews.days() - today.days();
    if to_renewal <= 0 {
        RenewalStatus::Renewed
    } else if to_deadline < 0 {
        RenewalStatus::Locked(to_renewal)
    } else if to_deadline <= SOON_DAYS {
        RenewalStatus::Soon(to_deadline)
    } else {
        RenewalStatus::Open(to_deadline)
    }
}

/// "1 day", "12 days".
pub fn day_count(days: i64) -> String {
    if days.abs() == 1 {
        format!("{days} day")
    } else {
        format!("{days} days")
    }
}

/// How far round the dial a date sits: 0 at the window's start, 1 at its end.
pub fn turn_of(date: CalendarDate, from: CalendarDate, to: CalendarDate) -> f32 {
    let span = (to.days() - from.days()).max(1) as f32;
    (date.days() - from.days()) as f32 / span
}

/// Months from `from` to `to`, the part month as a share of that month.
pub fn months_between(from: CalendarDate, to: CalendarDate) -> f32 {
    let mut whole = (to.year - from.year) * 12 + to.month as i32 - from.month as i32;
    if from.add_months(whole) > to {
        whole -= 1;
    }
    let start = from.add_months(whole).days();
    let next = from.add_months(whole + 1).days();
    whole as f32 + (to.days() - start) as f32 / (next - start).max(1) as f32
}

/// How far round a dial of `months` that starts today a date sits: 0 at
/// today, at the top, running clockwise to just short of a full turn.
pub fn dial_turn(date: CalendarDate, today: CalendarDate, months: u32) -> f32 {
    (months_between(today, date) / months.max(1) as f32).clamp(0., 0.99997)
}

/// The part of `from`..`to` that falls inside the window, as turns.
pub fn clip_arc(
    from: CalendarDate,
    to: CalendarDate,
    window: (CalendarDate, CalendarDate),
) -> Option<(f32, f32)> {
    let start = turn_of(from, window.0, window.1).max(0.);
    let end = turn_of(to, window.0, window.1).min(1.);
    (end > start).then_some((start, end))
}

/// The radius of ring `ix` of `count`, and the width of its arcs.
pub fn ring_radius(ix: usize, count: usize) -> (f32, f32) {
    let gap = ring_step(count);
    (OUTER - gap * ix as f32, (gap * 0.56).min(WIDE))
}

/// The room between rings: up to 15, tighter when many must fit.
pub fn ring_step(count: usize) -> f32 {
    if count > 1 {
        ((OUTER - INNER) / (count - 1) as f32).min(STEP)
    } else {
        STEP
    }
}

/// The ring under a distance from the middle of the dial, if any.
pub fn ring_at(distance: f32, count: usize) -> Option<usize> {
    (0..count).find(|ix| {
        let (radius, _) = ring_radius(*ix, count);
        let gap = ring_step(count);
        (distance - radius).abs() <= gap / 2.
    })
}

/// A point `turn` of the way round (0 at the top, clockwise), `radius` from
/// the middle of the 300 dial.
pub fn dial_point(turn: f32, radius: f32) -> (f32, f32) {
    let angle = turn * TAU - TAU / 4.;
    (CENTRE + radius * angle.cos(), CENTRE + radius * angle.sin())
}

/// A contract's dates and days left, in words.
pub fn spoken(contract: &Contract, today: CalendarDate) -> String {
    let to_renewal = contract.renews.days() - today.days();
    let notice = match status(contract, today) {
        RenewalStatus::Open(days) | RenewalStatus::Soon(days) => format!(
            "give notice by {}, {} left",
            contract.deadline().label(),
            day_count(days)
        ),
        RenewalStatus::Locked(_) => {
            format!("notice deadline {} has passed", contract.deadline().label())
        }
        RenewalStatus::Renewed => "already renewed".into(),
    };
    format!(
        "{}: renews {}, in {}; {notice}",
        contract.name,
        contract.renews.label(),
        day_count(to_renewal.max(0))
    )
}

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Twelve months as a dial with one ring per contract.
#[derive(IntoElement)]
pub struct RenewalClock {
    id: ElementId,
    style: StyleRefinement,
    title: SharedString,
    subtitle: Option<SharedString>,
    today: CalendarDate,
    contracts: Vec<Contract>,
    window_days: i64,
    max_rings: usize,
    on_select: Option<SelectHandler>,
}

impl RenewalClock {
    /// Create a clock for the twelve months from `today`. Every ring starts
    /// at today, at the top, and sweeps clockwise to its renewal; the
    /// soonest renewal is the outermost ring. Contracts that renew later
    /// than twelve months out, or have renewed, are left off the dial.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        today: CalendarDate,
        contracts: Vec<Contract>,
    ) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: title.into(),
            subtitle: None,
            today,
            contracts,
            window_days: RENEWAL_WINDOW_DAYS,
            max_rings: 6,
            on_select: None,
        }
    }

    /// How many days ahead count as up for renewal: the header pill, the
    /// wedge behind the rings and its dotted edge. 90 by default.
    pub fn window_days(mut self, days: i64) -> Self {
        self.window_days = days.max(0);
        self
    }

    /// The most rings drawn; the soonest renewals are kept. 6 by default.
    pub fn max_rings(mut self, rings: usize) -> Self {
        self.max_rings = rings.max(1);
        self
    }

    /// A quieter line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Run with a contract's id when it is picked.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for RenewalClock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn status_tag(status: RenewalStatus) -> Tag {
    match status {
        RenewalStatus::Open(_) => Tag::success(),
        RenewalStatus::Soon(_) => Tag::warning(),
        RenewalStatus::Locked(_) => Tag::danger(),
        RenewalStatus::Renewed => Tag::secondary(),
    }
}

impl RenderOnce for RenewalClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let part = |name: String| ElementId::NamedChild(self.id.clone().into(), name.into());
        let today = self.today;
        let horizon = today.add_months(12);
        let window_days = self.window_days;

        // The rings: contracts renewing within the twelve months, soonest
        // outermost.
        let mut ahead: Vec<usize> = (0..self.contracts.len())
            .filter(|ix| {
                let renews = self.contracts[*ix].renews;
                renews > today && renews <= horizon
            })
            .collect();
        ahead.sort_by(|a, b| {
            let (a, b) = (&self.contracts[*a], &self.contracts[*b]);
            a.renews.cmp(&b.renews).then_with(|| a.name.cmp(&b.name))
        });
        let total = ahead.len();
        let shown: Vec<usize> = ahead.into_iter().take(self.max_rings).collect();
        let count = shown.len();
        let in_window = (0..self.contracts.len())
            .filter(|ix| {
                let days = self.contracts[*ix].renews.days() - today.days();
                days > 0 && days <= window_days
            })
            .count();

        let active = window.use_keyed_state(part("active".into()), cx, |_, _| None::<usize>);
        let picked = (*active.read(cx)).filter(|ix| *ix < count);
        let dial_bounds = window
            .use_keyed_state(part("bounds".into()), cx, |_, _| {
                Rc::new(Cell::new(Bounds::default()))
            })
            .read(cx)
            .clone();
        let focus = window
            .use_keyed_state(part("focus".into()), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let focused = focus.is_focused(window);

        // What to draw on each ring, as turns from today.
        struct Ring {
            renews: f32,
            notice: Option<f32>,
            soon: bool,
            notice_color: Hsla,
        }
        let theme = cx.theme();
        let (warning, danger) = (theme.warning, theme.danger);
        let rings: Vec<Ring> = shown
            .iter()
            .map(|ix| {
                let contract = &self.contracts[*ix];
                let deadline = contract.deadline();
                Ring {
                    renews: dial_turn(contract.renews, today, 12),
                    notice: (contract.notice_days > 0)
                        .then(|| dial_turn(deadline.max(today), today, 12)),
                    soon: contract.renews.days() - today.days() <= window_days,
                    notice_color: match status(contract, today) {
                        RenewalStatus::Locked(_) => danger,
                        _ => warning,
                    },
                }
            })
            .collect();
        let window_turn = dial_turn(today.add_days(window_days), today, 12);

        // The rings sweep in from today, one after another, then their
        // notice windows and renewal marks fade in.
        let sweep = |ix: usize| {
            let delay = 80. * ix as f32;
            let length = 250. + 350. * rings[ix].renews;
            (delay, length, delay + length * 0.9)
        };
        let intro = (0..count)
            .map(|ix| {
                let (_, _, landed) = sweep(ix);
                landed + 200.
            })
            .fold(1., f32::max);
        let elapsed = if cx.reduce_motion() {
            f32::INFINITY
        } else {
            Presence::new(part("appear".into()), true)
                .transition(
                    Transition::new(std::time::Duration::from_millis(intro as u64))
                        .ease(|time| time),
                )
                .sample(window, cx)
                .progress
                * intro
        };
        let swept: Vec<(f32, f32)> = (0..count)
            .map(|ix| {
                let (delay, length, landed) = sweep(ix);
                let reach = ease_out().sample(((elapsed - delay) / length).clamp(0., 1.));
                let after = ((elapsed - landed) / 200.).clamp(0., 1.);
                (reach, after)
            })
            .collect();
        let dims: Vec<f32> = (0..count)
            .map(|ix| {
                transition(
                    part(format!("ring-dim-{ix}")),
                    if picked.is_some_and(|at| at != ix) {
                        1.
                    } else {
                        0.
                    },
                    over(150, ease_out()),
                    window,
                    cx,
                )
            })
            .collect();

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let brand = theme.table_active_border;
        let inset = theme.background;
        let ring_color = theme.ring;
        let border = theme.border;
        let mono = theme.mono_font_family.clone();
        let wash = look::ink::wash_strong(cx);

        let seen = dial_bounds.clone();
        let paint_rings: Vec<(f32, Option<f32>, bool, Hsla)> = rings
            .iter()
            .map(|ring| (ring.renews, ring.notice, ring.soon, ring.notice_color))
            .collect();
        let paint_dims = dims.clone();
        let paint_swept = swept.clone();
        let dial = canvas(
            move |bounds, _, _| seen.set(bounds),
            move |bounds, _, window, _| {
                let scale = f32::from(bounds.size.width) / BOX;
                let at = |(x, y): (f32, f32)| {
                    point(
                        bounds.left() + px((PAD + x) * scale),
                        bounds.top() + px((PAD + y) * scale),
                    )
                };
                let arc = |window: &mut Window,
                           from: f32,
                           to: f32,
                           radius: f32,
                           wide: f32,
                           color: Hsla| {
                    let steps = ((to - from) * 180.).ceil().max(1.) as usize;
                    let mut path = PathBuilder::stroke(px(wide * scale));
                    path.move_to(at(dial_point(from, radius)));
                    for step in 1..=steps {
                        let turn = from + (to - from) * step as f32 / steps as f32;
                        path.line_to(at(dial_point(turn, radius)));
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                };
                let dot = |window: &mut Window, centre: (f32, f32), r: f32, color: Hsla| {
                    let ring: Vec<_> = (0..14)
                        .map(|step| {
                            let angle = step as f32 / 14. * TAU;
                            at((centre.0 + r * angle.cos(), centre.1 + r * angle.sin()))
                        })
                        .collect();
                    let mut path = PathBuilder::fill();
                    path.add_polygon(&ring, true);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                };

                let step = ring_step(count);
                let innermost = ring_radius(count.saturating_sub(1), count).0;
                let (near, far) = (innermost - step / 2., OUTER + step / 2.);

                // The renewal window: a faint wedge from today behind the rings.
                if count > 0 && window_turn > 0. {
                    let steps = (window_turn * 180.).ceil().max(2.) as usize;
                    let mut wedge: Vec<_> = (0..=steps)
                        .map(|k| at(dial_point(window_turn * k as f32 / steps as f32, far)))
                        .collect();
                    wedge.extend(
                        (0..=steps)
                            .rev()
                            .map(|k| at(dial_point(window_turn * k as f32 / steps as f32, near))),
                    );
                    let mut path = PathBuilder::fill();
                    path.add_polygon(&wedge, true);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, ink.opacity(0.03));
                    }
                }

                // A dot between each two month labels.
                for month in 0..12 {
                    let turn = (month as f32 + 0.5) / 12.;
                    dot(window, dial_point(turn, LABELS), 1.1, ink.opacity(0.25));
                }

                for (ix, (renews, notice, soon, notice_color)) in paint_rings.iter().enumerate() {
                    let (radius, wide) = ring_radius(ix, count);
                    let on = picked == Some(ix);
                    let dim = 1. - (1. - DIMMED) * paint_dims[ix];
                    let (reach, after) = paint_swept[ix];
                    let track = if on {
                        brand.opacity(0.15)
                    } else {
                        ink.opacity(0.06)
                    };
                    arc(window, 0., 1., radius, wide, track.opacity(track.a * dim));
                    // The term, from today up to the notice window.
                    let term_to = notice.unwrap_or(*renews) * reach;
                    let term = if on {
                        brand
                    } else if *soon {
                        ink.opacity(0.55)
                    } else {
                        ink.opacity(0.3)
                    };
                    if term_to > 0.0006 {
                        arc(window, 0., term_to, radius, wide, term.opacity(term.a * dim));
                    }
                    if let Some(from) = notice.filter(|from| renews - from > 0.0008) {
                        let shown = dim * after;
                        let to = *renews;
                        arc(window, from, to, radius, wide, notice_color.opacity(0.2 * shown));
                        // Hatching: dashes 1.3 long every 3 along the window.
                        let period = 3. / (TAU * radius);
                        let mut start = from;
                        while start < to {
                            let end = (start + period * 1.3 / 3.).min(to);
                            arc(window, start, end, radius, wide, notice_color.opacity(shown));
                            start += period;
                        }
                    }
                    // The renewal: a short cross line through the ring.
                    let mut mark = PathBuilder::stroke(px(1.5 * scale));
                    mark.move_to(at(dial_point(*renews, radius - wide / 2. - 2.5)));
                    mark.line_to(at(dial_point(*renews, radius + wide / 2. + 2.5)));
                    if let Ok(mark) = mark.build() {
                        let color = if on { brand } else { ink.opacity(0.8) };
                        window.paint_path(mark, color.opacity(color.a * dim * after));
                    }
                }

                if count > 0 {
                    // The window's edge, dotted.
                    let mut r = near;
                    while r <= far + 4. {
                        dot(window, dial_point(window_turn, r), 0.75, ink.opacity(0.45));
                        r += 3.5;
                    }
                    // Today, where every ring starts.
                    let mut needle = PathBuilder::stroke(px(1.5 * scale));
                    needle.move_to(at(dial_point(0., near + 2.)));
                    needle.line_to(at(dial_point(0., OUTER + 10.)));
                    if let Ok(needle) = needle.build() {
                        window.paint_path(needle, brand);
                    }
                    dot(window, dial_point(0., OUTER + 10.), 2.75, brand);
                }
            },
        )
        .w_full()
        .aspect_ratio(1.);

        let anchor = |x: f32, y: f32| {
            div()
                .absolute()
                .left(relative((PAD + x) / BOX))
                .top(relative((PAD + y) / BOX))
                .size_0()
                .flex()
                .items_center()
        };
        let active_month = picked.map(|ix| {
            (months_between(today, self.contracts[shown[ix]].renews).round() as i32).rem_euclid(12)
        });
        let month_labels = (0..12).map(|month| {
            let date = today.add_months(month);
            let (x, y) = dial_point(month as f32 / 12., LABELS);
            anchor(x, y).justify_center().child(
                div()
                    .flex_none()
                    .font_family(mono.clone())
                    .text_size(px(10.))
                    .line_height(px(12.))
                    .text_color(if active_month == Some(month) {
                        ink
                    } else {
                        quiet
                    })
                    .child(&MONTHS[date.month as usize - 1][..1]),
            )
        });
        let today_label = (count > 0).then(|| {
            anchor(CENTRE + 7., CENTRE - OUTER - 10.).child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_size(px(9.5))
                    .line_height(px(12.))
                    .font_medium()
                    .text_color(brand)
                    .child("Today"),
            )
        });
        let ring_names = shown.iter().enumerate().map(|(ix, contract_ix)| {
            let (radius, _) = ring_radius(ix, count);
            let name = &self.contracts[*contract_ix].name;
            let short: String = if name.chars().count() > 13 {
                name.chars().take(12).chain(['…']).collect()
            } else {
                name.to_string()
            };
            let on = picked == Some(ix);
            anchor(CENTRE - 7., CENTRE - radius).justify_end().child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .px(px(2.))
                    .rounded(px(4.))
                    .bg(inset)
                    .text_size(px(10.))
                    .line_height(px(12.))
                    .font_medium()
                    .text_color(if on { brand } else { quiet })
                    .opacity((1. - 0.5 * dims[ix]) * swept[ix].0.clamp(0., 1.).sqrt())
                    .child(short),
            )
        });

        let middle = v_flex()
            .absolute()
            .inset_0()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_size(px(24.))
                    .line_height(px(24.))
                    .font_medium()
                    .child(match picked {
                        Some(ix) => {
                            format!("{}", self.contracts[shown[ix]].renews.days() - today.days())
                        }
                        None => format!("{in_window}"),
                    }),
            )
            .child(
                div()
                    .mt_1()
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .text_color(quiet)
                    .child(match picked {
                        Some(ix) => {
                            let days = self.contracts[shown[ix]].renews.days() - today.days();
                            if days == 1 { "day left" } else { "days left" }.to_string()
                        }
                        None => format!("in {window_days} days"),
                    }),
            );

        let spoken_all = match picked {
            Some(ix) => spoken(&self.contracts[shown[ix]], today),
            None => format!(
                "{}: {} renew in the next 12 months, {in_window} within {window_days} days. Arrow keys pick a contract.",
                self.title, total,
            ),
        };

        let ids: Rc<Vec<SharedString>> = Rc::new(
            shown
                .iter()
                .map(|ix| self.contracts[*ix].id.clone())
                .collect(),
        );
        let pick = |state: &isonomic_ui::Entity<Option<usize>>,
                    next: Option<usize>,
                    ids: &[SharedString],
                    select: &Option<SelectHandler>,
                    window: &mut Window,
                    cx: &mut App| {
            state.update(cx, |state, cx| {
                *state = next;
                cx.notify();
            });
            if let (Some(select), Some(ix)) = (select, next) {
                select(&ids[ix], window, cx);
            }
        };
        let pick = Rc::new(pick);

        let key_state = active.clone();
        let key_select = self.on_select.clone();
        let key_ids = ids.clone();
        let key_pick = pick.clone();
        let click_state = active.clone();
        let click_select = self.on_select.clone();
        let click_ids = ids.clone();
        let click_pick = pick.clone();
        let click_focus = focus.clone();

        let dial_box = div()
            .id(part("dial".into()))
            .test_support()
            .track_focus(&focus)
            .relative()
            .flex_none()
            .w(px(BOX))
            .max_w_full()
            .pressable(count > 0)
            .role(Role::Group)
            .aria_label(spoken_all)
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    window.focus(&click_focus, cx);
                    let bounds = dial_bounds.get();
                    let scale = f32::from(bounds.size.width) / BOX;
                    if scale <= 0. {
                        return;
                    }
                    let x = f32::from(event.position.x - bounds.left()) / scale - PAD - CENTRE;
                    let y = f32::from(event.position.y - bounds.top()) / scale - PAD - CENTRE;
                    let next = ring_at((x * x + y * y).sqrt(), count);
                    if next.is_some() {
                        let next = if *click_state.read(cx) == next {
                            None
                        } else {
                            next
                        };
                        click_pick(&click_state, next, &click_ids, &click_select, window, cx);
                    }
                },
            )
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if count == 0 {
                    return;
                }
                let now = *key_state.read(cx);
                let next = match event.keystroke.key.as_str() {
                    "down" | "right" => Some(now.map_or(0, |at| (at + 1).min(count - 1))),
                    "up" | "left" => Some(now.map_or(0, |at| at.saturating_sub(1))),
                    "home" => Some(0),
                    "end" => Some(count - 1),
                    "escape" => None,
                    _ => return,
                };
                key_pick(&key_state, next, &key_ids, &key_select, window, cx);
                cx.stop_propagation();
            })
            .child(dial)
            .children(month_labels)
            .children(today_label)
            .children(ring_names)
            .child(middle)
            .when(focused, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .border_2()
                        .border_color(ring_color),
                )
            });

        let hovered_state =
            window.use_keyed_state(part("hovered".into()), cx, |_, _| None::<usize>);
        let hovered = *hovered_state.read(cx);
        let fades: Vec<f32> = (0..count)
            .map(|ix| {
                look::hover_fade(
                    part(format!("row-fade-{ix}")),
                    hovered == Some(ix) || picked == Some(ix),
                    window,
                    cx,
                )
            })
            .collect();
        let rows = shown.iter().enumerate().map(|(ix, contract_ix)| {
            let contract = &self.contracts[*contract_ix];
            let hover_state = hovered_state.clone();
            let now = status(contract, today);
            let state = active.clone();
            let select = self.on_select.clone();
            let ids = ids.clone();
            let pick = pick.clone();
            h_flex()
                .id(part(format!("row-{ix}")))
                .test_support()
                .gap_2()
                .px_2()
                .py(px(6.))
                .rounded(px(10.))
                .cursor_pointer()
                .role(Role::Button)
                .aria_label(spoken(contract, today))
                .tab_index(0)
                .bg(wash.opacity(wash.a * fades[ix]))
                .on_hover(move |over, _, cx| {
                    let next = over.then_some(ix);
                    if *over || *hover_state.read(cx) == Some(ix) {
                        hover_state.update(cx, |state, cx| {
                            *state = next;
                            cx.notify();
                        });
                    }
                })
                .focus_visible(move |style| style.border_2().border_color(ring_color))
                .on_click(move |_, window, cx| {
                    let next = if *state.read(cx) == Some(ix) {
                        None
                    } else {
                        Some(ix)
                    };
                    pick(&state, next, &ids, &select, window, cx)
                })
                .child(
                    div()
                        .flex_none()
                        .w(px(18.))
                        .font_family(mono.clone())
                        .text_caption()
                        .text_color(quiet)
                        .child(format!("{}", ix + 1)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().text_label().child(contract.name.clone()))
                        .child(
                            div()
                                .text_caption()
                                .text_color(quiet)
                                .child(format!("Renews {}", contract.renews.short())),
                        ),
                )
                .child(status_tag(now).small().rounded_full().child(now.pill()))
        });
        let empty = (count == 0).then(|| {
            div()
                .py_4()
                .text_body()
                .text_color(quiet)
                .child("Nothing renews in the next twelve months.")
        });

        let detail = picked.map(|ix| {
            let contract = &self.contracts[shown[ix]];
            let now = status(contract, today);
            let to_renewal = (contract.renews.days() - today.days()).max(0);
            let fact = |label: &'static str, value: String| {
                v_flex()
                    .min_w(px(132.))
                    .flex_1()
                    .child(div().text_caption().text_color(quiet).child(label))
                    .child(div().text_label_small().child(value))
            };
            v_flex()
                .id(part("detail".into()))
                .mt_3()
                .pt_3()
                .gap_2()
                .border_t_1()
                .border_color(border)
                .role(Role::Status)
                .aria_label(spoken(contract, today))
                .child(
                    h_flex()
                        .gap_2()
                        .child(div().text_label().child(contract.name.clone()))
                        .when_some(contract.note.clone(), |this, note| {
                            this.child(div().text_caption().text_color(quiet).child(note))
                        }),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap_3()
                        .child(fact(
                            "Term",
                            format!("{} – {}", contract.start.label(), contract.renews.label()),
                        ))
                        .child(fact(
                            "Give notice by",
                            format!(
                                "{} ({} notice)",
                                contract.deadline().label(),
                                day_count(contract.notice_days)
                            ),
                        ))
                        .child(fact(
                            "Days left",
                            match now {
                                RenewalStatus::Open(days) | RenewalStatus::Soon(days) => format!(
                                    "{} to give notice, {} to renewal",
                                    days,
                                    day_count(to_renewal)
                                ),
                                RenewalStatus::Locked(_) => {
                                    format!("Notice closed, {} to renewal", day_count(to_renewal))
                                }
                                RenewalStatus::Renewed => "Renewed".into(),
                            },
                        )),
                )
        });

        let legend = h_flex()
            .mt_3()
            .flex_wrap()
            .justify_center()
            .gap_x_4()
            .gap_y(px(6.))
            .text_caption()
            .text_color(quiet)
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(14.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(ink.opacity(0.55)),
                    )
                    .child("Term"),
            )
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(
                        h_flex()
                            .w(px(14.))
                            .h(px(6.))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(warning.opacity(0.2))
                            .children((0..5).map(|_| {
                                div()
                                    .flex_none()
                                    .w(px(1.3))
                                    .mr(px(1.7))
                                    .h_full()
                                    .bg(warning)
                            })),
                    )
                    .child("Notice"),
            )
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(
                        h_flex()
                            .w(px(14.))
                            .h(px(6.))
                            .items_center()
                            .gap(px(2.))
                            .children((0..4).map(|_| {
                                div()
                                    .flex_none()
                                    .size(px(1.5))
                                    .rounded_full()
                                    .bg(ink.opacity(0.6))
                            })),
                    )
                    .child(format!("{window_days} days")),
            );

        let pill_tone = if in_window > 0 {
            Tag::warning()
        } else {
            Tag::secondary()
        };
        shell(cx)
            .id(self.id.clone())
            .max_w(px(672.))
            .child(shell_header(
                Some(Icon::new(CatalogIcon::Renew)),
                self.title.clone(),
                self.subtitle.clone().map(|line| line.into_any_element()),
                Some(
                    pill_tone
                        .small()
                        .rounded_full()
                        .child(format!("{in_window} in {window_days} d"))
                        .into_any_element(),
                ),
                cx,
            ))
            .child(
                panel(cx)
                    .p_4()
                    .child(
                        h_flex()
                            .mb_1()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .child(div().text_label().child("Term left"))
                            .child(
                                div()
                                    .text_caption()
                                    .text_color(quiet)
                                    .child(format!("{count} of {total} shown")),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_wrap()
                            .items_center()
                            .gap_4()
                            .child(
                                v_flex()
                                    .flex_none()
                                    .w(px(BOX))
                                    .max_w_full()
                                    .child(dial_box)
                                    .child(legend),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(220.))
                                    .gap_1()
                                    .children(rows)
                                    .children(empty),
                            ),
                    )
                    .children(detail),
            )
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_count_days_both_ways() {
        assert_eq!(CalendarDate::new(1970, 1, 1).days(), 0);
        assert_eq!(CalendarDate::new(2000, 3, 1).days(), 11_017);
        assert_eq!(CalendarDate::new(1969, 12, 31).days(), -1);
        for days in [-800, -1, 0, 59, 11_016, 20_513, 21_000] {
            assert_eq!(CalendarDate::from_days(days).days(), days);
        }
        assert_eq!(
            CalendarDate::new(2026, 12, 20).add_days(14),
            CalendarDate::new(2027, 1, 3)
        );
        // 2028 is a leap year.
        assert_eq!(
            CalendarDate::new(2028, 2, 28).add_days(1),
            CalendarDate::new(2028, 2, 29)
        );
    }

    #[test]
    fn months_step_across_years() {
        let today = CalendarDate::new(2026, 11, 28);
        assert_eq!(today.month_start(0), CalendarDate::new(2026, 11, 1));
        assert_eq!(today.month_start(2), CalendarDate::new(2027, 1, 1));
        assert_eq!(today.month_start(12), CalendarDate::new(2027, 11, 1));
        assert_eq!(today.month_start(-11), CalendarDate::new(2025, 12, 1));
        assert_eq!(CalendarDate::new(2027, 3, 14).label(), "14 Mar 2027");
        assert_eq!(CalendarDate::new(2027, 3, 14).short(), "14 Mar");
    }

    #[test]
    fn the_dial_counts_months_from_today() {
        let today = CalendarDate::new(2026, 11, 28);
        assert_eq!(today.add_months(3), CalendarDate::new(2027, 2, 28));
        // A short month takes its last day.
        assert_eq!(
            CalendarDate::new(2027, 1, 31).add_months(1),
            CalendarDate::new(2027, 2, 28)
        );
        assert_eq!(months_between(today, today), 0.);
        assert_eq!(months_between(today, CalendarDate::new(2027, 5, 28)), 6.);
        // Half of December, which has 31 days, past a whole month.
        let part = months_between(today, CalendarDate::new(2027, 1, 13)) - 1.;
        assert!((part - 16. / 31.).abs() < 1e-4);
        // Today is at the top; a year out stops just short of a full turn.
        assert_eq!(dial_turn(today, today, 12), 0.);
        assert!((dial_turn(CalendarDate::new(2027, 2, 28), today, 12) - 0.25).abs() < 1e-6);
        assert!(dial_turn(CalendarDate::new(2028, 1, 1), today, 12) < 1.);
    }

    #[test]
    fn arcs_are_clipped_to_the_window() {
        let window = (CalendarDate::new(2026, 1, 1), CalendarDate::new(2027, 1, 1));
        assert_eq!(turn_of(window.0, window.0, window.1), 0.);
        assert_eq!(turn_of(window.1, window.0, window.1), 1.);
        let (from, to) = clip_arc(
            CalendarDate::new(2025, 6, 1),
            CalendarDate::new(2026, 7, 2),
            window,
        )
        .unwrap();
        assert_eq!(from, 0.);
        assert!((to - 0.5).abs() < 0.01);
        assert_eq!(
            clip_arc(
                CalendarDate::new(2024, 1, 1),
                CalendarDate::new(2025, 1, 1),
                window
            ),
            None
        );
    }

    #[test]
    fn status_follows_the_notice_deadline() {
        let contract = Contract::new(
            "a",
            "A",
            CalendarDate::new(2026, 3, 1),
            CalendarDate::new(2027, 3, 1),
        )
        .notice_days(30);
        assert_eq!(contract.deadline(), CalendarDate::new(2027, 1, 30));
        let on = |y, m, d| status(&contract, CalendarDate::new(y, m, d));
        assert_eq!(on(2026, 11, 28), RenewalStatus::Open(63));
        assert_eq!(on(2027, 1, 10), RenewalStatus::Soon(20));
        assert_eq!(on(2027, 2, 10), RenewalStatus::Locked(19));
        assert_eq!(on(2027, 3, 1), RenewalStatus::Renewed);
        assert_eq!(RenewalStatus::Soon(1).pill(), "Notice in 1 day");
        assert_eq!(RenewalStatus::Locked(19).pill(), "Renews in 19 days");
        assert_eq!(
            spoken(&contract, CalendarDate::new(2026, 11, 28)),
            "A: renews 1 Mar 2027, in 93 days; give notice by 30 Jan 2027, 63 days left"
        );
    }

    #[test]
    fn rings_step_inward_and_are_found_by_distance() {
        assert_eq!(ring_radius(0, 4), (OUTER, 8.));
        assert_eq!(ring_radius(1, 4).0, OUTER - 15.);
        assert_eq!(ring_at(OUTER + 3., 4), Some(0));
        assert_eq!(ring_at(OUTER - 15., 4), Some(1));
        // Many rings tighten to fit between the outer and inner bounds.
        assert!((ring_radius(9, 10).0 - INNER).abs() < 1e-3);
        assert!(ring_radius(0, 10).1 < WIDE);
        assert_eq!(ring_step(1), STEP);
        assert_eq!(ring_at(10., 4), None);
        let (x, y) = dial_point(0.25, 100.);
        assert!((x - (CENTRE + 100.)).abs() < 0.01 && (y - CENTRE).abs() < 0.01);
    }
}
