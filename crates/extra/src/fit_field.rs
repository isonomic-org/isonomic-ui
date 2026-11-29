// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fit field: candidates placed round a centre by how well they fit.
//!
//! The field is a dotted disc cut into one sector per category. Each sector
//! swells further out the more candidates it holds. Every candidate is an
//! avatar in their category's sector, nearer the middle the higher their
//! overall score, so the best fits gather at the centre. Dashed rings mark
//! the score thresholds; the highest one tints everything inside it, and
//! candidates above it carry a name and score pill. Point at a candidate,
//! or step round the field with the arrow keys, to bring them forward. Turn
//! on [`FitField::breakdown`] to read how each criterion adds up.

use std::{cell::Cell, f32::consts::TAU, rc::Rc};

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::{Presence, TestSupportExt as _, Transition};
use isonomic_ui::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _, TextRole as _, h_flex, look,
    progress::Progress, tag::Tag, v_flex,
};
use isonomic_ui::{
    App, Bounds, Div, ElementId, Entity, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::common::{panel, shell, shell_header};

mod field;

/// The field is laid out on a 440 by 380 box and scaled to its width.
const W: f32 = 440.;
const H: f32 = 380.;
const CX: f32 = W / 2.;
const CY: f32 = H / 2.;
/// The outer edge of the disc.
const R: f32 = 150.;
/// The clear middle, round the centre mark.
const INNER: f32 = 26.;
/// Spacing of the background dots, along and across the rings.
const DOT_STEP: f32 = 7.5;
/// How many candidates the ranked list shows.
const LISTED: usize = 5;

/// One thing candidates are scored on.
#[derive(Debug, Clone, PartialEq)]
pub struct Criterion {
    /// What it is called.
    pub name: SharedString,
    /// How much it counts towards the overall score.
    pub weight: f64,
}

impl Criterion {
    /// A criterion and its weight.
    pub fn new(name: impl Into<SharedString>, weight: f64) -> Self {
        Self {
            name: name.into(),
            weight: weight.max(0.),
        }
    }
}

/// One candidate on the field.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// Stable id, reported back when picked.
    pub id: SharedString,
    /// What the reader calls them.
    pub name: SharedString,
    /// Index of their category.
    pub category: usize,
    /// One score per criterion, 0 to 100.
    pub scores: Vec<f64>,
    /// Shown in the avatar. The first letters of the name when unset.
    pub initials: Option<SharedString>,
    /// The avatar's fill. Taken from the chart palette in turn when unset.
    pub color: Option<Hsla>,
}

impl Candidate {
    /// A candidate in a category, with one score (0 to 100) per criterion.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        category: usize,
        scores: impl IntoIterator<Item = f64>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            category,
            scores: scores
                .into_iter()
                .map(|score| score.clamp(0., 100.))
                .collect(),
            initials: None,
            color: None,
        }
    }

    /// Letters for the avatar in place of the name's first letters.
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// The avatar's fill in place of the palette's.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

/// A score line drawn as a ring.
#[derive(Debug, Clone, PartialEq)]
pub struct Threshold {
    /// The least score inside it.
    pub score: f64,
    /// What a score at or above it is called, such as "Strong fit".
    pub label: SharedString,
}

impl Threshold {
    /// A threshold and its name.
    pub fn new(score: f64, label: impl Into<SharedString>) -> Self {
        Self {
            score: score.clamp(0., 100.),
            label: label.into(),
        }
    }
}

/// The weighted mean of `scores`, 0 to 100. Missing scores count as zero.
pub fn overall(scores: &[f64], criteria: &[Criterion]) -> f64 {
    let total: f64 = criteria.iter().map(|one| one.weight).sum();
    if total <= 0. {
        return 0.;
    }
    criteria
        .iter()
        .enumerate()
        .map(|(ix, one)| scores.get(ix).copied().unwrap_or(0.) * one.weight)
        .sum::<f64>()
        / total
}

