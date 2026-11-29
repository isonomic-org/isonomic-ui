// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pieces the grid and the dock share: the striped level that rises with
//! progress, the state pill, the line that slides when it changes, and the
//! quiet action buttons.

use std::time::Duration;

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::transition;
use isonomic_ui::component::{
    ActiveTheme as _, Icon, Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, Div, ElementId, Hsla, IntoElement,
    ParentElement as _, PathBuilder, Pixels, SharedString, Styled as _, Window, canvas, div,
    pattern_slash, point, prelude::FluentBuilder as _, px, relative,
};

use super::{ActionHandler, FleetAction, FleetAgent, FleetState, actions_for};
use crate::common::{ease_out, over};

/// How long a changed line takes to slide in.
const ENTER: Duration = Duration::from_millis(200);

/// The colours a state wears.
#[derive(Clone, Copy)]
pub(super) struct StateLook {
    /// Text and icon colour of the pill.
    pub color: Hsla,
    /// The level's tint.
    pub fill: Hsla,
    /// The dock badge's fill and mark.
    pub badge: Hsla,
    pub badge_ink: Hsla,
    /// The pill's and badge's mark; working shows a spinner in the badge.
    pub icon: Option<CatalogIcon>,
}

/// The look of a state.
pub(super) fn state_look(state: FleetState, cx: &App) -> StateLook {
    let theme = cx.theme();
    let ink = theme.foreground;
    match state {
        FleetState::Working => StateLook {
            color: theme.info,
            fill: theme.info.opacity(0.13),
            badge: theme.info,
            badge_ink: theme.info_foreground,
            icon: None,
        },
        FleetState::Waiting => StateLook {
            color: theme.warning,
            fill: theme.warning.opacity(0.14),
            badge: theme.warning,
            badge_ink: theme.warning_foreground,
            icon: Some(CatalogIcon::ArrowUpRight),
        },
        FleetState::Paused => StateLook {
            color: theme.muted_foreground,
            fill: ink.opacity(0.06),
            badge: theme.popover,
            badge_ink: ink,
            icon: Some(CatalogIcon::PauseFilled),
        },
        FleetState::Failed => StateLook {
            color: theme.danger,
            fill: theme.danger.opacity(0.12),
            badge: theme.danger,
            badge_ink: theme.danger_foreground,
            icon: Some(CatalogIcon::Close),
        },
        FleetState::Done => StateLook {
            color: theme.success,
            fill: theme.success.opacity(0.12),
            badge: theme.success,
            badge_ink: theme.success_foreground,
            icon: Some(CatalogIcon::Checkmark),
        },
    }
}

/// How full an assistant's level stands, 0 to 1.
pub(super) fn level(agent: &FleetAgent) -> f32 {
    match (agent.state, agent.progress) {
        (FleetState::Done, _) => 1.,
        (_, Some(p)) => p.clamp(0., 1.),
        (_, None) => 0.,
    }
}

/// The tinted, striped level that rises from the bottom (or, across a
/// strip, grows from the start) as the assistant gets along. It eases to a
/// new level instead of jumping.
pub(super) fn level_fill(
    id: ElementId,
    agent: &FleetAgent,
    horizontal: bool,
    radius: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let target = level(agent);
    let shown = if cx.reduce_motion() {
        target
    } else {
        transition(id, target, over(350, ease_out()), window, cx)
    };
    let look = state_look(agent.state, cx);
    let theme = cx.theme();
    // Light stripes over the tint: brighter on a light theme, faint on dark.
    let stripe = if theme.is_dark() {
        theme.foreground.opacity(0.035)
    } else {
        theme.background.opacity(0.1)
    };
    // Clipping is square, so the level carries the frame's corners itself:
    // the ones it starts from always, the far ones once it is (nearly) full.
    let full = shown > 0.97;
    let round = |this: Div| {
        if horizontal {
            this.rounded_l(radius)
                .when(full, |this| this.rounded_r(radius))
        } else {
            this.rounded_b(radius)
                .when(full, |this| this.rounded_t(radius))
        }
    };
    round(div())
        .absolute()
        .bottom_0()
        .left_0()
        .map(|this| {
            if horizontal {
                this.top_0().w(relative(shown))
            } else {
                this.right_0().h(relative(shown))
            }
        })
        .bg(look.fill)
        .child(
            round(div())
                .absolute()
                .inset_0()
                .bg(pattern_slash(stripe, 3., 4.)),
        )
        .into_any_element()
}

