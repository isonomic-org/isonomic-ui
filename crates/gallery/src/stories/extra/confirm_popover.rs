// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the confirm popover.

use crate::Story;
use isonomic_ui::component::{
    ActiveTheme as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
};
use isonomic_ui::{
    Anchor, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    Styled as _, Window, div,
};
use isonomic_ui_extra::confirm_popover::ConfirmPopover;

/// Confirming a destructive and an ordinary action on a draft invoice.
pub struct ConfirmPopoverStory {
    last: &'static str,
}

impl ConfirmPopoverStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            last: "Nothing done yet",
        })
    }
}

impl Story for ConfirmPopoverStory {
    fn title() -> &'static str {
        "Confirm popover"
    }

    fn description() -> &'static str {
        "A small question anchored to the button that asked it, answered with Cancel or the action, without a full dialog."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for ConfirmPopoverStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let delete = cx.entity();
        let send = cx.entity();
        v_flex()
            .gap_4()
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        ConfirmPopover::new(
                            "delete-draft",
                            Button::new("delete-trigger")
                                .small()
                                .danger()
                                .label("Delete draft"),
                            "Delete draft INV-204?",
                        )
                        .description("The draft and its notes are removed. This cannot be undone.")
                        .confirm_label("Delete")
                        .destructive()
                        .on_confirm(move |_, cx| {
                            delete.update(cx, |this, cx| {
                                this.last = "Draft deleted";
                                cx.notify();
                            })
                        }),
                    )
                    .child(
                        ConfirmPopover::new(
                            "send-invoice",
                            Button::new("send-trigger")
                                .small()
                                .primary()
                                .label("Send to client"),
                            "Send INV-204 to Northgate Books?",
                        )
                        .description("They get an email with the invoice attached.")
                        .confirm_label("Send")
                        .anchor(Anchor::TopLeft)
                        .on_confirm(move |_, cx| {
                            send.update(cx, |this, cx| {
                                this.last = "Invoice sent";
                                cx.notify();
                            })
                        }),
                    ),
            )
            .child(div().text_xs().text_color(quiet).child(self.last))
    }
}
