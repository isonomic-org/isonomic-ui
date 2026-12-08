// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The library: every component as a card, by section, with the pickers of
//! the section and the style.

use super::chrome::{Chrome, Glyph, body, menu_item, menu_panel, menu_title, picker, text};
use super::page::story_source;
use super::*;
use isonomic_ui::component::Icon;
use isonomic_ui::component::notification::Notification;

/// The room between the panel's sides and the library.
const LIBRARY_INSET: Pixels = px(29.);

/// A card's least width, its height, and the room between cards.
const CARD_MIN_WIDTH: f32 = 300.;
const CARD_HEIGHT: Pixels = px(295.);
const CARD_GAP: f32 = 14.;

/// What the Section picker shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SectionChoice {
    All,
    Saved,
    Category(Category),
}

impl Gallery {
    /// The stories the library shows, in the catalog's order of sections.
    fn library_stories(&self, saved_only: bool, cx: &App) -> Vec<usize> {
        let rank = |category: Option<Category>| {
            category
                .and_then(|category| Category::ALL.iter().position(|c| *c == category))
                .unwrap_or(Category::ALL.len())
        };
        let mut found: Vec<usize> = (0..self.stories.len())
            .filter(|ix| {
                let story = &self.stories[*ix];
                let category = self.categories.get(&story.entity_id()).copied();
                let shelf = self.shelf(story);
                let in_section = match self.section {
                    Some(Category::DuplicateSets) => shelf == Shelf::DuplicateSet,
                    Some(section) => shelf == Shelf::Components && category == Some(section),
                    None => shelf == Shelf::Components,
                };
                let name = &story.read(cx).name;
                in_section && (!saved_only || self.saved.contains(name))
            })
            .collect();
        found.sort_by_key(|ix| rank(self.categories.get(&self.stories[*ix].entity_id()).copied()));
        found
    }

