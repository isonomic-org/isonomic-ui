// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::{
    App, AppContext, Context, Entity, Focusable, InteractiveElement as _, IntoElement, Keystroke,
    ParentElement, Render, Styled, Window, div, px,
};

use isonomic_ui::component::{
    ActiveTheme as _, h_flex,
    key_hint::{KeyHint, KeyPlatform},
    v_flex,
};

use crate::section;

pub struct KeyHintStory {
    focus_handle: isonomic_ui::FocusHandle,
}

impl super::Story for KeyHintStory {
    fn title() -> &'static str {
        "KeyHint"
    }

    fn description() -> &'static str {
        "The keys of a shortcut, drawn the way the platform writes them."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl KeyHintStory {
    pub(crate) fn new(_: &mut Window, cx: &mut App) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }
}
impl Focusable for KeyHintStory {
    fn focus_handle(&self, _: &isonomic_ui::App) -> isonomic_ui::FocusHandle {
        self.focus_handle.clone()
    }
}
impl Render for KeyHintStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let platform_row = |platform: KeyPlatform, name: &'static str| {
            h_flex()
                .id(name)
                .w_full()
                .gap_2()
                .child(div().w(px(80.)).text_xs().text_color(quiet).child(name))
                .children(
                    ["cmd-shift-p", "ctrl-alt-delete", "alt-enter", "escape"]
                        .into_iter()
                        .map(move |keys| {
                            KeyHint::new(Keystroke::parse(keys).unwrap()).platform(platform)
                        }),
                )
        };
        v_flex()
            .w_full()
            .items_center()
            .gap_6()
            .child(
                section("Default")
                    .description("Displays single keys and multi-key shortcuts.")
                    .w(px(560.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_center()
                            .gap_2()
                            .flex_wrap()
                            .child(KeyHint::new(Keystroke::parse("cmd-shift-p").unwrap()))
                            .child(KeyHint::new(Keystroke::parse("cmd-ctrl-t").unwrap()))
                            .child(KeyHint::new(Keystroke::parse("cmd--").unwrap()))
                            .child(KeyHint::new(Keystroke::parse("cmd-+").unwrap()))
                            .child(KeyHint::new(Keystroke::parse("escape").unwrap()))
                            .child(KeyHint::new(Keystroke::parse("backspace").unwrap()))
                            .child(KeyHint::new(Keystroke::parse("/").unwrap()))
                            .child(KeyHint::new(Keystroke::parse("enter").unwrap())),
                    ),
            )
            .child(
                section("Outlined")
                    .description("An outlined treatment adds emphasis on dense surfaces.")
                    .w(px(560.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_center()
                            .gap_2()
                            .flex_wrap()
                            .child(KeyHint::new(Keystroke::parse("cmd-shift-p").unwrap()).outline())
                            .child(KeyHint::new(Keystroke::parse("cmd-ctrl-t").unwrap()).outline())
                            .child(KeyHint::new(Keystroke::parse("enter").unwrap()).outline()),
                    ),
            )
            .child(
                section("Per platform")
                    .description(
                        "The same shortcuts written the way each platform writes them, on any \
                         build.",
                    )
                    .w(px(560.))
                    .child(
                        v_flex()
                            .w_full()
                            .gap_2()
                            .child(platform_row(KeyPlatform::Mac, "Mac"))
                            .child(platform_row(KeyPlatform::Windows, "Windows"))
                            .child(platform_row(KeyPlatform::Linux, "Linux")),
                    ),
            )
    }
}