/// The level inside a round avatar: the disc filled from the bottom up to
/// the eased level, as a circular segment (a square fill would show past
/// the round edge).
pub(super) fn level_disc(
    id: ElementId,
    agent: &FleetAgent,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let target = level(agent);
    let shown = if cx.reduce_motion() {
        target
    } else {
        transition(id, target, over(350, ease_out()), window, cx)
    };
    let color = state_look(agent.state, cx).fill;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| paint_segment(bounds, shown, color, window),
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// The part of the disc in `bounds` below a water line at `level` (0 to 1)
/// of its height.
fn paint_segment(bounds: Bounds<Pixels>, level: f32, color: Hsla, window: &mut Window) {
    use std::f32::consts::PI;
    let level = level.clamp(0., 1.);
    if level <= 0.005 {
        return;
    }
    let r = bounds.size.width.min(bounds.size.height) / 2.;
    let c = bounds.center();
    // Screen y grows downward: the water line sits at sin = 1 - 2 * level.
    let from = (1. - 2. * level).clamp(-1., 1.).asin();
    let to = PI - from;
    let steps = 40;
    let points: Vec<_> = (0..=steps)
        .map(|n| {
            let a = from + (to - from) * n as f32 / steps as f32;
            point(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    let mut shape = PathBuilder::fill();
    shape.add_polygon(&points, true);
    if let Ok(path) = shape.build() {
        window.paint_path(path, color);
    }
}

/// The small state pill: a tinted capsule with the state's mark and word.
pub(super) fn state_pill(state: FleetState, cx: &App) -> impl IntoElement {
    let look = state_look(state, cx);
    h_flex()
        .flex_none()
        .gap_1()
        .h(px(20.))
        .px_2()
        .rounded_full()
        .bg(look.color.opacity(0.12))
        .text_color(look.color)
        .text_xs()
        .font_weight(isonomic_ui::FontWeight::MEDIUM)
        .map(|this| match look.icon {
            Some(icon) => this.child(Icon::new(icon).size(px(12.))),
            None => this.child(div().size(px(6.)).rounded_full().bg(look.color)),
        })
        .child(state.word())
}

/// The line the assistant is on, in mono. A new line slides up into place.
pub(super) fn ticker(id: ElementId, text: Option<&SharedString>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let line = div()
        .truncate()
        .child(text.cloned().unwrap_or_else(|| "—".into()));
    let line = if cx.reduce_motion() {
        line.into_any_element()
    } else {
        // Keyed on the text, so each new line plays its own entrance.
        let key = ElementId::NamedChild(
            id.into(),
            text.map(|t| t.to_string()).unwrap_or_default().into(),
        );
        line.relative()
            .with_animation(key, Animation::new(ENTER), |this, t| {
                let e = 1. - (1. - t).powi(3);
                this.top(px(14. * (1. - e))).opacity(e)
            })
            .into_any_element()
    };
    div()
        .h(px(16.))
        .overflow_hidden()
        .font_family(theme.mono_font_family.clone())
        .text_xs()
        .text_color(theme.muted_foreground)
        .child(line)
        .into_any_element()
}

/// "m:ss" from whole seconds.
pub(super) fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The mono figures under a tile: time spent (or steps and spend) and the
/// percentage.
pub(super) fn figures(agent: &FleetAgent) -> String {
    let lead = match agent.elapsed {
        Some(seconds) => clock(seconds),
        None => format!(
            "{} steps · {}",
            agent.steps,
            super::dollars(agent.spent_cents)
        ),
    };
    match super::percent(agent) {
        Some(p) => format!("{lead} · {p}%"),
        None => lead,
    }
}

/// The icon and word for an action.
fn action_face(action: FleetAction) -> (CatalogIcon, &'static str) {
    match action {
        FleetAction::Pause => (CatalogIcon::PauseFilled, "Pause"),
        FleetAction::Resume => (CatalogIcon::PlayFilledAlt, "Resume"),
        FleetAction::Stop => (CatalogIcon::Close, "Stop"),
        FleetAction::Open => (CatalogIcon::ArrowUpRight, "Open"),
    }
}

/// The buttons for an assistant: a warning Review for one waiting on a
/// person, otherwise quiet round icon buttons on a raised fill.
pub(super) fn actions(
    parent: &ElementId,
    agent: &FleetAgent,
    on_action: &Option<ActionHandler>,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let child_id = |name: String| ElementId::NamedChild(parent.clone().into(), name.into());
    if agent.state == FleetState::Waiting {
        let warning = theme.warning;
        let on_action = on_action.clone();
        let id = agent.id.clone();
        return Button::new(child_id(format!("review-{}", agent.id)))
            .custom(
                ButtonCustomVariant::new(cx)
                    .color(warning)
                    .hover(warning.opacity(0.9))
                    .active(warning.opacity(0.82))
                    .foreground(theme.warning_foreground)
                    .solid(true),
            )
            .xsmall()
            .h(px(28.))
            .px_3()
            .rounded(px(14.))
            .child(
                h_flex()
                    .gap_1()
                    .child("Review")
                    .child(Icon::new(CatalogIcon::ArrowUpRight).size(px(12.))),
            )
            .accessibility_label(format!("Review {}", agent.name))
            .on_click(move |_, window, cx| {
                if let Some(on_action) = &on_action {
                    on_action(&id, FleetAction::Open, window, cx);
                }
            })
            .into_any_element();
    }
    // A raised disc: a faint ink wash reads as raised on any fill below.
    let ink = theme.foreground;
    let quiet = ButtonCustomVariant::new(cx)
        .color(ink.opacity(0.05))
        .hover(ink.opacity(0.09))
        .active(ink.opacity(0.13))
        .foreground(theme.muted_foreground)
        .solid(true);
    h_flex()
        .gap_1()
        .children(
            actions_for(agent.state)
                .iter()
                // Waiting is handled above; Stop only while there is a run.
                .map(|action| {
                    let action = *action;
                    let (icon, word) = action_face(action);
                    let on_action = on_action.clone();
                    let id = agent.id.clone();
                    Button::new(child_id(format!("{word}-{}", agent.id)))
                        .custom(quiet)
                        .xsmall()
                        .size(px(28.))
                        .rounded(px(14.))
                        .icon(Icon::new(icon).size(px(14.)))
                        .tooltip(word)
                        .accessibility_label(format!("{word} {}", agent.name))
                        .on_click(move |_, window, cx| {
                            if let Some(on_action) = &on_action {
                                on_action(&id, action, window, cx);
                            }
                        })
                }),
        )
        .into_any_element()
}
