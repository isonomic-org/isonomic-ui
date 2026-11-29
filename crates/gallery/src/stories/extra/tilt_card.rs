// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the tilt card.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, TextRole as _, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render,
    Styled as _, Window, div, px,
};
use isonomic_ui_extra::tilt_card::TiltCard;

/// Two plan cards that lean toward the pointer, one without the glare.
pub struct TiltCardStory;

impl TiltCardStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self)
    }
}

impl Story for TiltCardStory {
    fn title() -> &'static str {
        "Tilt card"
    }

    fn description() -> &'static str {
        "A card that leans toward the pointer, with a glare that follows it and a shadow that swings away, springing back when the pointer leaves."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for TiltCardStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let card = |name: &'static str, price: &'static str, line: &'static str| {
            v_flex()
                .p_6()
                .gap_2()
                .child(
                    div()
                        .text_label()
                        .text_color(theme.muted_foreground)
                        .child(name),
                )
                .child(
                    div()
                        .text_size(px(32.))
                        .line_height(px(40.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.foreground)
                        .child(price),
                )
                .child(
                    div()
                        .text_body()
                        .text_color(theme.muted_foreground)
                        .child(line),
                )
        };
        h_flex()
            .flex_wrap()
            .gap_8()
            .p_4()
            .child(TiltCard::new("tilt-team").w(px(260.)).child(card(
                "Team",
                "$24",
                "Shared projects and review queues for up to ten people.",
            )))
            .child(
                TiltCard::new("tilt-solo")
                    .w(px(260.))
                    .glare(false)
                    .max_tilt(6.)
                    .child(card("Solo", "$8", "Everything one person needs to ship.")),
            )
    }
}
