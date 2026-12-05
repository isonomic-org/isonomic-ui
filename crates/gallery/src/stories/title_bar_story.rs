// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The title bar on its own, so QA can see it: the QA gallery opens a story
//! without the gallery's own title bar. Its window controls only show where
//! the window draws its own decorations; closing from here only says so.

use isonomic_ui::component::{
    ActiveTheme as _, Sizable as _, TitleBar, button::Button, h_flex, label::Label, v_flex,
};
use isonomic_ui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, px,
};

use crate::section;

pub struct TitleBarStory {
    focus_handle: FocusHandle,
    last: SharedString,
}

impl super::Story for TitleBarStory {
    fn title() -> &'static str {
        "TitleBar"
    }

    fn description() -> &'static str {
        "The window's title bar, with the app's own controls inside it"
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl TitleBarStory {
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self {
            focus_handle: cx.focus_handle(),
            last: "Nothing pressed yet".into(),
        })
    }
}

impl Focusable for TitleBarStory {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for TitleBarStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let pressed = |name: &'static str| {
            let entity = entity.clone();
            move |_: &isonomic_ui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| {
                    this.last = format!("{name} pressed").into();
                    cx.notify();
                });
            }
        };
        let close = pressed("Close");
        v_flex().w_full().items_center().gap_6().child(
            section("Title bar")
                .description("A title, then the app's controls at the end.")
                .w(px(640.))
                .child(
                    v_flex()
                        .w_full()
                        .gap_3()
                        .child(
                            v_flex()
                                .w_full()
                                .border_1()
                                .border_color(cx.theme().border)
                                .rounded(cx.theme().radius)
                                .overflow_hidden()
                                .child(
                                    TitleBar::new()
                                        .on_close_window(close)
                                        .child(Label::new("Untitled document").text_sm())
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .px_2()
                                                .child(
                                                    Button::new("share")
                                                        .label("Share")
                                                        .small()
                                                        .on_click(pressed("Share")),
                                                )
                                                .child(
                                                    Button::new("settings")
                                                        .label("Settings")
                                                        .small()
                                                        .on_click(pressed("Settings")),
                                                ),
                                        ),
                                )
                                .child(v_flex().h(px(96.)).bg(cx.theme().background)),
                        )
                        .child(
                            Label::new(self.last.clone())
                                .text_sm()
                                .text_color(cx.theme().muted_foreground),
                        ),
                ),
        )
    }
}
