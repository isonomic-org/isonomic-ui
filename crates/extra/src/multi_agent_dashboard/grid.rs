// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The grid: a shell holding the totals, the state filter and a tile per
//! assistant, each with its level rising behind it.

use std::time::Duration;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _, h_flex, look, v_flex};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::parts::{actions, figures, level_fill, state_pill, ticker};
use super::{FleetAgent, FleetState, MultiAgentDashboard, count_in, dock_summary, dollars};
use crate::common::{hover_wash, panel, shell, shell_header};

/// How long a tile takes to settle in, and how far each later one waits.
const ENTER_MS: u64 = 200;
const STAGGER_MS: u64 = 40;

/// How far through its own entrance a tile is, `delay` ms into a run of
/// `ENTER_MS + delay`, eased out.
fn staggered(t: f32, delay: u64) -> f32 {
    let total = (ENTER_MS + delay) as f32;
    let local = ((t * total - delay as f32) / ENTER_MS as f32).clamp(0., 1.);
    1. - (1. - local).powi(3)
}

impl MultiAgentDashboard {
    pub(super) fn grid(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let child_id = |name: String| ElementId::NamedChild(self.id.clone().into(), name.into());
        let still = cx.reduce_motion();

        let shown: Vec<&FleetAgent> = self
            .agents
            .iter()
            .filter(|a| self.filter.is_none_or(|f| a.state == f))
            .collect();

        // Eased hovers first, before the theme is borrowed.
        let tile_hovers: Vec<_> = shown
            .iter()
            .map(|agent| {
                look::tracked_hover(
                    child_id(format!("tile-hover-{}", agent.id)),
                    true,
                    window,
                    cx,
                )
            })
            .collect();
        let mut chip_states: Vec<(String, Option<FleetState>, usize)> =
            vec![("All".into(), None, self.agents.len())];
        for state in FleetState::ALL {
            let count = count_in(&self.agents, state);
            if count > 0 || self.filter == Some(state) {
                chip_states.push((state.word().into(), Some(state), count));
            }
        }
        let chip_hovers: Vec<_> = chip_states
            .iter()
            .map(|(label, _, _)| {
                look::tracked_hover(child_id(format!("chip-hover-{label}")), true, window, cx)
            })
            .collect();
        let levels: Vec<AnyElement> = shown
            .iter()
            .map(|agent| {
                level_fill(
                    child_id(format!("level-{}", agent.id)),
                    agent,
                    false,
                    px(16.),
                    window,
                    cx,
                )
            })
            .collect();

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let raised = theme.background;
        let danger = theme.danger;
        let mono = theme.mono_font_family.clone();

        let spent: u32 = self.agents.iter().map(|a| a.spent_cents).sum();
        let over_budget = self.budget_cents.is_some_and(|b| spent > b);

        let chips: Vec<_> = chip_states
            .into_iter()
            .zip(chip_hovers)
            .map(|((label, state, count), (fade, listener))| {
                let active = self.filter == state;
                let filter = self.on_filter.clone();
                h_flex()
                    .id(child_id(format!(
                        "filter-{}",
                        state.map(|s| s.word()).unwrap_or("all")
                    )))
                    .gap_1p5()
                    .h(px(26.))
                    .px_2p5()
                    .rounded_full()
                    .bg(hover_wash(fade, cx))
                    .when(active, |this| this.bg(raised))
                    .pressable(true)
                    .on_hover(listener)
                    .text_xs()
                    .text_color(if active { ink } else { quiet })
                    .role(Role::Button)
                    .aria_label(format!("{label}, {count}"))
                    .aria_selected(active)
                    .on_click(move |_, window, cx| {
                        if let Some(filter) = &filter {
                            filter(state, window, cx);
                        }
                    })
                    .child(label)
                    .child(
                        div()
                            .font_family(mono.clone())
                            .text_color(quiet)
                            .child(count.to_string()),
                    )
            })
            .collect();

        let tiles: Vec<_> = shown
            .iter()
            .zip(tile_hovers)
            .zip(levels)
            .enumerate()
            .map(|(n, ((agent, (fade, listener)), level))| {
                let waiting = agent.state == FleetState::Waiting;
                let tile = v_flex()
                    .id(child_id(format!("tile-{}", agent.id)))
                    .relative()
                    .h_full()
                    .min_h(px(160.))
                    .overflow_hidden()
                    .p(px(14.))
                    .rounded(px(16.))
                    .bg(raised)
                    .role(Role::Group)
                    .aria_label(format!(
                        "{}, {}, {}%",
                        agent.name,
                        agent.state.word(),
                        (super::parts::level(agent) * 100.).round() as u32
                    ))
                    .on_hover(listener)
                    .child(level)
                    .child(
                        h_flex()
                            .relative()
                            .items_start()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .min_w_0()
                                    .text_sm()
                                    .font_weight(isonomic_ui::FontWeight::MEDIUM)
                                    .child(agent.name.clone()),
                            )
                            .child(state_pill(agent.state, cx)),
                    )
                    .child(
                        div()
                            .relative()
                            .mt_1()
                            .line_clamp(2)
                            .text_size(px(13.))
                            .text_color(quiet)
                            .child(agent.task.clone()),
                    )
                    .child(
                        v_flex()
                            .relative()
                            .mt_auto()
                            .pt_4()
                            .child(ticker(
                                child_id(format!("ticker-{}", agent.id)),
                                agent.live.as_ref(),
                                cx,
                            ))
                            .child(
                                h_flex()
                                    .mt_2()
                                    .h(px(28.))
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_family(mono.clone())
                                            .text_xs()
                                            .text_color(quiet)
                                            .child(figures(agent)),
                                    )
                                    .child(
                                        div()
                                            .opacity(if waiting { 1. } else { fade })
                                            .child(actions(&self.id, agent, &self.on_action, cx)),
                                    ),
                            ),
                    );
                if still {
                    tile.into_any_element()
                } else {
                    let delay = STAGGER_MS * n as u64;
                    tile.with_animation(
                        child_id(format!("tile-in-{}", agent.id)),
                        Animation::new(Duration::from_millis(ENTER_MS + delay)),
                        move |this, t| {
                            let e = staggered(t, delay);
                            this.top(px(6. * (1. - e))).opacity(e)
                        },
                    )
                    .into_any_element()
                }
            })
            .collect();

        let spend = match self.budget_cents {
            Some(budget) => format!("{} of {}", dollars(spent), dollars(budget)),
            None => dollars(spent),
        };

        shell(cx)
            .id(self.id.clone())
            .role(Role::Region)
            .aria_label(self.title.clone())
            .text_body()
            .text_color(ink)
            .child(shell_header(
                None,
                self.title.clone(),
                Some(dock_summary(&self.agents).into_any_element()),
                Some(
                    div()
                        .font_family(mono)
                        .text_xs()
                        .text_color(if over_budget { danger } else { quiet })
                        .child(spend)
                        .into_any_element(),
                ),
                cx,
            ))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_0p5()
                    .px(px(2.))
                    .pb(px(6.))
                    .children(chips),
            )
            .map(|this| {
                if shown.is_empty() {
                    this.child(
                        panel(cx)
                            .py_6()
                            .text_center()
                            .text_color(quiet)
                            .child("No assistants in this state."),
                    )
                } else {
                    this.child(div().grid().grid_cols(2).gap(px(6.)).children(tiles))
                }
            })
            .refine_style(&self.style)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_tiles_wait_their_turn() {
        assert_eq!(staggered(0., 0), 0.);
        assert_eq!(staggered(1., 0), 1.);
        // Halfway through a run with a long wait, the tile hasn't started.
        assert_eq!(staggered(0.2, 200), 0.);
        assert_eq!(staggered(1., 200), 1.);
    }
}
