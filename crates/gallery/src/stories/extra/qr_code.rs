// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the QR code.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div, px,
};
use isonomic_ui_extra::qr_code::{EcLevel, QrCode};

/// Pairing a phone with the desktop app, and a sign-in link.
pub struct QrCodeStory {
    copies: usize,
}

impl QrCodeStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { copies: 0 })
    }
}

impl Story for QrCodeStory {
    fn title() -> &'static str {
        "QR code"
    }

    fn description() -> &'static str {
        "A square code a phone camera reads, for sharing a link, pairing a device or a sign-in code."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for QrCodeStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let view = cx.entity();
        let tile = |code: QrCode, caption: String| {
            v_flex()
                .items_center()
                .gap_2()
                .child(code)
                .child(div().text_xs().text_color(quiet).child(caption))
        };
        h_flex()
            .gap_6()
            .items_start()
            .child(tile(
                QrCode::new("pair", "ISONOMIC-PAIR:4F7Q9KD2")
                    .label("Pairing code")
                    .side(px(176.)),
                "Pairing code, medium correction".into(),
            ))
            .child(tile(
                QrCode::new("link", "https://isonomic.com/invite/team-ledger")
                    .label("Invite link")
                    .level(EcLevel::High)
                    .side(px(176.))
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.copies += 1;
                            cx.notify();
                        })
                    }),
                format!("Press to copy the link (copied {} times)", self.copies),
            ))
            .child(tile(
                QrCode::new("small", "0123456789")
                    .label("Order number")
                    .level(EcLevel::Low)
                    .side(px(96.)),
                "Numbers only, low correction".into(),
            ))
    }
}
