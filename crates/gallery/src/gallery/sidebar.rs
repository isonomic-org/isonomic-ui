// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sidebar: the search, the library, the documentation, the design
//! system, the style the stories are drawn in, and every component by name.

use super::chrome::{Chrome, Glyph, label, menu_item, menu_panel, menu_title, picker, text};
use super::*;
use isonomic_ui::component::input::Input;

/// The room between the sidebar's edges and its rows.
const SIDEBAR_PADDING: Pixels = px(10.);

/// A row's height, and the room between rows.
const ROW_HEIGHT: Pixels = px(28.);
const ROW_GAP: Pixels = px(2.);

/// The room between the groups of rows.
const GROUP_GAP: Pixels = px(30.);

/// Where a row under another starts its label: past the room of a chevron,
/// so that it lines up with the label of the row above.
const CHILD_INDENT: Pixels = px(32.);

/// The shortcut shown in the search field.
fn search_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘K"
    } else {
        "Ctrl K"
    }
}

/// A row of the sidebar's first groups: its icon, its label and what comes
/// after it.
fn nav_row(
    id: impl Into<ElementId>,
    glyph: Glyph,
    title: &'static str,
    selected: bool,
    chrome: &Chrome,
) -> Stateful<Div> {
    let chrome = *chrome;
    div()
        .id(id)
        .h(ROW_HEIGHT)
        .w_full()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .pl(px(8.))
        .pr(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .when(selected, |this| this.bg(chrome.selected))
        .hover(move |this| {
            this.bg(if selected {
                chrome.selected
            } else {
                chrome.hover
            })
        })
        .active(move |this| this.bg(chrome.pressed))
        .child(glyph.icon(16., chrome.icon))
        .child(label(title, chrome.ink))
}

/// A row under a group: its label alone, softer until it is chosen.
pub(super) fn child_row(
    id: impl Into<ElementId>,
    title: SharedString,
    selected: bool,
    chrome: &Chrome,
) -> Stateful<Div> {
    let chrome = *chrome;
    div()
        .id(id)
        .h(ROW_HEIGHT)
        .w_full()
        .flex_none()
        .flex()
        .items_center()
        .pl(CHILD_INDENT)
        .pr(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .when(selected, |this| this.bg(chrome.selected))
        .hover(move |this| {
            this.bg(if selected {
                chrome.selected
            } else {
                chrome.hover
            })
        })
        .active(move |this| this.bg(chrome.pressed))
        .child(
            text(
                13.,
                20.,
                FontWeight::NORMAL,
                if selected { chrome.ink } else { chrome.muted },
            )
            .whitespace_nowrap()
            .overflow_hidden()
            .text_ellipsis()
            .child(title),
        )
}

fn chevron(open: bool, chrome: &Chrome) -> impl IntoElement {
    if open {
        Glyph::ChevronDown
    } else {
        Glyph::ChevronRight
    }
    .icon(14., chrome.chevron)
}

impl Gallery {
    pub(super) fn render_sidebar(
        &self,
        chrome: &Chrome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let page = self.page;
        let searching = !self.search_input.read(cx).value().trim().is_empty();

        let docs_open = self.open.contains(&Fold::Docs);
        let design_open = self.open.contains(&Fold::DesignSystem);
        let components_open = self.open.contains(&Fold::Components);

        let mut rows: Vec<AnyElement> = Vec::new();
        if !searching {
            rows.push(
                nav_row("nav-library", Glyph::Library, "Library", page == Page::Library, chrome)
                    .on_click(cx.listener(|this, _, _, cx| this.show_library(cx)))
                    .into_any_element(),
            );
            rows.push(
                nav_row("nav-docs", Glyph::BookOpen, "Docs", false, chrome)
                    .child(chevron(docs_open, chrome))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_fold(Fold::Docs, cx)))
                    .into_any_element(),
            );
            if docs_open {
                for doc in DocPage::ALL {
                    rows.push(
                        child_row(
                            SharedString::from(format!("nav-doc-{}", doc.title())),
                            doc.title().into(),
                            page == Page::Doc(doc),
                            chrome,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.show_doc(doc, cx)))
                        .into_any_element(),
                    );
                }
            }
        }
        let design = self.shelf_stories(Shelf::DesignSystem, cx);
        if !searching || !design.is_empty() {
            rows.push(
                nav_row("nav-design", Glyph::Palette, "Design System", false, chrome)
                    .child(chevron(design_open, chrome))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_fold(Fold::DesignSystem, cx)
                    }))
                    .into_any_element(),
            );
            if design_open {
                rows.extend(design.into_iter().map(|ix| self.story_row(ix, chrome, cx)));
            }
        }

        let style_open = self.menu == Some(Menu::SidebarStyle);
        rows.push(div().h(GROUP_GAP - ROW_GAP).flex_none().into_any_element());
        rows.push(
            div()
                .relative()
                .flex()
                .child(
                    picker(
                        "sidebar-style",
                        Glyph::Palette,
                        "Style",
                        self.style.label(),
                        28.,
                        style_open,
                        chrome,
                    )
                    .gap(px(8.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_menu(Menu::SidebarStyle, cx)
                    })),
                )
                .when(style_open, |this| {
                    this.child(self.style_menu(Menu::SidebarStyle, chrome, cx))
                })
                .into_any_element(),
        );

        let components = self.shelf_stories(Shelf::Components, cx);
        let count = if searching {
            components.len()
        } else {
            self.component_count()
        };
        rows.push(
            nav_row("nav-components", Glyph::LayoutGrid, "Components", false, chrome)
                .child(
                    text(13., 20., FontWeight::NORMAL, chrome.faint)
                        .ml(px(-2.))
                        .child(count.to_string()),
                )
                .child(chevron(components_open, chrome))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_fold(Fold::Components, cx)))
                .into_any_element(),
        );
        if components_open {
            // A little more room between the label and its first row.
            rows.push(div().h(px(2.)).flex_none().into_any_element());
            rows.extend(
                components
                    .into_iter()
                    .map(|ix| self.story_row(ix, chrome, cx)),
            );
        }

        v_flex()
            .id("gallery-sidebar")
            .w(SIDEBAR_WIDTH)
            .flex_none()
            .h_full()
            .child(
                div()
                    .flex_none()
                    .pt(px(10.))
                    .px(SIDEBAR_PADDING)
                    .child(self.render_search(chrome, window, cx)),
            )
            .child(
                v_flex()
                    .id("sidebar-rows")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(SIDEBAR_PADDING)
                    .pt(px(11.))
                    .pb(px(16.))
                    .gap(ROW_GAP)
                    .children(rows),
            )
    }

    /// The row of the story at `ix`.
    fn story_row(&self, ix: usize, chrome: &Chrome, cx: &mut Context<Self>) -> AnyElement {
        let name = self.stories[ix].read(cx).name.clone();
        child_row(
            ElementId::NamedInteger("nav-story".into(), ix as u64),
            name,
            self.page == Page::Story(ix),
            chrome,
        )
        .on_click(cx.listener(move |this, _, _, cx| this.show_story(ix, cx)))
        .into_any_element()
    }

    /// The search across the sidebar: a white field with the search icon
    /// leading and the shortcut that reaches it at its end.
    fn render_search(
        &self,
        chrome: &Chrome,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let chrome = *chrome;
        h_flex()
            .id("sidebar-search")
            .when(cfg!(test), |this| {
                this.debug_selector(|| "sidebar-search".into())
            })
            .h(px(32.))
            .w_full()
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(6.))
            .rounded(px(7.))
            .bg(chrome.raised)
            .border(px(0.5))
            .border_color(chrome.raised_border)
            .shadow(chrome.raised_shadow())
            .cursor_text()
            .hover(move |this| this.border_color(chrome.raised_border_hover))
            .child(Glyph::Search.icon(16., chrome.icon_soft))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.search_input)
                        .appearance(false)
                        .cleanable(false)
                        .px_0()
                        .text_size(px(13.))
                        .text_color(chrome.ink),
                ),
            )
            .child(
                div()
                    .h(px(20.))
                    .px(px(5.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .rounded(px(5.))
                    .bg(if chrome.dark {
                        hsla(0., 0., 1., 0.08)
                    } else {
                        hsla(0., 0., 0., 0.07)
                    })
                    .border(px(0.5))
                    .border_color(chrome.rule)
                    .child(
                        text(12., 14., FontWeight::MEDIUM, chrome.ink)
                            .child(search_shortcut()),
                    ),
            )
    }

    /// The Style menu, under the control `menu` belongs to.
    pub(super) fn style_menu(
        &self,
        menu: Menu,
        chrome: &Chrome,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let current = self.style;
        deferred(
            anchored().snap_to_window().child(
                menu_panel(170., chrome)
                    .id(SharedString::from(format!("{menu:?}-menu")))
                    .mt(px(34.))
                    .occlude()
                    .on_mouse_down_out(
                        cx.listener(move |this, _, _, cx| this.close_menu(menu, cx)),
                    )
                    .child(menu_title("Style", chrome))
                    .child(v_flex().gap(px(1.)).children(Style::ALL.into_iter().map(
                        |style| {
                            menu_item(
                                SharedString::from(format!("style-{}", style.label())),
                                style.label(),
                                style == current,
                                chrome,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| this.set_style(style, cx)))
                        },
                    ))),
            ),
        )
        .with_priority(1)
    }
}
