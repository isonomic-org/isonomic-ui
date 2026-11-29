// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the crossfade.

use crate::Story;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::{ActiveTheme as _, TextRole as _, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div, px,
};
use isonomic_ui_extra::crossfade::{Crossfade, Morph};

const TIPS: [&str; 3] = [
    "Press the slash key anywhere to search.",
    "Drag a file onto a chat to attach it. Several at once work too, and each shows a preview you can remove before sending.",
    "Hold Shift to pick a range.",
];

/// A save button whose label swaps and whose width glides, and a tip card
/// whose height glides between tips of different length.
pub struct CrossfadeStory {
    save: usize,
    tip: usize,
}

impl CrossfadeStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { save: 0, tip: 0 })
    }
}

impl Story for CrossfadeStory {
    fn title() -> &'static str {
        "Crossfade"
    }

    fn description() -> &'static str {
        "Swaps content in place: the old copy fades out as the new one fades in, while the box glides to the new size."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for CrossfadeStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let label = ["Save", "Saving…", "Saved"][self.save];
        let view = cx.entity();
        let tips = view.clone();
        v_flex()
            .gap_6()
            .child(
                h_flex().child(
                    Button::new("crossfade-save")
                        .primary()
                        .child(
                            Crossfade::new("crossfade-save-label", label, |key, _, _| {
                                div().child(key.clone()).into_any_element()
                            })
                            .morph(Morph::Both),
                        )
                        .on_click(move |_, _, cx| {
                            view.update(cx, |this, cx| {
                                this.save = (this.save + 1) % 3;
                                cx.notify();
                            })
                        }),
                ),
            )
            .child(
                v_flex()
                    .w(px(320.))
                    .gap_3()
                    .p_4()
                    .rounded(px(12.))
                    .border_1()
                    .border_color(theme.border)
                    .child(Crossfade::new(
                        "crossfade-tip",
                        TIPS[self.tip],
                        |key, _, _| div().text_body().child(key.clone()).into_any_element(),
                    ))
                    .child(
                        h_flex().child(
                            Button::new("crossfade-next")
                                .ghost()
                                .label("Next tip")
                                .on_click(move |_, _, cx| {
                                    tips.update(cx, |this, cx| {
                                        this.tip = (this.tip + 1) % TIPS.len();
                                        cx.notify();
                                    })
                                }),
                        ),
                    ),
            )
    }
}
