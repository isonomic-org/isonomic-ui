// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The framed bar: the message in a panel inside a shell, sliding in from
//! the side a switch came from, over a footer with the switcher, the
//! version's name and the actions, or with the versions drawn as branches
//! off the conversation.

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::Button as Pressable;
use isonomic_ui::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, look, v_flex};
use isonomic_ui::{
    AnyElement, App, ElementId, Entity, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px, relative,
};

use super::branches::{self, SwapDirection, swap_in};
use super::state::BarState;
use super::{MessageActionBar, VersionHandler};
use crate::common::{faded, panel, shell};

/// Height of one branch row in the map.
const ROW: f32 = 28.;

/// What the frame needs from the bar's own drawing.
pub(super) struct FrameState {
    pub(super) version: usize,
    pub(super) count: usize,
    pub(super) direction: SwapDirection,
    pub(super) swaps: usize,
    pub(super) map_focus: FocusHandle,
    pub(super) bar_state: Entity<BarState>,
}

/// A dot on the map: large for a version, small for a turn.
fn dot(on: bool, large: bool, ink: Hsla) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(if large { 10. } else { 6. }))
        .rounded_full()
        .bg(if on { ink } else { ink.opacity(0.2) })
}

/// A short line between dots.
fn link(on: bool, ink: Hsla) -> impl IntoElement {
    div()
        .flex_none()
        .w(px(10.))
        .h(px(1.))
        .bg(ink.opacity(if on { 0.6 } else { 0.15 }))
}

/// Switch the bar to `to`, closing any open feedback row.
fn switch(
    state: &Entity<BarState>,
    handler: &Option<VersionHandler>,
    to: usize,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, cx| {
        state.version = to;
        state.row_open = false;
        cx.notify();
    });
    if let Some(handler) = handler {
        handler(to, window, cx);
    }
}

impl MessageActionBar {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn frame(
        self,
        message: AnyElement,
        pager: Option<AnyElement>,
        actions: AnyElement,
        at: FrameState,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let child_id = |name: String| ElementId::NamedChild(self.id.clone().into(), name.into());
        let still = cx.reduce_motion();
        let hovers: Vec<_> = (0..at.count)
            .map(|n| look::tracked_hover(child_id(format!("branch-hover-{n}")), true, window, cx))
            .collect();
        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let label = |n: usize| self.branch_labels.get(n).cloned();

        let body = v_flex()
            .when_some(self.edited_prompt.clone(), |this, prompt| {
                this.child(
                    h_flex()
                        .items_start()
                        .gap_2()
                        .mb(px(10.))
                        .px_3()
                        .py_2()
                        .rounded(px(12.))
                        .bg(look::ink::wash_strong(cx))
                        .text_size(px(13.))
                        .text_color(quiet)
                        .child(
                            div()
                                .pt(px(2.))
                                .child(Icon::new(CatalogIcon::Edit).size(px(14.))),
                        )
                        .child(div().flex_1().min_w_0().child(prompt)),
                )
            })
            .child(
                div()
                    .text_size(px(15.))
                    .line_height(relative(1.625))
                    .child(message),
            );
        // The message slides in from the side the switch came from.
        let body = swap_in(
            child_id(format!("message-swap-{}", at.swaps)),
            at.direction,
            still,
            body,
        );

        let footer = if self.branch_map {
            let state = at.bar_state.clone();
            let handler = self.on_version_change.clone();
            let (version, count) = (at.version, at.count);
            let rows: Vec<_> = (0..count)
                .zip(hovers)
                .map(|(n, (fade, listener))| {
                    let on = n == version;
                    let state = state.clone();
                    let handler = handler.clone();
                    let words = branches::dot_words(n, label(n).as_deref(), on);
                    let after = self.turns_after.get(n).copied().unwrap_or(0);
                    Pressable::new(child_id(format!("branch-row-{n}")))
                        .role(Role::RadioButton)
                        .accessibility_label(words)
                        .selected(on)
                        .on_hover(listener)
                        .on_click(move |_, window, cx| {
                            if n != version {
                                switch(&state, &handler, n, window, cx);
                            }
                        })
                        .cursor_pointer()
                        .h(px(ROW))
                        .min_w_0()
                        .items_center()
                        .justify_start()
                        .pr(px(10.))
                        .rounded_full()
                        .bg(faded(ink.opacity(0.04), fade))
                        .child(link(on, ink))
                        .child(dot(on, true, ink))
                        .children(
                            (0..after)
                                .map(|_| h_flex().child(link(on, ink)).child(dot(on, false, ink))),
                        )
                        .child(
                            div()
                                .ml(px(10.))
                                .truncate()
                                .text_size(px(13.))
                                .text_color(if on { ink } else { look::mix(quiet, ink, fade) })
                                .child(
                                    label(n).unwrap_or_else(|| format!("Version {}", n + 1).into()),
                                ),
                        )
                })
                .collect();
            let step = {
                let state = state.clone();
                let handler = handler.clone();
                move |event: &isonomic_ui::KeyDownEvent, window: &mut Window, cx: &mut App| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let Some(to) = branches::map_step(version, count, &event.keystroke.key) else {
                        return;
                    };
                    cx.stop_propagation();
                    if to != version {
                        switch(&state, &handler, to, window, cx);
                    }
                }
            };
            h_flex()
                .items_start()
                .gap_3()
                .px_3()
                .pt_3()
                .pb_2()
                .child(
                    h_flex()
                        .min_w_0()
                        .items_start()
                        .child(
                            h_flex()
                                .h(px(ROW))
                                .flex_none()
                                .child(
                                    Icon::new(CatalogIcon::Branch)
                                        .size(px(14.))
                                        .text_color(quiet)
                                        .mr_2(),
                                )
                                .children((0..self.turns_before).map(|_| {
                                    h_flex().child(dot(true, false, ink)).child(link(true, ink))
                                })),
                        )
                        .child(
                            v_flex()
                                .id(child_id("branches".into()))
                                .track_focus(&at.map_focus)
                                .role(Role::RadioGroup)
                                .aria_label(branches::map_words(
                                    version,
                                    count,
                                    label(version).as_deref(),
                                ))
                                .on_key_down(step)
                                .relative()
                                .min_w_0()
                                .items_start()
                                // The fork: a stem from the first branch to the last.
                                .when(count > 1, |this| {
                                    this.child(
                                        div()
                                            .absolute()
                                            .left_0()
                                            .top(px(ROW / 2.))
                                            .w(px(1.))
                                            .h(px((count - 1) as f32 * ROW))
                                            .bg(ink.opacity(0.15)),
                                    )
                                })
                                .children(rows),
                        ),
                )
                .child(div().flex_1())
                .child(actions)
        } else {
            h_flex()
                .gap_2()
                .px_2()
                .pt(px(6.))
                .pb(px(2.))
                .children(pager)
                .when_some(label(at.version), |this, name| {
                    this.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.))
                            .text_color(ink)
                            .child(name),
                    )
                })
                .child(div().flex_1())
                .child(actions)
        };

        shell(cx)
            .id(child_id("frame".into()))
            .role(Role::Region)
            .aria_label(SharedString::from("Response versions"))
            .max_w(px(576.))
            .text_color(ink)
            .child(panel(cx).px_4().py(px(14.)).overflow_hidden().child(body))
            .child(footer)
            .refine_style(&self.style)
            .into_any_element()
    }
}