/// How far from the middle a score sits on the field, when `floor` (0 to
/// 100) sits on the outer edge. A perfect score sits next to the centre
/// mark; scores under the floor sit on the edge.
pub fn radius_at(score: f64, floor: f64) -> f32 {
    let floor = (floor / 100.).clamp(0., 1.);
    let score = (score / 100.).clamp(floor, 1.);
    let t = (1. - score) / (1. - floor).max(0.01);
    INNER + 12. + t as f32 * (R - INNER - 16.)
}

/// How far from the middle a score sits when zero is on the edge.
pub fn radius_for(score: f64) -> f32 {
    radius_at(score, 0.)
}

/// The index of the highest threshold the score reaches, given thresholds
/// sorted from high to low.
pub fn tier_of(score: f64, thresholds: &[Threshold]) -> Option<usize> {
    thresholds.iter().position(|one| score >= one.score)
}

/// Where the `k`-th best of `m` candidates in sector `sector` of `sectors`
/// sits, as a turn (0 at the top, clockwise). Sector 0 is centred on the top;
/// its members spread over the middle half of it, best first.
pub fn sector_turn(sector: usize, sectors: usize, k: usize, m: usize) -> f32 {
    let along = if m <= 1 {
        0.5
    } else {
        0.26 + 0.48 * k as f32 / (m - 1) as f32
    };
    (sector as f32 + along - 0.5) / sectors.max(1) as f32
}

/// A point `turn` of the way round, `radius` from the middle of the field.
pub fn field_point(turn: f32, radius: f32) -> (f32, f32) {
    let angle = turn * TAU - TAU / 4.;
    (CX + radius * angle.cos(), CY + radius * angle.sin())
}

/// Where one candidate sits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Index into the candidates.
    pub candidate: usize,
    /// How far round, 0 to 1 from the top, clockwise.
    pub turn: f32,
    /// Position on the 440 by 380 field.
    pub x: f32,
    /// Position on the 440 by 380 field.
    pub y: f32,
}

/// Every candidate's place on the field, in order round it from the top.
/// That is the order the arrow keys step in and the palette is dealt in.
pub fn places(candidates: &[Candidate], sectors: usize, totals: &[f64], floor: f64) -> Vec<Spot> {
    let mut out = Vec::with_capacity(candidates.len());
    for sector in 0..sectors.max(1) {
        let mut members: Vec<usize> = (0..candidates.len())
            .filter(|ix| candidates[*ix].category == sector)
            .collect();
        members.sort_by(|a, b| totals[*b].total_cmp(&totals[*a]));
        let m = members.len();
        for (k, ix) in members.into_iter().enumerate() {
            let turn = sector_turn(sector, sectors, k, m);
            let (x, y) = field_point(turn, radius_at(totals[ix], floor));
            out.push(Spot {
                candidate: ix,
                turn,
                x,
                y,
            });
        }
    }
    out.sort_by(|a, b| a.turn.rem_euclid(1.).total_cmp(&b.turn.rem_euclid(1.)));
    out
}

/// A steady pseudo-random value in 0 to 1 for a pair of whole numbers, so
/// the dots thin out the same way on every frame.
pub fn speckle(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_add(0x632b_e5ab).rotate_left(16);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

/// One background dot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dot {
    /// Position on the 440 by 380 field.
    pub x: f32,
    /// Position on the 440 by 380 field.
    pub y: f32,
    /// Radius in field units.
    pub size: f32,
    /// Whether it lies inside its sector's swell, drawn larger and darker.
    pub on: bool,
}

