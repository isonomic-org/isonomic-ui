// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the Isonomic mark and its intro.

use crate::{Story, section};
use isonomic_ui::component::{ActiveTheme as _, TextRole as _, button::Button, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render,
    Styled as _, Window, div, px,
};
use isonomic_ui_extra::isonomic_mark::{IsonomicMark, IsonomicMarkIntro, LAST_FRAME};

/// The still mark at three sizes, frames of its intro, and the intro
/// playing, with a button to play it again.
pub struct IsonomicMarkStory {
    plays: usize,
}

impl IsonomicMarkStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { plays: 0 })
    }
}

impl Story for IsonomicMarkStory {
    fn title() -> &'static str {
        "Isonomic Mark"
    }

    fn description() -> &'static str {
        "The Isonomic mark at any size in the theme's ink, and its intro, which plays once and ends on the still mark."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for IsonomicMarkStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let caption = |text: String| div().text_caption().text_color(quiet).child(text);
        let frames = [0., 10., 20., 30., 45., 60., 75., LAST_FRAME];

        v_flex()
            .gap_6()
            .child(
                section("Still, at 16, 32 and 96px").child(
                    h_flex()
                        .gap_8()
                        .items_end()
                        .child(IsonomicMark::new().size(px(16.)))
                        .child(IsonomicMark::new())
                        .child(IsonomicMark::new().size(px(96.))),
                ),
            )
            .child(
                section("Frames of the intro").child(h_flex().gap_6().children(
                    frames.into_iter().map(|frame| {
                        v_flex()
                            .gap_3()
                            .items_center()
                            .child(IsonomicMark::new().size(px(48.)).frame(frame))
                            .child(caption(format!("frame {frame}")))
                    }),
                )),
            )
            .child(
                section("The intro").child(
                    v_flex()
                        .gap_4()
                        .items_start()
                        .child(
                            div().p(px(48.)).child(
                                IsonomicMarkIntro::new(ElementId::NamedInteger(
                                    "isonomic-mark-intro".into(),
                                    self.plays as u64,
                                ))
                                .size(px(120.)),
                            ),
                        )
                        .child(
                            Button::new("replay")
                                .label("Play again")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.plays += 1;
                                    cx.notify();
                                })),
                        ),
                ),
            )
    }
}
