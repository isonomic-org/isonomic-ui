// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The library: every component as a card, by section, with the pickers of
//! the section and the style.

use super::chrome::{Chrome, Glyph, menu_item, menu_panel, menu_title, picker, text};
pub(super) use super::library_tabs::LibraryTab;
use super::*;

/// The room between the panel's sides and the library.
const LIBRARY_INSET: Pixels = px(29.);

/// A card's least width, its height, and the room between cards.
const CARD_MIN_WIDTH: f32 = 300.;
pub(super) const CARD_HEIGHT: Pixels = px(295.);
const CARD_GAP: f32 = 14.;

/// Where the first row of cards starts under the top of the library: the
/// title, the pickers and the room between them.
const GRID_TOP: f32 = 209.;

/// What the Section picker shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SectionChoice {
    All,
    Saved,
    /// A kind of story: the components of one crate, or the screens.
    Tab(LibraryTab),
    Category(Category),
}

impl Gallery {
    pub(super) fn render_library(
        &self,
        chrome: &Chrome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let saved_only = self.section.is_none() && self.saved_only;
        let tab = self.library_tab();
        let stories = self.library_stories(saved_only, cx);

        // As many columns as the panel holds.
        let panel_width = self.panel_width(window);
        let room = (panel_width - LIBRARY_INSET * 2.).max(px(CARD_MIN_WIDTH));
        let columns = ((f32::from(room) + CARD_GAP) / (CARD_MIN_WIDTH + CARD_GAP))
            .floor()
            .max(1.) as usize;
        let card_width = (f32::from(room) - CARD_GAP * (columns - 1) as f32) / columns as f32;

        let section_value: SharedString = match (self.section, tab) {
            (Some(category), LibraryTab::All) => category.label().into(),
            _ => tab.label().into(),
        };
        let section_open = self.menu == Some(Menu::LibrarySection);
        let style_open = self.menu == Some(Menu::LibraryStyle);

        // Only the rows in view draw their demos live, and the one the
        // search previews draws it there instead.
        let scrolled = -f32::from(self.page_scroll.offset().y);
        let seen = f32::from(window.viewport_size().height);
        let pitch = f32::from(CARD_HEIGHT) + CARD_GAP;
        let previewed = self.search_preview(cx);
        let mut rows = Vec::new();
        for (row_ix, row) in stories.chunks(columns).enumerate() {
            let top = GRID_TOP + row_ix as f32 * pitch;
            let in_view = top < scrolled + seen + pitch && top + pitch > scrolled - pitch;
            let mut cards = Vec::new();
            for ix in row {
                let live = in_view && previewed != Some(*ix);
                cards.push(self.card(*ix, card_width, live, chrome, window, cx));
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

    /// The Section menu: all components, the saved ones, or one section.
    fn section_menu(&self, chrome: &Chrome, cx: &mut Context<Self>) -> impl IntoElement {
        let current = match (self.section, self.kind_filter, self.saved_only) {
            (Some(category), _, _) => SectionChoice::Category(category),
            (None, Some(_), _) => SectionChoice::Tab(self.library_tab()),
            (None, None, true) => SectionChoice::Saved,
            (None, None, false) => SectionChoice::All,
        };
        let mut choices = vec![(SectionChoice::All, "All"), (SectionChoice::Saved, "Saved")];
        choices.extend(
            [
                LibraryTab::Components,
                LibraryTab::AgentComponents,
                LibraryTab::Screens,
            ]
            .map(|tab| (SectionChoice::Tab(tab), tab.label())),
        );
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
                                                    this.kind_filter = None;
                                                    this.saved_only = false;
                                                }
                                                SectionChoice::Tab(tab) => {
                                                    (
                                                        this.section,
                                                        this.kind_filter,
                                                        this.saved_only,
                                                    ) = tab.filter();
                                                }
                                                SectionChoice::Saved => {
                                                    this.section = None;
                                                    this.kind_filter = None;
                                                    this.saved_only = true;
                                                }
                                                SectionChoice::Category(category) => {
                                                    this.section = Some(category);
                                                    this.kind_filter = None;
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
