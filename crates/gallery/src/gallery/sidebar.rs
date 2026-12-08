// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sidebar: the search, the library, the documentation, the design
//! system, the style the stories are drawn in, and every component by name.

use super::chrome::{Chrome, Glyph, label, menu_item, menu_panel, menu_title, picker, text};
use super::*;
use crate::categories::Category;
use isonomic_ui::assets::IconName;
use isonomic_ui::component::Icon;
use isonomic_ui::component::input::Input;

/// The room between the sidebar's edges and its rows.
const SIDEBAR_PADDING: Pixels = px(10.);

/// A row's height, and the room between rows.
const ROW_HEIGHT: Pixels = px(28.);
const ROW_GAP: Pixels = px(2.);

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

/// The row of a category of components: like [`nav_row`], led by the
/// category's own icon.
fn group_row(
    id: impl Into<ElementId>,
    icon: IconName,
    title: &'static str,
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
        .hover(move |this| this.bg(chrome.hover))
        .active(move |this| this.bg(chrome.pressed))
        .child(
            Icon::new(icon)
                .size(px(16.))
                .flex_none()
                .text_color(chrome.icon),
        )
        .child(
            label(title, chrome.ink)
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis(),
        )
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

/// A little more room under the last row of a group folded open.
fn group_end() -> AnyElement {
    div().h(px(3.)).flex_none().into_any_element()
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
        let docs_open = self.open.contains(&Fold::Docs);
        let design_open = self.open.contains(&Fold::DesignSystem);

        let mut rows: Vec<AnyElement> = Vec::new();
        rows.push(
            nav_row(
                "nav-library",
                Glyph::Library,
                "Library",
                page == Page::Library,
                chrome,
            )
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.show_library(cx)))
            .into_any_element(),
        );
        rows.push(
            nav_row("nav-docs", Glyph::BookOpen, "Docs", false, chrome)
                .child(chevron(docs_open, chrome))
                .cursor_pointer()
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
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.show_doc(doc, cx)))
                    .into_any_element(),
                );
            }
            rows.push(group_end());
        }
        rows.push(
            nav_row("nav-design", Glyph::Palette, "Design System", false, chrome)
                .child(chevron(design_open, chrome))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.toggle_fold(Fold::DesignSystem, cx)))
                .into_any_element(),
        );
        if design_open {
            rows.extend(
                self.shelf_stories(Shelf::DesignSystem, cx)
                    .into_iter()
                    .map(|ix| self.story_row(ix, chrome, cx)),
            );
            rows.push(group_end());
        }

        let style_open = self.menu == Some(Menu::SidebarStyle);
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
                    .cursor_pointer()
                    .on_click(
                        cx.listener(|this, _, _, cx| this.toggle_menu(Menu::SidebarStyle, cx)),
                    ),
                )
                .when(style_open, |this| {
                    this.child(
                        div()
                            .absolute()
                            .top(px(28.))
                            .left_0()
                            .child(self.style_menu(Menu::SidebarStyle, chrome, cx)),
                    )
                })
                .into_any_element(),
        );

        // Each category of components is a group of its own, beside the
        // library, the documentation and the design system.
        let components = self.shelf_stories(Shelf::Components, cx);
        let groups = Category::ALL
            .into_iter()
            .map(Some)
            .chain([None])
            .map(|category| {
                let members: Vec<usize> = components
                    .iter()
                    .copied()
                    .filter(|ix| self.category_of(&self.stories[*ix]) == category)
                    .collect();
                (category, members)
            })
            .filter(|(_, members)| !members.is_empty());
        for (category, members) in groups {
            let fold = Fold::Category(category);
            let open = self.open.contains(&fold);
            let title = category.map_or("Other", Category::label);
            let icon = category.map_or(IconName::Folder, Category::icon);
            rows.push(
                group_row(
                    SharedString::from(format!("nav-category-{title}")),
                    icon,
                    title,
                    chrome,
                )
                .child(
                    text(12., 16., FontWeight::NORMAL, chrome.chevron)
                        .ml(px(-2.))
                        .child(members.len().to_string()),
                )
                .child(chevron(open, chrome))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(fold, cx)))
                .into_any_element(),
            );
            if open {
                rows.extend(members.into_iter().map(|ix| self.story_row(ix, chrome, cx)));
                rows.push(group_end());
            }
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
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| this.show_story(ix, cx)))
        .into_any_element()
    }

    /// The search across the sidebar: a white field with the search icon
    /// leading and the shortcut that reaches it at its end.
    fn render_search(
        &self,
        chrome: &Chrome,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let results = self.search_results(cx);
        let searching = !self.search_input.read(cx).value().trim().is_empty();
        let chrome = *chrome;
        h_flex()
            .id("sidebar-search")
            .relative()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "up" => this.move_search_highlight(-1, cx),
                    "down" => this.move_search_highlight(1, cx),
                    "escape" => this
                        .search_input
                        .update(cx, |input, cx| input.set_value("", window, cx)),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .when(searching, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(px(32.))
                        .left(px(-0.5))
                        .child(self.search_results_panel(results, &chrome, cx)),
                )
            })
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
                    .bg(hsla(0., 0., 0., if chrome.dark { 0.10 } else { 0.07 }))
                    .border(px(0.5))
                    .border_color(hsla(0., 0., 0., if chrome.dark { 0.08 } else { 0.06 }))
                    .child(text(12., 14., FontWeight::MEDIUM, chrome.ink).child(search_shortcut())),
            )
    }

    /// The list of what the search finds, under the search field: the scope
    /// it searches, then each story found with its category.
    fn search_results_panel(
        &self,
        results: Vec<usize>,
        chrome: &Chrome,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let chrome = *chrome;
        let highlight = self.search_highlight;
        let nothing = results.is_empty();
        let items = results.into_iter().enumerate().map(|(row, ix)| {
            let story = &self.stories[ix];
            let name = story.read(cx).name.clone();
            let place = match self.shelf(story) {
                Shelf::DesignSystem => "Design System",
                _ => self.category_of(story).map_or("Other", Category::label),
            };
            let on = row == highlight;
            div()
                .id(ElementId::NamedInteger("search-result".into(), ix as u64))
                .h(px(49.))
                .flex_none()
                .px(px(10.))
                .pt(px(6.))
                .rounded(px(8.))
                .cursor_pointer()
                .when(on, |this| this.bg(chrome.tray))
                .hover(move |this| this.bg(chrome.tray))
                .active(move |this| this.bg(chrome.pressed))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered && this.search_highlight != row {
                        this.search_highlight = row;
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_search_result(Some(row), window, cx)
                }))
                .child(
                    text(
                        13.,
                        20.,
                        FontWeight::NORMAL,
                        if on { chrome.strong } else { chrome.soft },
                    )
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(name),
                )
                .child(
                    text(12., 16., FontWeight::NORMAL, chrome.dim)
                        .mt(px(1.))
                        .whitespace_nowrap()
                        .child(place),
                )
        });
        deferred(
            anchored().snap_to_window().child(
                v_flex()
                    .id("search-results")
                    .occlude()
                    .mt(px(6.))
                    .w(px(236.))
                    .max_h(px(600.))
                    .overflow_y_scroll()
                    .pt(px(5.))
                    .pb(px(6.))
                    .pl(px(5.))
                    .pr(px(1.))
                    .bg(chrome.raised)
                    .border_1()
                    .border_color(chrome.raised_border)
                    .rounded(px(12.))
                    .shadow(vec![BoxShadow {
                        color: hsla(0., 0., 0., if chrome.dark { 0.4 } else { 0.10 }),
                        offset: point(px(0.), px(8.)),
                        blur_radius: px(24.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
                    .child(
                        div()
                            .h(px(30.))
                            .flex_none()
                            .flex()
                            .pl(px(2.))
                            .pt(px(2.))
                            .child(
                                div()
                                    .h(px(24.))
                                    .px(px(7.5))
                                    .flex()
                                    .items_center()
                                    .flex_none()
                                    .rounded(px(6.))
                                    .bg(chrome.selected)
                                    .border(px(0.5))
                                    .border_color(chrome.rule)
                                    .child(
                                        text(12., 16., FontWeight::MEDIUM, chrome.strong)
                                            .child("All"),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .pt(px(8.))
                            .pl(px(6.))
                            .gap(px(12.))
                            .children(items)
                            .when(nothing, |this| {
                                this.child(
                                    text(13., 20., FontWeight::NORMAL, chrome.faint)
                                        .px(px(10.))
                                        .pb(px(6.))
                                        .child("Nothing found"),
                                )
                            }),
                    ),
            ),
        )
        .with_priority(1)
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
                    .mt(px(7.))
                    .occlude()
                    .on_mouse_down_out(cx.listener(move |this, _, _, cx| this.close_menu(menu, cx)))
                    .child(menu_title("Style", chrome))
                    .child(
                        v_flex()
                            .gap(px(1.))
                            .children(Style::ALL.into_iter().map(|style| {
                                menu_item(
                                    SharedString::from(format!("style-{}", style.label())),
                                    style.label(),
                                    style == current,
                                    chrome,
                                )
                                .cursor_pointer()
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.set_style(style, cx)),
                                )
                            })),
                    ),
            ),
        )
        .with_priority(1)
    }
}
