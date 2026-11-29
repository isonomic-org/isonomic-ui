// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The dock: a row of round avatars, each filled to its level and badged
//! with its state, that expands into a strip for the one picked.

use std::{rc::Rc, time::Duration};

use isonomic_ui::base::Button as Pressable;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _, ThemeStyled as _, h_flex, look,
    spinner::Spinner, v_flex,
};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};

use super::parts::{actions, figures, level_disc, level_fill, state_look, state_pill, ticker};
use super::{MultiAgentDashboard, dock_step, dock_summary, pill_words};
use crate::common::{faded, panel, shell};

/// How long the strip's contents take to settle when the pick changes.
const SWAP: Duration = Duration::from_millis(200);

/// Up to two initials from a name: "Payables assistant" is "PA".
pub(super) fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|w| w.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

/// The keyed focus state of the dock's avatars.
#[derive(Default)]
struct DockUi {
    handles: Vec<FocusHandle>,
    hovered: Option<usize>,
}

impl MultiAgentDashboard {
    /// The row of avatars and, below it, the one assistant it expands into.
    pub(super) fn dock(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let still = cx.reduce_motion();
        let child_id = |name: String| ElementId::NamedChild(self.id.clone().into(), name.into());

        let count = self.agents.len();
        let ui = window.use_keyed_state(child_id("dock".into()), cx, |_, _| DockUi::default());
        ui.update(cx, |ui, cx| {
            while ui.handles.len() < count {
                ui.handles.push(cx.focus_handle());
            }
        });
        let (handles, hovered) = {
            let ui = ui.read(cx);
            (Rc::new(ui.handles.clone()), ui.hovered)
        };
        let expanded_at = self
            .expanded
            .as_ref()
            .and_then(|id| self.agents.iter().position(|a| &a.id == id));
        let expand = self.on_expand.clone();

        // Eased values first, before the theme is borrowed.
        let fades: Vec<(f32, f32)> = self
            .agents
            .iter()
            .enumerate()
            .map(|(n, agent)| {
                let hover = look::hover_fade(
                    child_id(format!("avatar-hover-{}", agent.id)),
                    hovered == Some(n),
                    window,
                    cx,
                );
                let picked = look::hover_fade(
                    child_id(format!("avatar-picked-{}", agent.id)),
                    expanded_at == Some(n),
                    window,
                    cx,
                );
                (hover, picked)
            })
            .collect();
        let levels: Vec<AnyElement> = self
            .agents
            .iter()
            .map(|agent| {
                level_disc(
                    child_id(format!("avatar-level-{}", agent.id)),
                    agent,
                    window,
                    cx,
                )
            })
            .collect();
        let strip_level = expanded_at.map(|n| {
            level_fill(
                child_id("strip-level".into()),
                &self.agents[n],
                true,
                px(16.),
                window,
                cx,
            )
        });

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let inset = theme.background;
        let raised = theme.popover;
        let mono = theme.mono_font_family.clone();

        let avatars: Vec<_> = self
            .agents
            .iter()
            .zip(fades)
            .zip(levels)
            .enumerate()
            .map(|(n, ((agent, (hover, picked)), level))| {
                let look = state_look(agent.state, cx);
                let is_open = expanded_at == Some(n);
                let focused = handles[n].is_focused(window);
                let badge_mark = match look.icon {
                    Some(icon) => Icon::new(icon)
                        .size(px(10.))
                        .text_color(look.badge_ink)
                        .into_any_element(),
                    None => Spinner::new()
                        .color(look.badge_ink)
                        .with_size(px(10.))
                        .into_any_element(),
                };
                Pressable::new(child_id(format!("avatar-{}", agent.id)))
                    .track_focus(&handles[n])
                    .selected(is_open)
                    .role(Role::Tab)
                    .accessibility_label(pill_words(agent, is_open))
                    .on_hover({
                        let ui = ui.clone();
                        move |over, _, cx| {
                            ui.update(cx, |ui, cx| {
                                if *over {
                                    ui.hovered = Some(n);
                                } else if ui.hovered == Some(n) {
                                    ui.hovered = None;
                                }
                                cx.notify();
                            })
                        }
                    })
                    .on_click({
                        let expand = expand.clone();
                        let id = agent.id.clone();
                        move |_, window, cx| {
                            if let Some(expand) = &expand {
                                expand((!is_open).then_some(&id), window, cx);
                            }
                        }
                    })
                    .relative()
                    .flex_none()
                    .p_1()
                    .rounded_full()
                    .cursor_pointer()
                    // The raised disc behind the pick fades in; a hover washes.
                    .bg(faded(look::ink::wash(cx), hover * (1. - picked)))
                    .when(picked > 0.01, |this| this.bg(faded(raised, picked)))
                    .when(focused, |this| this.focus_ring_style(window, cx))
                    .child(
                        div()
                            .relative()
                            .size(px(40.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .rounded_full()
                            .bg(inset)
                            .child(level)
                            .child(
                                div()
                                    .relative()
                                    .text_xs()
                                    .font_weight(isonomic_ui::FontWeight::MEDIUM)
                                    .child(initials(&agent.name)),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(2.))
                            .bottom(px(2.))
                            .size(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(look.badge)
                            .child(badge_mark),
                    )
            })
            .collect();

        let strip = expanded_at.zip(strip_level).map(|(n, level)| {
            let agent = &self.agents[n];
            let body = v_flex()
                .relative()
                .child(
                    h_flex()
                        .items_start()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .font_weight(isonomic_ui::FontWeight::MEDIUM)
                                .child(agent.name.clone()),
                        )
                        .child(state_pill(agent.state, cx)),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .truncate()
                        .text_size(px(13.))
                        .text_color(quiet)
                        .child(agent.task.clone()),
                )
                .child(
                    h_flex()
                        .mt_3()
                        .gap_3()
                        .child(div().flex_1().min_w_0().child(ticker(
                            child_id(format!("strip-ticker-{}", agent.id)),
                            agent.live.as_ref(),
                            cx,
                        )))
                        .child(
                            div()
                                .flex_none()
                                .font_family(mono.clone())
                                .text_xs()
                                .text_color(quiet)
                                .child(figures(agent)),
                        )
                        .child(actions(&self.id, agent, &self.on_action, cx)),
                )
                .when(!agent.activity.is_empty(), |this| {
                    this.child(
                        v_flex()
                            .id(child_id(format!("strip-steps-{}", agent.id)))
                            .role(Role::List)
                            .aria_label(format!("Recent steps of {}", agent.name))
                            .mt_3()
                            .gap_1()
                            .text_xs()
                            .children(agent.activity.iter().map(|(when, what)| {
                                h_flex()
                                    .gap_3()
                                    .child(
                                        div()
                                            .flex_none()
                                            .w(px(40.))
                                            .font_family(mono.clone())
                                            .text_color(quiet)
                                            .child(when.clone()),
                                    )
                                    .child(div().flex_1().min_w_0().truncate().child(what.clone()))
                            })),
                    )
                });
            let body = if still {
                body.into_any_element()
            } else {
                body.with_animation(
                    child_id(format!("strip-in-{}", agent.id)),
                    Animation::new(SWAP),
                    |this, t| {
                        let e = 1. - (1. - t).powi(3);
                        this.top(px(8. * (1. - e))).opacity(e)
                    },
                )
                .into_any_element()
            };
            panel(cx)
                .id(child_id(format!("strip-{}", agent.id)))
                .role(Role::TabPanel)
                .aria_label(format!(
                    "{}, {}, {}",
                    agent.name,
                    agent.state.word().to_lowercase(),
                    agent.task
                ))
                .relative()
                .mt_1()
                .overflow_hidden()
                .p(px(14.))
                .child(level)
                .child(body)
        });

        shell(cx)
            .id(self.id.clone())
            .text_body()
            .text_color(ink)
            .on_key_down({
                let expand = expand.clone();
                let open = expanded_at.is_some();
                let ids: Vec<_> = self.agents.iter().map(|a| a.id.clone()).collect();
                move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if key == "escape" && open {
                        if let Some(expand) = &expand {
                            expand(None, window, cx);
                        }
                        if let Some(at) = expanded_at
                            && let Some(handle) = handles.get(at)
                        {
                            handle.focus(window, cx);
                        }
                        cx.stop_propagation();
                        return;
                    }
                    let Some(current) = handles.iter().position(|h| h.is_focused(window)) else {
                        return;
                    };
                    if let Some(next) = dock_step(current, handles.len(), key) {
                        // Arrows move the pick along with the focus.
                        handles[next].focus(window, cx);
                        if let Some(expand) = &expand {
                            expand(ids.get(next), window, cx);
                        }
                        cx.stop_propagation();
                    }
                }
            })
            .child(
                h_flex()
                    .id(child_id("dock-row".into()))
                    .role(Role::TabList)
                    .aria_label(format!("{}: {}", self.title, dock_summary(&self.agents)))
                    .flex_wrap()
                    .gap_1()
                    .p_1()
                    .children(avatars),
            )
            .children(strip)
            .refine_style(&self.style)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_take_the_first_two_words() {
        assert_eq!(initials("Payables assistant"), "PA");
        assert_eq!(initials("Reconciler"), "R");
        assert_eq!(initials("bank card matcher"), "BC");
        assert_eq!(initials(""), "");
    }
}
