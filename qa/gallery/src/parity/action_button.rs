// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Action buttons with the reference's sample data: four emphases and two
//! medium buttons; and, as states, a working button, a disabled one and
//! icon-only buttons.

use isonomic_ui::assets::IconName;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
};
use isonomic_ui_extra::action_button::{ActionButton, ActionEmphasis, ActionState};

struct Fixture {
    states: bool,
}

pub fn emphases(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { states: false }).into()
}

pub fn states(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { states: true }).into()
}

fn button(id: &'static str, label: &'static str, emphasis: ActionEmphasis) -> ActionButton {
    ActionButton::new(id, label).emphasis(emphasis)
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = || h_flex().flex_wrap().items_center().justify_center().gap_2();
        let column = v_flex().items_center().gap_4();
        if self.states {
            return column
                .child(
                    row()
                        .child(
                            button("applying", "Apply", ActionEmphasis::Primary)
                                .words("Applying", "Applied", "Failed")
                                .state(ActionState::Working),
                        )
                        // Our action button has no disabled state; the
                        // reference's disabled secondary is shown idle.
                        .child(button("disabled", "Disabled", ActionEmphasis::Secondary))
                        .child(
                            button("approve", "Approve", ActionEmphasis::Primary)
                                .medium()
                                .icon(IconName::Checkmark),
                        ),
                )
                .child(
                    row()
                        .child(
                            button("retry", "Retry", ActionEmphasis::Secondary)
                                .icon(IconName::Renew)
                                .icon_only(),
                        )
                        .child(
                            button("delete", "Delete", ActionEmphasis::Danger)
                                .icon(IconName::TrashCan)
                                .icon_only(),
                        )
                        .child(
                            button("dismiss", "Dismiss", ActionEmphasis::Ghost)
                                .icon(IconName::Close)
                                .icon_only(),
                        )
                        .child(
                            button("send", "Send", ActionEmphasis::Primary)
                                .medium()
                                .icon(IconName::Send)
                                .icon_only(),
                        ),
                );
        }
        column
            .child(
                row()
                    .child(button("approve", "Approve", ActionEmphasis::Primary))
                    .child(button("deny", "Deny", ActionEmphasis::Secondary))
                    .child(button("cancel", "Cancel", ActionEmphasis::Ghost))
                    .child(
                        button("discard", "Discard", ActionEmphasis::Danger)
                            .icon(IconName::TrashCan),
                    ),
            )
            .child(
                row()
                    .child(
                        button("send", "Send", ActionEmphasis::Primary)
                            .medium()
                            .icon(IconName::Send),
                    )
                    .child(
                        button("secondary-md", "Secondary md", ActionEmphasis::Secondary).medium(),
                    ),
            )
    }
}
