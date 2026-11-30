// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cards with the reference's sample data: one card with a header, a panel
//! holding an inset and a footer line, and three header-only cards.

use isonomic_ui::assets::IconName;
use isonomic_ui::component::{ActiveTheme as _, Icon, v_flex};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div, px,
};
use isonomic_ui_extra::card::{Card, CardFooter, CardHeader};
use isonomic_ui_extra::common::Tone;
use isonomic_ui_extra::status_badge::StatusBadge;

struct Fixture {
    headers: bool,
}

pub fn default(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { headers: false }).into()
}

pub fn headers(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { headers: true }).into()
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let column = v_flex().w_full().max_w(px(448.)).gap_3();
        if self.headers {
            let filler = || div().h(px(56.));
            return column
                .child(
                    Card::new("permissions")
                        .header(
                            CardHeader::new()
                                .icon(Icon::new(IconName::Security))
                                .title("Permission requests")
                                .action(div().text_sm().text_color(quiet).child("4 waiting")),
                        )
                        .child(filler()),
                )
                .child(
                    Card::new("rate-limits")
                        .header(
                            CardHeader::new()
                                .icon(Icon::new(IconName::Meter))
                                .title("Rate limits")
                                .description("opus-5.5 · Tier 3")
                                .action(StatusBadge::new("healthy", "Healthy").tone(Tone::Success)),
                        )
                        .child(filler()),
                )
                .child(
                    Card::new("no-icon")
                        .header(
                            CardHeader::new()
                                .title("No icon")
                                .description("The title lines up with panel content"),
                        )
                        .child(filler()),
                );
        }
        column.child(
            Card::new("shell")
                .header(
                    CardHeader::new()
                        .icon(Icon::new(IconName::Brainstorm))
                        .title("Shell")
                        .description("Headers and footers sit in its padding"),
                )
                .child(
                    v_flex()
                        .child(div().text_sm().child("Panel"))
                        .child(
                            div()
                                .mb_3()
                                .text_sm()
                                .text_color(quiet)
                                .child("Main content, one step lighter or darker than the shell."),
                        )
                        .child(
                            div()
                                .px_3p5()
                                .py_3()
                                .rounded(cx.theme().radius)
                                .bg(cx.theme().muted)
                                .font_family(cx.theme().mono_font_family.clone())
                                .text_xs()
                                .text_color(quiet)
                                .child("Inset — code, payloads and details, one level deeper"),
                        ),
                )
                .footer(CardFooter::new().child("Footer text lives in the shell too.")),
        )
    }
}
