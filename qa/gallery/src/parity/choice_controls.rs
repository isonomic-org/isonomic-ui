// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Switches, checkboxes and radios with the reference's sample data: a bare
//! row of each in every state, and a labelled settings panel.

use isonomic_ui::component::{
    Disableable as _, checkbox::Checkbox, h_flex, radio::Radio, radio::RadioGroup, switch::Switch,
    v_flex,
};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window, px,
};
use isonomic_ui_extra::card::Card;

struct Fixture {
    labels: bool,
    switches: [bool; 2],
    checks: [bool; 3],
    mixed: bool,
    size: Option<usize>,
    web: bool,
    remember: bool,
    effort: Option<usize>,
}

pub fn states(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture::new(false)).into()
}

pub fn labels(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture::new(true)).into()
}

impl Fixture {
    fn new(labels: bool) -> Self {
        Self {
            labels,
            switches: [false, true],
            checks: [false, true, true],
            mixed: true,
            size: Some(1),
            web: true,
            remember: true,
            effort: Some(1),
        }
    }

    fn panel(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        Card::new("settings").max_w(px(384.)).child(
            v_flex()
                .gap_4()
                .child(
                    // The reference's line under the label, "Let the agent
                    // browse while it answers", has no place on our switch.
                    Switch::new("web")
                        .label("Web search")
                        .checked(self.web)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.web = *on;
                            cx.notify();
                        })),
                )
                .child(
                    Checkbox::new("remember")
                        .label("Remember this choice")
                        .checked(self.remember)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.remember = *on;
                            cx.notify();
                        })),
                )
                .child(
                    RadioGroup::vertical("effort")
                        .child(Radio::new("low").label("Low"))
                        .child(Radio::new("medium").label("Medium"))
                        .child(Radio::new("high").label("High"))
                        .selected_index(self.effort)
                        .on_click(cx.listener(|this, ix: &usize, _, cx| {
                            this.effort = Some(*ix);
                            cx.notify();
                        })),
                ),
        )
    }
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.labels {
            return v_flex().items_center().child(self.panel(cx));
        }
        let switches = ["Off", "On"].into_iter().enumerate().map(|(ix, name)| {
            Switch::new(("switch", ix))
                .accessibility_label(name)
                .checked(self.switches[ix])
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    this.switches[ix] = *on;
                    cx.notify();
                }))
        });
        let checks = ["Unchecked", "Checked"]
            .into_iter()
            .enumerate()
            .map(|(ix, name)| {
                Checkbox::new(("check", ix))
                    .accessibility_label(name)
                    .checked(self.checks[ix])
                    .on_click(cx.listener(move |this, on: &bool, _, cx| {
                        this.checks[ix] = *on;
                        cx.notify();
                    }))
            });
        v_flex()
            .items_center()
            .gap_6()
            .child(
                h_flex().items_center().gap_4().children(switches).child(
                    Switch::new("switch-disabled")
                        .accessibility_label("Disabled")
                        .checked(true)
                        .disabled(true),
                ),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_4()
                    .children(checks)
                    .child(
                        Checkbox::new("check-mixed")
                            .accessibility_label("Mixed")
                            .checked(self.checks[2])
                            .indeterminate(self.mixed)
                            .on_click(cx.listener(|this, on: &bool, _, cx| {
                                this.checks[2] = *on;
                                this.mixed = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("check-disabled")
                            .accessibility_label("Disabled")
                            .disabled(true),
                    ),
            )
            .child(
                RadioGroup::horizontal("size")
                    .child(Radio::new("s").accessibility_label("Small"))
                    .child(Radio::new("m").accessibility_label("Medium"))
                    .child(Radio::new("l").accessibility_label("Large"))
                    .selected_index(self.size)
                    .on_click(cx.listener(|this, ix: &usize, _, cx| {
                        this.size = Some(*ix);
                        cx.notify();
                    })),
            )
    }
}
