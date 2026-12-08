// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A component's card, in the library and in the Related row of a page: its
//! demo, live while in view, its name and description, save and copy.

use super::chrome::{Chrome, Glyph, body, text};
use super::library::CARD_HEIGHT;
use super::page::story_source;
use super::*;
use isonomic_ui::component::Icon;
use isonomic_ui::component::notification::Notification;

/// The height of a card's preview.
const PREVIEW_HEIGHT: f32 = 230.;

/// Where a live demo starts in a card's preview: under the bookmark and the
/// count of styles.
const PREVIEW_TOP: f32 = 40.;

impl Gallery {
    /// The card of the story at `ix`.
    pub(super) fn card(
        &self,
        ix: usize,
        width: f32,
        live: bool,
        chrome: &Chrome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let chrome = *chrome;
        let story = self.stories[ix].read(cx);
        let card_preview = story.card_preview.filter(|_| live);
        let view = story
            .story
            .clone()
            .filter(|_| live && card_preview.is_none());
        let name = story.name.clone();
        let description = story.description.clone();
        let source = story
            .story_klass
            .as_deref()
            .and_then(story_source)
            .map(|(_, _, code)| code);
        let category = self.categories.get(&self.stories[ix].entity_id()).copied();
        let saved = self.saved.contains(&name);
        let save_name = name.clone();

        v_flex()
            .id(ElementId::NamedInteger("card".into(), ix as u64))
            .w(px(width))
            .h(CARD_HEIGHT)
            .flex_none()
            .p(px(7.))
            .rounded(px(10.))
            .bg(chrome.raised)
            .border(px(0.5))
            .border_color(chrome.rule)
            .shadow(chrome.raised_shadow())
            .cursor_pointer()
            .hover(move |this| this.border_color(chrome.raised_border_hover))
            .active(move |this| {
                this.bg(chrome.stage)
                    .border_color(chrome.raised_border_hover)
            })
            .on_click(cx.listener(move |this, _, _, cx| this.show_story(ix, cx)))
            .child(
                div()
                    .relative()
                    .h(px(PREVIEW_HEIGHT))
                    .w_full()
                    .flex_none()
                    .rounded(px(8.))
                    .bg(chrome.stage)
                    .border_1()
                    .border_color(hsla(0., 0., if chrome.dark { 1. } else { 0.04 }, 0.05))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .map(|this| match (card_preview, view) {
                        // The story's own small demo, whole.
                        (Some(card_preview), _) => this
                            .child(
                                div()
                                    .pt(px(PREVIEW_TOP / 2.))
                                    .child(card_preview(window, cx)),
                            )
                            .child(cover(ix, chrome, cx)),
                        // The demo itself, live, cut to the card.
                        (None, Some(view)) => this
                            .child(
                                div()
                                    .absolute()
                                    .top(px(PREVIEW_TOP))
                                    .left_0()
                                    .w(px(width - 16.))
                                    .h(px(PREVIEW_HEIGHT - PREVIEW_TOP))
                                    .px(px(16.))
                                    .overflow_hidden()
                                    .child(view),
                            )
                            .child(cover(ix, chrome, cx)),
                        (None, None) => this.child(
                            Icon::new(category.map_or(
                                isonomic_ui::assets::IconName::Information,
                                Category::icon,
                            ))
                            .size(px(36.))
                            .text_color(chrome.ghost),
                        ),
                    })
                    .child(
                        div()
                            .id("card-save")
                            .absolute()
                            .top(px(11.))
                            .left(px(11.))
                            .size(px(22.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(chrome.raised)
                            .border_1()
                            .border_color(chrome.stage_border)
                            .cursor_pointer()
                            .hover(move |this| this.border_color(chrome.raised_border_hover))
                            .active(move |this| this.bg(chrome.selected))
                            .child(
                                if saved {
                                    Glyph::BookmarkFilled
                                } else {
                                    Glyph::Bookmark
                                }
                                .icon(12., if saved { chrome.ink } else { chrome.muted }),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                if !this.saved.remove(&save_name) {
                                    this.saved.insert(save_name.clone());
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(11.))
                            .right(px(11.))
                            .h(px(20.))
                            .px(px(7.))
                            .flex()
                            .items_center()
                            .rounded(px(11.))
                            .bg(chrome.tray)
                            .child(
                                text(13., 14., FontWeight::NORMAL, chrome.strong)
                                    .child(format!("{} styles", Style::ALL.len())),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .pl(px(12.))
                    .pr(px(4.))
                    .gap(px(12.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                text(13., 20., FontWeight::MEDIUM, chrome.strong)
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(name),
                            )
                            .child(
                                body(13., 20., chrome.muted)
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(description),
                            ),
                    )
                    .when_some(source, |this, code| {
                        // Only a story with its source has something to copy.
                        this.child(
                            div()
                                .id("card-copy")
                                .size(px(28.))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .bg(chrome.raised)
                                .border_1()
                                .border_color(chrome.ring)
                                .cursor_pointer()
                                .hover(move |this| this.bg(chrome.stage))
                                .active(move |this| this.bg(chrome.selected))
                                .child(Glyph::CopyFilled.icon(14., chrome.muted))
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        code.to_string(),
                                    ));
                                    window.push_notification(
                                        Notification::new().message("Copied the code"),
                                        cx,
                                    );
                                }),
                        )
                    }),
            )
            .into_any_element()
    }
}

/// The cover over a card's live demo: it takes the pointer, so a press opens
/// the page instead of pressing the demo.
fn cover(ix: usize, chrome: Chrome, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .id("card-cover")
        .absolute()
        .inset_0()
        .occlude()
        .cursor_pointer()
        .hover(move |this| this.bg(chrome.hover))
        .active(move |this| this.bg(chrome.pressed))
        .on_click(cx.listener(move |this, _, _, cx| this.show_story(ix, cx)))
}
