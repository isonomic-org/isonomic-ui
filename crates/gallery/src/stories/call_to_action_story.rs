// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::{
    App, AppContext, Context, Entity, Focusable, IntoElement, ParentElement, Render, Styled,
    Window, div, px,
};

use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, IconName, TextRole as _, button::CallToAction, v_flex,
};

use crate::section;

pub struct CallToActionStory {
    focus_handle: isonomic_ui::FocusHandle,
    presses: usize,
}

impl super::Story for CallToActionStory {
    fn title() -> &'static str {
        "CallToAction"
    }

    fn description() -> &'static str {
        "A page's single main call to action: a large pill with a soft glow."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl CallToActionStory {
    pub(crate) fn new(_: &mut Window, cx: &mut App) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            presses: 0,
        }
    }

    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }
}

impl Focusable for CallToActionStory {
    fn focus_handle(&self, _: &isonomic_ui::App) -> isonomic_ui::FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for CallToActionStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let pressed = match self.presses {
            0 => "Not pressed yet".to_string(),
            1 => "Pressed once".to_string(),
            n => format!("Pressed {n} times"),
        };

        v_flex()
            .gap_6()
            .child(
                section("With an arrow, at a fixed width").child(
                    v_flex()
                        .gap_3()
                        .items_center()
                        .child(
                            CallToAction::new("start", "Start new account")
                                .trailing_icon(IconName::ArrowRight)
                                .w(px(320.))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.presses += 1;
                                    cx.notify();
                                })),
                        )
                        .child(div().text_caption().text_color(quiet).child(pressed)),
                ),
            )
            .child(section("Hugging its label").child(CallToAction::new("continue", "Continue")))
            .child(
                section("Disabled and loading").child(
                    v_flex()
                        .gap_3()
                        .child(
                            CallToAction::new("disabled", "Start new account")
                                .trailing_icon(IconName::ArrowRight)
                                .w(px(320.))
                                .disabled(true),
                        )
                        .child(
                            CallToAction::new("loading", "Creating your account")
                                .w(px(320.))
                                .loading(true),
                        ),
                ),
            )
    }
}
