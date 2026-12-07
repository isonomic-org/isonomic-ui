// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::{
    App, AppContext, Context, Entity, Focusable, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, px,
};

use isonomic_ui::component::{
    WindowExt,
    copy_button::CopyButton,
    h_flex,
    input::{Input, InputState},
    v_flex,
};

use crate::section;

pub struct CopyButtonStory {
    focus_handle: isonomic_ui::FocusHandle,
    url_state: Entity<InputState>,
    masked: bool,
}

impl super::Story for CopyButtonStory {
    fn title() -> &'static str {
        "CopyButton"
    }

    fn description() -> &'static str {
        "A button that copies a value and confirms it did."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl CopyButtonStory {
    pub(crate) fn new(window: &mut Window, cx: &mut App) -> Self {
        let url_state =
            cx.new(|cx| InputState::new(window, cx).default_value("https://github.com"));

        Self {
            url_state,
            focus_handle: cx.focus_handle(),
            masked: false,
        }
    }

    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }
}
impl Focusable for CopyButtonStory {
    fn focus_handle(&self, _: &isonomic_ui::App) -> isonomic_ui::FocusHandle {
        self.focus_handle.clone()
    }
}
impl Render for CopyButtonStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .justify_start()
            .gap_3()
            .child(
                section("Default")
                    .description("Copies a value supplied by the application.")
                    .w(px(480.))
                    .child(
                        h_flex().child(
                            CopyButton::new("clipboard1")
                                .label("Copy value")
                                .value_fn({
                                    let view = cx.entity();
                                    move |_, cx| {
                                        SharedString::from(format!(
                                            "masked :{}",
                                            view.read(cx).masked
                                        ))
                                    }
                                })
                                .on_copied(|value, window, cx| {
                                    window.push_notification(format!("Copied value: {}", value), cx)
                                }),
                        ),
                    ),
            )
            .child(
                section("Icon size")
                    .description("A 28 px button keeps a 16 px icon.")
                    .w(px(480.))
                    .child(
                        h_flex().child(
                            isonomic_ui::component::Sizable::with_size(
                                CopyButton::new("clipboard-icon-size"),
                                px(28.),
                            )
                            .value("A copied value")
                            .icon_size(px(16.))
                            .tooltip("Copy the value"),
                        ),
                    ),
            )
            .child(
                section("With Input")
                    .description("Copies the field's current value.")
                    .w(px(480.))
                    .child(
                        Input::new(&self.url_state).suffix(
                            CopyButton::new("clipboard2")
                                .value_fn({
                                    let state = self.url_state.clone();
                                    move |_, cx| state.read(cx).value()
                                })
                                .on_copied(|value, window, cx| {
                                    window.push_notification(format!("Copied value: {}", value), cx)
                                }),
                        ),
                    ),
            )
    }
}
