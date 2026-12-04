// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the transfer list.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div,
};
use isonomic_ui_extra::transfer_list::{TransferItem, TransferList};

/// Choosing who can approve invoices.
pub struct TransferListStory {
    chosen: Vec<SharedString>,
}

impl TransferListStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            chosen: vec!["amara".into(), "owner".into()],
        })
    }
}

impl Story for TransferListStory {
    fn title() -> &'static str {
        "Transfer list"
    }

    fn description() -> &'static str {
        "Two lists side by side, the items to choose from and the items chosen, with buttons that move the checked items between them."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for TransferListStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let people = vec![
            TransferItem::new("owner", "Account owner")
                .detail("Always approves")
                .disabled(true),
            TransferItem::new("amara", "Amara Okafor").detail("Finance lead"),
            TransferItem::new("bilal", "Bilal Haddad").detail("Controller"),
            TransferItem::new("chen", "Chen Wei").detail("Accounts payable"),
            TransferItem::new("dana", "Dana Kowalski").detail("Operations"),
            TransferItem::new("eli", "Eli Navarro").detail("Contractor"),
        ];
        let view = cx.entity();
        v_flex()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .text_color(quiet)
                    .child("Who can approve invoices over the limit"),
            )
            .child(
                TransferList::new("approvers", people, self.chosen.clone())
                    .titles("Team", "Approvers")
                    .list_height(220.)
                    .on_change(move |chosen, _, cx| {
                        view.update(cx, |this, cx| {
                            this.chosen = chosen;
                            cx.notify();
                        })
                    }),
            )
    }
}
