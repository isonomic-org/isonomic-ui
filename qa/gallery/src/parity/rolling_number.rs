// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rolling numbers with the reference's sample data, held at the reference's
//! starting value: a token count and a currency amount, each over a caption.

use isonomic_ui::component::{ActiveTheme as _, rolling_number::RollingNumber, v_flex};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, FontWeight, IntoElement, ParentElement as _, Render,
    Styled as _, Window, div, px,
};

struct Fixture {
    currency: bool,
}

pub fn tokens(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { currency: false }).into()
}

pub fn currency(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Fixture { currency: true }).into()
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (value, caption) = if self.currency {
            ("$125.20", "spent this month")
        } else {
            ("48.2k", "of 200k tokens")
        };
        let number = RollingNumber::new("value", value)
            .text_size(px(36.))
            .font_weight(FontWeight::MEDIUM);
        let number = if self.currency {
            number
        } else {
            number.font_family(cx.theme().mono_font_family.clone())
        };
        v_flex().items_center().gap_1().child(number).child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(caption),
        )
    }
}