/// The background dots, ring by ring from the inside out, each ring with its
/// radius. `counts` holds how many candidates each sector has: a sector's
/// swell reaches further out the more it holds. A thin gap is left between
/// sectors.
pub fn dot_field(counts: &[usize]) -> Vec<(f32, Vec<Dot>)> {
    let n = counts.len().max(1);
    let most = counts.iter().copied().max().unwrap_or(0).max(1) as f32;
    let mut rows = Vec::new();
    let mut ring = 0u32;
    loop {
        let r = INNER + 10. + ring as f32 * DOT_STEP;
        if r > R - 3. {
            break;
        }
        let around = TAU * r;
        let count = (around / DOT_STEP).floor() as u32;
        let gap = 3. / (around / n as f32);
        let mut dots = Vec::with_capacity(count as usize);
        for k in 0..count {
            let turn = (k as f32 + (ring % 2) as f32 * 0.5) / count as f32;
            let pos = (turn + 0.5 / n as f32).rem_euclid(1.) * n as f32;
            let sector = (pos.floor() as usize) % n;
            let along = pos.fract();
            if along < gap || along > 1. - gap {
                continue;
            }
            let share = counts.get(sector).copied().unwrap_or(0) as f32 / most;
            let reach = (INNER + (R - INNER) * (0.5 + 0.42 * share))
                * (0.84 + 0.16 * (std::f32::consts::PI * along).sin());
            let grain = speckle(ring, k);
            let on = r <= reach + 0.005 && grain > 0.08;
            let (x, y) = field_point(turn, r);
            dots.push(Dot {
                x,
                y,
                size: if on { 1.6 + grain * 0.8 } else { 0.8 },
                on,
            });
        }
        rows.push((r, dots));
        ring += 1;
    }
    rows
}

/// Whether a candidate's pill goes to the right of the avatar at `x` (field
/// units) on a field `width` pixels wide. It goes outward unless it would
/// leave the field, then inward.
pub fn pill_on_right(x: f32, name_chars: usize, width: f32) -> bool {
    let pill = (name_chars as f32 + 4.) * 6.6 + 24.;
    let at = x * width / W;
    if x >= CX {
        at + 22. + pill <= width + 12.
    } else {
        at - 22. - pill < -12.
    }
}

