// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the shortcut recorder.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px,
};
use isonomic_ui_extra::shortcut_recorder::ShortcutRecorder;

/// The keyboard page of a bookkeeping app's settings.
pub struct ShortcutRecorderStory {
    shortcuts: Vec<(&'static str, Option<SharedString>)>,
}

impl ShortcutRecorderStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            shortcuts: vec![
                ("Open search", Some("mod-k".into())),
                ("New invoice", Some("mod-shift-n".into())),
                ("Reconcile account", None),
                ("Show help", Some("f1".into())),
            ],
        })
    }
}

impl Story for ShortcutRecorderStory {
    fn title() -> &'static str {
        "Shortcut recorder"
    }

    fn description() -> &'static str {
        "A field that records the keyboard shortcut a person presses, for settings that let people pick their own keys."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for ShortcutRecorderStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let rows = self
            .shortcuts
            .iter()
            .enumerate()
            .map(|(ix, (name, value))| {
                let view = cx.entity();
                h_flex()
                    .gap_3()
                    .child(div().w(px(180.)).text_sm().child(*name))
                    .child(
                        ShortcutRecorder::new(("shortcut", ix), value.clone())
                            .label(*name)
                            .w(px(220.))
                            .on_change(move |next, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.shortcuts[ix].1 = next;
                                    cx.notify();
                                })
                            }),
                    )
            });
        v_flex()
            .gap_3()
            .child(div().text_xs().text_color(quiet).child(
                "Click a field or press Enter on it, then press the new keys. Escape stops, Backspace clears.",
            ))
            .children(rows)
            .child(
                h_flex()
                    .gap_3()
                    .child(div().w(px(180.)).text_sm().child("Lock books (managed)"))
                    .child(
                        ShortcutRecorder::new("locked", Some("mod-alt-l"))
                            .label("Lock books")
                            .disabled(true)
                            .w(px(220.)),
                    ),
            )
    }
}
