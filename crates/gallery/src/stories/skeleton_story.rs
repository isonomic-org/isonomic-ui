// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::component::{ActiveTheme as _, ThemeStyled as _, skeleton::Skeleton, v_flex};
use isonomic_ui::{
    App, AppContext, Context, Entity, Focusable, IntoElement, ParentElement, Render, Styled,
    Window, px,
};

use crate::section;

pub struct SkeletonStory {
    focus_handle: isonomic_ui::FocusHandle,
    value: f32,
}

impl super::Story for SkeletonStory {
    fn title() -> &'static str {
        "Skeleton"
    }

    fn description() -> &'static str {
        "Use to show a placeholder while content is loading."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl SkeletonStory {
    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }

    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            value: 50.,
        }
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value;
    }
}

impl Focusable for SkeletonStory {
    fn focus_handle(&self, _: &isonomic_ui::App) -> isonomic_ui::FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for SkeletonStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .items_center()
            .gap_6()
            .child(
                section("Text")
                    .description(
                        "Represents an avatar and text while profile content loads; each line \
                         pulses a moment after the one above.",
                    )
                    .w(px(360.))
                    .child(
                        isonomic_ui::component::h_flex()
                            .w_full()
                            .gap_3()
                            .child(
                                Skeleton::new()
                                    .size_12()
                                    .rounded_full_style(cx)
                                    .loading_label("profile-loading", "Loading the profile"),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_2()
                                    .child(
                                        Skeleton::new().w_full().h_4().rounded(cx.theme().radius),
                                    )
                                    .child(
                                        Skeleton::new()
                                            .stagger(1)
                                            .w_2_3()
                                            .h_4()
                                            .rounded(cx.theme().radius),
                                    ),
                            ),
                    ),
            )
            .child(
                section("List")
                    .description(
                        "Round placeholders hold an avatar's place in each row; under reduced \
                         motion the blocks stay still.",
                    )
                    .w(px(360.))
                    .child(v_flex().w_full().gap_3().children((0..3).map(|ix| {
                        isonomic_ui::component::h_flex()
                            .w_full()
                            .gap_3()
                            .child(Skeleton::new().circle(px(32.)))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_2()
                                    .child(
                                        Skeleton::new()
                                            .stagger(ix * 2)
                                            .w(isonomic_ui::relative([0.5, 0.65, 0.4][ix])),
                                    )
                                    .child(
                                        Skeleton::new()
                                            .secondary()
                                            .stagger(ix * 2 + 1)
                                            .w(isonomic_ui::relative([0.8, 0.7, 0.85][ix])),
                                    ),
                            )
                    }))),
            )
            .child(
                section("Card")
                    .description("Combines media and text placeholders in a content card.")
                    .w(px(360.))
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                Skeleton::new()
                                    .w_full()
                                    .h(px(180.))
                                    .rounded(cx.theme().radius),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        Skeleton::new().w_full().h_4().rounded(cx.theme().radius),
                                    )
                                    .child(
                                        Skeleton::new()
                                            .stagger(1)
                                            .w(px(200.))
                                            .h_4()
                                            .rounded(cx.theme().radius),
                                    ),
                            ),
                    ),
            )
    }
}