    pub(super) fn render_library(
        &self,
        chrome: &Chrome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let saved_only = self.section.is_none() && self.saved_only;
        let stories = self.library_stories(saved_only, cx);

        // As many columns as the panel holds.
        let panel_width = window.viewport_size().width
            - if self.collapsed {
                PANEL_INSET * 2.
            } else {
                SIDEBAR_WIDTH + PANEL_INSET
            }
            - px(2.);
        let room = (panel_width - LIBRARY_INSET * 2.).max(px(CARD_MIN_WIDTH));
        let columns = ((f32::from(room) + CARD_GAP) / (CARD_MIN_WIDTH + CARD_GAP))
            .floor()
            .max(1.) as usize;
        let card_width = (f32::from(room) - CARD_GAP * (columns - 1) as f32) / columns as f32;

        let section_value: SharedString = match (self.section, saved_only) {
            (Some(category), _) => category.label().into(),
            (None, true) => "Saved".into(),
            (None, false) => "All".into(),
        };
        let section_open = self.menu == Some(Menu::LibrarySection);
        let style_open = self.menu == Some(Menu::LibraryStyle);

        let mut rows = Vec::new();
        for row in stories.chunks(columns) {
            let mut cards = Vec::new();
            for ix in row {
                cards.push(self.card(*ix, card_width, chrome, cx));
            }
            rows.push(h_flex().gap(px(CARD_GAP)).children(cards));
        }

        div()
            .id("library")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .child(
                v_flex()
                    .px(LIBRARY_INSET)
                    .pt(px(50.))
                    .pb(px(48.))
                    .child(
                        text(24., 30., FontWeight::MEDIUM, chrome.strong)
                            .child("Interface components for native Rust apps –")
                            .child(div().child("one theme, every part, ready for agents.")),
                    )
                    .child(
                        h_flex()
                            .mt(px(35.))
                            .gap(px(1.))
                            .child(
                                div()
                                    .relative()
                                    .child(
                                        picker(
                                            "library-section",
                                            Glyph::Library,
                                            "Section",
                                            section_value,
                                            32.,
                                            section_open,
                                            chrome,
                                        )
                                        .cursor_pointer()
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.toggle_menu(Menu::LibrarySection, cx)
                                            }),
                                        ),
                                    )
                                    .when(section_open, |this| {
                                        this.child(self.section_menu(chrome, cx))
                                    }),
                            )
                            .child(
                                div()
                                    .relative()
                                    .child(
                                        picker(
                                            "library-style",
                                            Glyph::Palette,
                                            "Style",
                                            self.style.label(),
                                            32.,
                                            style_open,
                                            chrome,
                                        )
                                        .cursor_pointer()
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.toggle_menu(Menu::LibraryStyle, cx)
                                            }),
                                        ),
                                    )
                                    .when(style_open, |this| {
                                        this.child(self.style_menu(Menu::LibraryStyle, chrome, cx))
                                    }),
                            ),
                    )
                    .child(v_flex().mt(px(32.)).gap(px(CARD_GAP)).children(rows).when(
                        stories.is_empty(),
                        |this| {
                            this.child(
                                text(13., 20., FontWeight::NORMAL, chrome.muted)
                                    .child("No component matches."),
                            )
                        },
                    )),
            )
    }

    /// The card of the story at `ix`.
    fn card(&self, ix: usize, width: f32, chrome: &Chrome, cx: &mut Context<Self>) -> AnyElement {
        let chrome = *chrome;
        let story = self.stories[ix].read(cx);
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
            .on_click(cx.listener(move |this, _, _, cx| this.show_story(ix, cx)))
            .child(
                div()
                    .relative()
                    .h(px(230.))
                    .w_full()
                    .flex_none()
                    .rounded(px(8.))
                    .bg(chrome.stage)
                    .border_1()
                    .border_color(hsla(0., 0., if chrome.dark { 1. } else { 0.04 }, 0.05))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(
                            category
                                .map_or(isonomic_ui::assets::IconName::Information, Category::icon),
                        )
                        .size(px(36.))
                        .text_color(chrome.ghost),
                    )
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
                    .child(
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
                            .when_some(source, |this, code| {
                                this.on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        code.to_string(),
                                    ));
                                    window.push_notification(
                                        Notification::new().message("Copied the code"),
                                        cx,
                                    );
                                })
                            }),
                    ),
            )
            .into_any_element()
    }

    /// The Section menu: all components, the saved ones, or one section.
    fn section_menu(&self, chrome: &Chrome, cx: &mut Context<Self>) -> impl IntoElement {
        let current = match (self.section, self.saved_only) {
            (Some(category), _) => SectionChoice::Category(category),
            (None, true) => SectionChoice::Saved,
            (None, false) => SectionChoice::All,
        };
        let mut choices = vec![(SectionChoice::All, "All"), (SectionChoice::Saved, "Saved")];
        choices.extend(
            Category::ALL
                .iter()
                .chain([Category::DuplicateSets].iter())
                .map(|category| (SectionChoice::Category(*category), category.label())),
        );
        deferred(
            anchored().snap_to_window().child(
                menu_panel(280., chrome)
                    .id("section-menu")
                    .mt(px(38.))
                    .occlude()
                    .on_mouse_down_out(
                        cx.listener(|this, _, _, cx| this.close_menu(Menu::LibrarySection, cx)),
                    )
                    .child(menu_title("Section", chrome))
                    .child(
                        v_flex()
                            .id("section-choices")
                            .max_h(px(360.))
                            .overflow_y_scroll()
                            .gap(px(1.))
                            .children(choices.into_iter().enumerate().map(
                                |(ix, (choice, title))| {
                                    menu_item(
                                        ElementId::NamedInteger("section".into(), ix as u64),
                                        title,
                                        choice == current,
                                        chrome,
                                    )
                                    .cursor_pointer()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            match choice {
                                                SectionChoice::All => {
                                                    this.section = None;
                                                    this.saved_only = false;
                                                }
                                                SectionChoice::Saved => {
                                                    this.section = None;
                                                    this.saved_only = true;
                                                }
                                                SectionChoice::Category(category) => {
                                                    this.section = Some(category);
                                                    this.saved_only = false;
                                                }
                                            }
                                            this.menu = None;
                                            cx.notify();
                                        },
                                    ))
                                },
                            )),
                    ),
            ),
        )
        .with_priority(1)
    }
}