/// The first letters of up to two words of a name.
pub fn initials_of(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// A score as a whole percentage.
pub fn percent(score: f64) -> String {
    format!("{}%", score.round())
}

/// Candidate indices best first.
pub fn ranked(totals: &[f64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..totals.len()).collect();
    order.sort_by(|a, b| totals[*b].total_cmp(&totals[*a]));
    order
}

/// A candidate and their breakdown, in words.
pub fn spoken(
    candidate: &Candidate,
    category: &str,
    total: f64,
    tier: Option<&str>,
    criteria: &[Criterion],
) -> String {
    let parts: Vec<String> = criteria
        .iter()
        .enumerate()
        .map(|(ix, one)| {
            format!(
                "{} {}",
                one.name,
                candidate.scores.get(ix).copied().unwrap_or(0.).round()
            )
        })
        .collect();
    format!(
        "{}, {category}, score {}, {}. {}",
        candidate.name,
        total.round(),
        tier.map_or("below every threshold".to_string(), |tier| tier
            .to_lowercase()),
        parts.join(", ")
    )
}

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct FieldState {
    /// The candidate brought forward, by index.
    picked: Option<usize>,
    /// Whether the keyboard brought them forward, so leaving the field with
    /// focus lets them go.
    keyboard: bool,
    row_hover: Option<usize>,
}

/// Candidates round a centre by score, in sectors by category.
#[derive(IntoElement)]
pub struct FitField {
    id: ElementId,
    style: StyleRefinement,
    title: SharedString,
    subtitle: Option<SharedString>,
    categories: Vec<SharedString>,
    criteria: Vec<Criterion>,
    candidates: Vec<Candidate>,
    thresholds: Vec<Threshold>,
    floor: Option<f64>,
    icon: CatalogIcon,
    breakdown: bool,
    on_select: Option<SelectHandler>,
}

impl FitField {
    /// Create a field with its categories, the criteria scored, and the
    /// candidates.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        categories: Vec<SharedString>,
        criteria: Vec<Criterion>,
        candidates: Vec<Candidate>,
    ) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: title.into(),
            subtitle: None,
            categories,
            criteria,
            candidates,
            thresholds: vec![
                Threshold::new(80., "Strong fit"),
                Threshold::new(60., "Possible fit"),
            ],
            floor: None,
            icon: CatalogIcon::Portfolio,
            breakdown: false,
            on_select: None,
        }
    }

    /// A quieter line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Replace the threshold rings. Strong fit at 80 and possible fit at 60
    /// by default. The highest is the strong line: its ring and everything
    /// inside it is tinted, and candidates above it are named.
    pub fn thresholds(mut self, mut thresholds: Vec<Threshold>) -> Self {
        thresholds.sort_by(|a, b| b.score.total_cmp(&a.score));
        self.thresholds = thresholds;
        self
    }

    /// The score that sits on the outer edge; lower scores sit on it too.
    /// 15 under the lowest threshold by default.
    pub fn floor(mut self, score: f64) -> Self {
        self.floor = Some(score.clamp(0., 99.));
        self
    }

    /// The mark in the middle, such as the role being filled. A portfolio
    /// by default.
    pub fn icon(mut self, icon: CatalogIcon) -> Self {
        self.icon = icon;
        self
    }

    /// Show under the field how the picked candidate's criteria add up, or
    /// the top fits while nobody is picked.
    pub fn breakdown(mut self, breakdown: bool) -> Self {
        self.breakdown = breakdown;
        self
    }

    /// Run with a candidate's id when they are picked.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    fn part(&self, name: impl Into<SharedString>) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), name.into())
    }

    /// The strong line: the highest threshold.
    fn strong(&self) -> f64 {
        self.thresholds.first().map_or(85., |one| one.score)
    }

    fn floor_score(&self) -> f64 {
        let lowest = self
            .thresholds
            .iter()
            .map(|one| one.score)
            .fold(self.strong(), f64::min);
        self.floor
            .unwrap_or((lowest - 15.).max(0.))
            .min(self.strong() - 1.)
            .max(0.)
    }

    fn category_name(&self, ix: usize) -> SharedString {
        self.categories
            .get(self.candidates[ix].category)
            .cloned()
            .unwrap_or_default()
    }
}

impl Styled for FitField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn set_picked(
    state: &Entity<FieldState>,
    next: Option<usize>,
    keyboard: bool,
    ids: &[SharedString],
    select: Option<&SelectHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, cx| {
        if state.picked != next || state.keyboard != keyboard {
            state.picked = next;
            state.keyboard = keyboard;
            cx.notify();
        }
    });
    if let (Some(select), Some(ix)) = (select, next) {
        select(&ids[ix], window, cx);
    }
}

/// The avatar fills, dealt in turn round the field.
fn palette(cx: &App) -> [Hsla; 5] {
    let theme = cx.theme();
    [
        theme.table_active_border,
        theme.cyan,
        theme.magenta,
        theme.yellow,
        theme.blue,
    ]
}

impl RenderOnce for FitField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sectors = self.categories.len().max(1);
        let totals: Vec<f64> = self
            .candidates
            .iter()
            .map(|one| overall(&one.scores, &self.criteria))
            .collect();
        let floor = self.floor_score();
        let spots = places(&self.candidates, sectors, &totals, floor);
        let dealt = palette(cx);
        let mut colors = vec![dealt[0]; self.candidates.len()];
        for (turn, spot) in spots.iter().enumerate() {
            colors[spot.candidate] = self.candidates[spot.candidate]
                .color
                .unwrap_or(dealt[turn % dealt.len()]);
        }

        let state = window.use_keyed_state(self.part("state"), cx, |_, _| FieldState::default());
        let focus = window
            .use_keyed_state(self.part("focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let field = self.render_field(&totals, &spots, &colors, floor, &state, &focus, window, cx);
        let side = self
            .breakdown
            .then(|| self.render_side(&totals, &colors, &state, &focus, window, cx));

        let strong = self.strong();
        let above = totals.iter().filter(|total| **total >= strong).count();
        let quiet = cx.theme().muted_foreground;
        let badge = div()
            .rounded_full()
            .bg(cx.theme().foreground.opacity(0.06))
            .px(px(10.))
            .py(px(4.))
            .text_caption()
            .text_color(quiet)
            .child(format!("{above} above {}", percent(strong)));

        shell(cx)
            .id(self.id.clone())
            .max_w(px(448.))
            .child(shell_header(
                Some(Icon::new(CatalogIcon::Target)),
                self.title.clone(),
                self.subtitle.clone().map(|line| line.into_any_element()),
                Some(badge.into_any_element()),
                cx,
            ))
            .child(panel(cx).px_4().py_4().child(field).children(side))
            .refine_style(&self.style)
    }
}

