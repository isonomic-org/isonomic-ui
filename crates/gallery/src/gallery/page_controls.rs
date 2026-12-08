// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The small controls of a component's page: the light and dark switch, the
//! Preview and Code tabs, the install line and the Copy button.

use super::chrome::{Chrome, Glyph, label, text};
use super::*;
use isonomic_ui::component::notification::Notification;

/// The install line's least width.
const INSTALL_WIDTH: Pixels = px(513.);

/// The light and dark switch: a tray of two round buttons, the one in force
/// raised.
pub(super) fn mode_tray(id: &'static str, dark: bool, chrome: &Chrome) -> impl IntoElement {
    let item = |name: &'static str, glyph: Glyph, on: bool, mode: ThemeMode| {
        let chrome = *chrome;
        div()
            .id(SharedString::from(format!("{id}-{name}")))
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .when(on, |this| {
                this.bg(chrome.raised)
                    .border_1()
                    .border_color(chrome.ring)
                    .cursor_default()
            })
            .when(!on, |this| {
                this.cursor_pointer()
                    .hover(move |this| this.bg(chrome.hover))
                    .active(move |this| this.bg(chrome.pressed))
            })
            .child(glyph.icon(14., if on { chrome.ink } else { chrome.muted }))
            .on_click(move |_, window, cx| Gallery::set_mode(mode, window, cx))
    };
    h_flex()
        .h(px(28.))
        .p(px(2.))
        .gap(px(2.))
        .rounded(px(14.))
        .bg(chrome.tray)
        .child(item("light", Glyph::Sun, !dark, ThemeMode::Light))
        .child(item("dark", Glyph::Moon, dark, ThemeMode::Dark))
}

/// A tab of the Preview and Code tray: raised when chosen.
pub(super) fn tab_item(
    id: &'static str,
    glyph: Glyph,
    title: &'static str,
    on: bool,
    chrome: &Chrome,
) -> Stateful<Div> {
    let chrome = *chrome;
    h_flex()
        .id(id)
        .h(px(30.))
        .pl(px(12.))
        .pr(px(12.))
        .gap(px(6.))
        .rounded(px(15.))
        .when(on, |this| {
            this.bg(chrome.tab_on)
                .border(px(0.5))
                .border_color(chrome.rule)
                .shadow(chrome.raised_shadow())
                .cursor_default()
        })
        .when(!on, |this| {
            this.cursor_pointer()
                .hover(move |this| this.bg(chrome.hover))
                .active(move |this| this.bg(chrome.pressed))
        })
        .child(glyph.icon(14., if on { chrome.ink } else { chrome.muted }))
        .child(label(title, if on { chrome.ink } else { chrome.muted }))
}

/// The line that installs the component, with its copy button.
pub(super) fn install_line(command: String, chrome: &Chrome) -> impl IntoElement {
    let chrome = *chrome;
    let copied = command.clone();
    h_flex()
        .id("install")
        .h(px(34.))
        .min_w(INSTALL_WIDTH)
        .pl(px(12.))
        .pr(px(6.))
        .gap(px(6.))
        .rounded(px(10.))
        .bg(chrome.tray)
        .border_1()
        .border_color(chrome.stage_border)
        .child(
            h_flex()
                .flex_1()
                .gap(px(4.))
                .child(text(13., 20., FontWeight::NORMAL, chrome.faint).child("$"))
                .child(
                    text(13., 20., FontWeight::NORMAL, chrome.strong)
                        .whitespace_nowrap()
                        .child(command),
                ),
        )
        .child(
            div()
                .id("install-copy")
                .size(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.))
                .cursor_pointer()
                .hover(move |this| this.bg(chrome.selected))
                .active(move |this| this.bg(chrome.pressed))
                .child(Glyph::CopyFilled.icon(14., chrome.muted))
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                    window.push_notification(Notification::new().message("Copied the command"), cx);
                }),
        )
}

/// The primary Copy button: copies the demo's code.
pub(super) fn copy_button(
    id: &'static str,
    source: Option<(&'static str, bool, &'static str)>,
    chrome: &Chrome,
) -> impl IntoElement {
    let chrome = *chrome;
    h_flex()
        .id(id)
        .h(px(30.))
        .pl(px(10.))
        .pr(px(12.))
        .gap(px(6.))
        .rounded(px(9.))
        .bg(chrome.primary)
        .when(source.is_none(), |this| this.opacity(0.4).cursor_default())
        .when(source.is_some(), |this| {
            this.cursor_pointer()
                .hover(move |this| this.bg(chrome.primary_hover))
                .active(move |this| this.bg(chrome.primary_hover).opacity(0.9))
        })
        .child(Glyph::CopyFilled.icon(14., chrome.on_primary))
        .child(label("Copy", chrome.on_primary))
        .when_some(source, |this, (_, _, code)| {
            this.on_click(move |_, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                window.push_notification(Notification::new().message("Copied the code"), cx);
            })
        })
}
