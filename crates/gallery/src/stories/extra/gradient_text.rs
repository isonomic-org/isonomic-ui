// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for gradient text.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render,
    Styled as _, Window, div, hsla, px,
};
use isonomic_ui_extra::gradient_text::GradientText;

/// A hero line with one highlighted word, a still copy without the sweep,
/// and custom colours.
pub struct GradientTextStory;

impl GradientTextStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self)
    }
}

impl Story for GradientTextStory {
    fn title() -> &'static str {
        "Gradient text"
    }

    fn description() -> &'static str {
        "A word filled with a slow, flowing gradient that sweeps in from the left the first time it is shown."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for GradientTextStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = cx.theme().foreground;
        let hero = |id: &'static str, word: &'static str, sweep: bool| {
            h_flex()
                .flex_wrap()
                .gap_x(px(12.))
                .text_size(px(40.))
                .line_height(px(48.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child("Tools that feel")
                .child(GradientText::new(id, word).sweep(sweep))
        };
        v_flex()
            .gap_8()
            .child(hero("gradient-sweep", "alive.", true))
            .child(hero("gradient-still", "effortless.", false))
            .child(
                div()
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(
                        GradientText::new("gradient-custom", "Ship on Friday")
                            .colors([
                                hsla(0.08, 0.9, 0.55, 1.),
                                hsla(0.95, 0.75, 0.55, 1.),
                                hsla(0.13, 0.95, 0.6, 1.),
                            ])
                            .speed(5.)
                            .sweep(false),
                    ),
            )
    }
}