impl FitField {
    /// Under the field: the picked candidate's breakdown, or the top fits.
    fn render_side(
        &self,
        totals: &[f64],
        colors: &[Hsla],
        state: &Entity<FieldState>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let count = self.candidates.len();
        let now = *state.read(cx);
        let picked = now.picked.filter(|ix| *ix < count);
        let order = ranked(totals);
        let row_fades: Vec<f32> = order
            .iter()
            .take(LISTED)
            .map(|ix| {
                look::hover_fade(
                    self.part(format!("row-fade-{ix}")),
                    now.row_hover == Some(*ix) || picked == Some(*ix),
                    window,
                    cx,
                )
            })
            .collect();
        let theme = cx.theme();
        let quiet = theme.muted_foreground;
        let ink = theme.foreground;
        let brand = theme.table_active_border;
        let ring = theme.ring;
        let border = theme.border;
        let mono = theme.mono_font_family.clone();
        let wash = look::ink::wash_strong(cx);
        let ids: Rc<Vec<SharedString>> =
            Rc::new(self.candidates.iter().map(|one| one.id.clone()).collect());
        let tier_color = |tier: Option<usize>| -> Hsla {
            match tier {
                Some(0) => brand,
                Some(_) => ink.opacity(0.6),
                None => ink.opacity(0.25),
            }
        };
        let tier_label = |ix: usize| {
            tier_of(totals[ix], &self.thresholds).map(|tier| self.thresholds[tier].label.clone())
        };

        let body = match picked {
            Some(ix) => {
                let candidate = &self.candidates[ix];
                let total_weight: f64 = self.criteria.iter().map(|one| one.weight).sum();
                let bars = self.criteria.iter().enumerate().map(|(cix, one)| {
                    let score = candidate.scores.get(cix).copied().unwrap_or(0.);
                    let share = if total_weight > 0. {
                        one.weight / total_weight * 100.
                    } else {
                        0.
                    };
                    v_flex()
                        .gap(px(4.))
                        .child(
                            h_flex()
                                .justify_between()
                                .text_caption()
                                .child(h_flex().gap_1().child(one.name.clone()).child(
                                    div().text_color(quiet).child(format!("{}%", share.round())),
                                ))
                                .child(
                                    div()
                                        .font_family(mono.clone())
                                        .child(format!("{}", score.round())),
                                ),
                        )
                        .child(
                            Progress::new(self.part(format!("bar-{cix}")))
                                .small()
                                .value(score as f32)
                                .color(tier_color(tier_of(score, &self.thresholds)))
                                .accessibility_label(format!(
                                    "{}: {} of 100",
                                    one.name,
                                    score.round()
                                )),
                        )
                });
                let tag = match tier_of(totals[ix], &self.thresholds) {
                    Some(0) => Tag::info(),
                    Some(_) => Tag::secondary(),
                    None => Tag::warning(),
                };
                v_flex()
                    .id(self.part("breakdown"))
                    .gap_3()
                    .role(Role::Status)
                    .aria_label(spoken(
                        candidate,
                        &self.category_name(ix),
                        totals[ix],
                        tier_label(ix).as_deref(),
                        &self.criteria,
                    ))
                    .child(
                        h_flex()
                            .items_start()
                            .justify_between()
                            .gap_2()
                            .child(
                                v_flex()
                                    .min_w_0()
                                    .child(
                                        div().truncate().text_label().child(candidate.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_caption()
                                            .text_color(quiet)
                                            .child(self.category_name(ix)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(24.))
                                    .line_height(px(28.))
                                    .font_medium()
                                    .child(percent(totals[ix])),
                            ),
                    )
                    .child(
                        h_flex().child(
                            tag.small()
                                .rounded_full()
                                .child(tier_label(ix).unwrap_or_else(|| "Below threshold".into())),
                        ),
                    )
                    .children(bars)
                    .into_any_element()
            }
            None => {
                let rows = order.iter().take(LISTED).enumerate().map(|(rank, ix)| {
                    let ix = *ix;
                    let state = state.clone();
                    let hover_state = state.clone();
                    let ids = ids.clone();
                    let select = self.on_select.clone();
                    let focus = focus.clone();
                    h_flex()
                        .id(self.part(format!("row-{ix}")))
                        .test_support()
                        .gap_2()
                        .px_2()
                        .py(px(6.))
                        .rounded(px(10.))
                        .cursor_pointer()
                        .role(Role::Button)
                        .aria_label(format!(
                            "{}, {}, score {}",
                            self.candidates[ix].name,
                            self.category_name(ix),
                            totals[ix].round()
                        ))
                        .tab_index(0)
                        .bg(wash.opacity(wash.a * row_fades[rank]))
                        .focus_visible(move |style| style.border_2().border_color(ring))
                        .on_hover(move |over, _, cx| {
                            let next = over.then_some(ix);
                            if *over || hover_state.read(cx).row_hover == Some(ix) {
                                hover_state.update(cx, |state, cx| {
                                    state.row_hover = next;
                                    cx.notify();
                                });
                            }
                        })
                        .on_click(move |_, window, cx| {
                            window.focus(&focus, cx);
                            set_picked(
                                &state,
                                Some(ix),
                                false,
                                &ids,
                                select.as_ref(),
                                window,
                                cx,
                            )
                        })
                        .child(div().size(px(8.)).rounded_full().bg(colors[ix]))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .truncate()
                                        .text_label()
                                        .child(self.candidates[ix].name.clone()),
                                )
                                .child(
                                    div()
                                        .text_caption()
                                        .text_color(quiet)
                                        .child(self.category_name(ix)),
                                ),
                        )
                        .child(
                            div()
                                .font_family(mono.clone())
                                .text_label_small()
                                .child(percent(totals[ix])),
                        )
                });
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .pb_1()
                            .text_eyebrow()
                            .text_color(quiet)
                            .child("TOP FITS"),
                    )
                    .children(rows)
                    .into_any_element()
            }
        };
        div()
            .mt_4()
            .pt_4()
            .border_t_1()
            .border_color(border)
            .child(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn criteria() -> Vec<Criterion> {
        vec![
            Criterion::new("Skills", 2.),
            Criterion::new("Experience", 1.),
        ]
    }

    #[test]
    fn the_score_is_a_weighted_mean() {
        assert_eq!(overall(&[90., 60.], &criteria()), 80.);
        assert_eq!(overall(&[90.], &criteria()), 60.);
        assert_eq!(overall(&[90., 60.], &[]), 0.);
    }

    #[test]
    fn better_scores_sit_nearer_the_middle() {
        assert_eq!(radius_for(100.), INNER + 12.);
        assert_eq!(radius_for(0.), R - 4.);
        assert!(radius_for(80.) < radius_for(60.));
        assert_eq!(radius_for(140.), INNER + 12.);
        // Scores under the floor sit on the edge with it.
        assert_eq!(radius_at(50., 70.), radius_at(70., 70.));
        assert_eq!(radius_at(70., 70.), R - 4.);
    }

    #[test]
    fn tiers_follow_the_thresholds() {
        let thresholds = [
            Threshold::new(80., "Strong"),
            Threshold::new(60., "Possible"),
        ];
        assert_eq!(tier_of(85., &thresholds), Some(0));
        assert_eq!(tier_of(80., &thresholds), Some(0));
        assert_eq!(tier_of(70., &thresholds), Some(1));
        assert_eq!(tier_of(40., &thresholds), None);
    }

    #[test]
    fn candidates_spread_over_the_middle_of_their_sector() {
        // Sector 0 of 2 is centred on the top; a lone member sits there.
        assert!((sector_turn(0, 2, 0, 1) - 0.).abs() < 1e-6);
        // Two members of sector 1 sit a quarter in from either side.
        assert!((sector_turn(1, 2, 0, 2) - 0.38).abs() < 1e-6);
        assert!((sector_turn(1, 2, 1, 2) - 0.62).abs() < 1e-6);
        let candidates = vec![
            Candidate::new("a", "A", 1, [0., 0.]),
            Candidate::new("b", "B", 0, [100., 100.]),
            Candidate::new("c", "C", 0, [50., 50.]),
        ];
        let totals = [0., 100., 50.];
        let spots = places(&candidates, 2, &totals, 0.);
        // Round from the top: B and C share sector 0, B (the best) before
        // the top and C after it, so C comes first, then A, then B.
        let order: Vec<usize> = spots.iter().map(|spot| spot.candidate).collect();
        assert_eq!(order, [2, 0, 1]);
        // A zero score in sector 1 sits on the edge at the bottom.
        let a = spots[1];
        assert!((a.x - CX).abs() < 1e-3 && (a.y - (CY + R - 4.)).abs() < 1e-3);
    }

    #[test]
    fn busier_sectors_swell_further_out() {
        let rows = dot_field(&[6, 1]);
        assert!(!rows.is_empty());
        assert!(rows.iter().all(|(r, _)| *r >= INNER + 10. && *r <= R - 3.));
        // The outermost lit dot of each sector: the busy one reaches further.
        let reach = |upper: bool| {
            rows.iter()
                .filter(|(_, dots)| dots.iter().any(|dot| dot.on && (dot.y < CY) == upper))
                .map(|(r, _)| *r)
                .fold(0., f32::max)
        };
        assert!(reach(true) > reach(false));
        // The field never changes between calls.
        assert_eq!(rows, dot_field(&[6, 1]));
    }

    #[test]
    fn pills_go_outward_unless_they_would_leave() {
        // Right of the centre with room to spare: outward, to the right.
        assert!(pill_on_right(300., 4, 440.));
        // Hard by the right edge: back inward.
        assert!(!pill_on_right(400., 12, 440.));
        // Left of the centre: outward, to the left, unless that leaves.
        assert!(!pill_on_right(150., 4, 440.));
        assert!(pill_on_right(30., 12, 440.));
    }

    #[test]
    fn initials_come_from_the_first_two_words() {
        assert_eq!(initials_of("Ana Ruiz"), "AR");
        assert_eq!(initials_of("jade"), "J");
        assert_eq!(initials_of("Eli van der Berg"), "EV");
        assert_eq!(percent(84.6), "85%");
    }

    #[test]
    fn a_candidate_is_said_with_their_breakdown() {
        let one = Candidate::new("a", "Ana", 0, [90., 60.]);
        assert_eq!(
            spoken(&one, "Design", 80., Some("Strong fit"), &criteria()),
            "Ana, Design, score 80, strong fit. Skills 90, Experience 60"
        );
        assert_eq!(
            spoken(&one, "Design", 40., None, &criteria()),
            "Ana, Design, score 40, below every threshold. Skills 90, Experience 60"
        );
    }
}
