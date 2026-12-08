// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The panel's header, and the page of one component: where it sits, its
//! name and what it is, the line that installs it, and its demo or its code
//! over its documentation.

use super::chrome::{Chrome, Glyph, body, icon_button, label, logo_mark, picker, pill, text};
use super::*;
use isonomic_ui::component::notification::Notification;

/// The width of a page's column: centred in the panel.
pub(super) const COLUMN_WIDTH: Pixels = px(894.);

/// The room between the panel's sides and its header.
const HEADER_INSET: Pixels = px(29.);

/// The demo's stage and the code's panel: their height and corners.
const STAGE_HEIGHT: Pixels = px(520.);
const STAGE_RADIUS: Pixels = px(18.);

/// The narrowest the install line is.
const INSTALL_WIDTH: Pixels = px(513.);

/// The source of the story struct `klass`, the file it is in, and whether it
/// shows a component of `isonomic-ui-extra`.
pub(super) fn story_source(klass: &str) -> Option<(&'static str, bool, &'static str)> {
    crate::STORY_SOURCES
        .iter()
        .find(|(name, ..)| *name == klass)
        .map(|(_, file, extra, source)| (*file, *extra, *source))
}

/// The command that adds the crate a component is in to an app.
pub(super) fn install_command(extra: bool) -> String {
    let krate = if extra {
        "isonomic-ui-extra"
    } else {
        "isonomic-ui"
    };
    format!(
        "cargo add {krate} --git {}",
        crate::doc_sections::REPOSITORY
    )
}

/// A page's path, its last part the page itself. Each earlier part may be
/// pressed.
pub(super) fn breadcrumb(
    parts: Vec<(SharedString, Option<Box<dyn Fn(&mut Window, &mut App)>>)>,
    chrome: &Chrome,
) -> impl IntoElement {
    let chrome = *chrome;
    let last = parts.len().saturating_sub(1);
    h_flex()
        .h(px(20.))
        .children(
            parts
                .into_iter()
                .enumerate()
                .map(move |(ix, (title, on_click))| {
                    let current = ix == last;
                    let part = div()
                        .id(ElementId::NamedInteger("crumb".into(), ix as u64))
                        .rounded(px(4.))
                        .child(
                            text(
                                13.,
                                20.,
                                if current {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                },
                                if current { chrome.strong } else { chrome.faint },
                            )
                            .whitespace_nowrap()
                            .child(title),
                        )
                        .when_some(on_click, |this, on_click| {
                            this.cursor_pointer()
                                .hover(move |this| this.text_color(chrome.ink))
                                .on_click(move |_, window, cx| on_click(window, cx))
                        });
                    h_flex().child(part).when(!current, |this| {
                        this.child(
                            div()
                                .w(px(20.))
                                .flex()
                                .justify_center()
                                .child(Glyph::CaretRight.icon(12., chrome.muted)),
                        )
                    })
                }),
        )
}

/// A page's name, over what it is.
pub(super) fn page_title(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    chrome: &Chrome,
) -> impl IntoElement {
    v_flex()
        .child(
            text(32., 42., FontWeight::SEMIBOLD, chrome.strong)
                .mt(px(16.))
                .child(title.into()),
        )
        .child(
            body(16., 24., chrome.muted)
                .mt(px(10.))
                .child(description.into()),
        )
}

impl Gallery {
    /// The panel's header: the app's mark and name, the light and dark
    /// switch, and the link to the code.
    pub(super) fn render_header(
        &self,
        chrome: &Chrome,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = chrome.dark;
        h_flex()
            .id("panel-header")
            .flex_none()
            .h(px(28.))
            .mt(px(17.))
            .px(HEADER_INSET)
            .justify_between()
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(logo_mark(20., chrome))
                    .child(text(15., 20., FontWeight::NORMAL, chrome.strong).child("Isonomic UI")),
            )
            .child(
                h_flex()
                    .gap(px(3.))
                    .child(mode_tray("header-mode", dark, chrome))
                    .child(
                        pill("repository", chrome)
                            .gap(px(4.))
                            .pl(px(8.))
                            .pr(px(10.))
                            .child(
                                isonomic_ui::component::Icon::new(
                                    isonomic_ui::component::IconName::Github,
                                )
                                .size(px(15.))
                                .text_color(chrome.ink),
                            )
                            .child(label("GitHub", chrome.ink))
                            .cursor_pointer()
                            .on_click(|_, _, cx| cx.open_url(crate::doc_sections::REPOSITORY)),
                    ),
            )
    }

    /// The page of the story at `ix`.
    pub(super) fn render_story(
        &self,
        ix: usize,
        chrome: &Chrome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let container = self.stories[ix].clone();
        let story = container.read(cx);
        let name = story.name.clone();
        let description = story.description.clone();
        let klass = story.story_klass.clone().unwrap_or_default();
        let scroll = story.scroll_handle.clone();
        let docs = story.docs.clone();
        let view = story.story.clone();
        let paddings = story.paddings;
        let source = story_source(&klass);
        let command = install_command(source.is_some_and(|(_, extra, _)| extra));
        let category = self.categories.get(&container.entity_id()).copied();
        let saved = self.saved.contains(&name);
        let entity = cx.entity();

        let mut crumbs: Vec<(SharedString, Option<Box<dyn Fn(&mut Window, &mut App)>>)> =
            Vec::new();
        let to_library = entity.clone();
        crumbs.push((
            "Components".into(),
            Some(Box::new(move |_, cx| {
                to_library.update(cx, |this, cx| {
                    this.section = None;
                    this.show_library(cx)
                })
            })),
        ));
        if let Some(category) = category {
            let to_section = entity;
            crumbs.push((
                category.label().into(),
                Some(Box::new(move |_, cx| {
                    to_section.update(cx, |this, cx| {
                        this.section = Some(category);
                        this.show_library(cx)
                    })
                })),
            ));
        }
        crumbs.push((name.clone(), None));

        let stage = match self.tab {
            Tab::Preview => self.render_stage(view, paddings, chrome).into_any_element(),
            Tab::Code => super::code::code_panel(source, chrome, window, cx).into_any_element(),
        };

        div()
            .id("story-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(
                v_flex()
                    .w(COLUMN_WIDTH)
                    .max_w_full()
                    .mx_auto()
                    .pt(px(38.))
                    .pb(px(48.))
                    .px(px(0.))
                    .child(breadcrumb(crumbs, chrome))
                    .child(page_title(name.clone(), description, chrome))
                    .child(
                        h_flex()
                            .mt(px(16.))
                            .gap(px(10.))
                            .child(install_line(command, chrome))
                            .child(self.save_button(name, saved, chrome, cx)),
                    )
                    .child(self.render_toolbar(ix, source, chrome, cx))
                    .child(div().mt(px(12.)).child(stage))
                    .when_some(docs.filter(|_| self.tab == Tab::Preview), |this, docs| {
                        this.child(div().mt(px(40.)).child(docs))
                    })
                    .child(self.render_related(ix, chrome, cx)),
            )
    }

    /// The bookmark that saves a component to the library's saved ones.
    fn save_button(
        &self,
        name: SharedString,
        saved: bool,
        chrome: &Chrome,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let chrome = *chrome;
        h_flex()
            .id("save")
            .h(px(34.))
            .pl(px(10.))
            .pr(px(12.))
            .gap(px(6.))
            .rounded(px(17.))
            .bg(chrome.raised)
            .border_1()
            .border_color(chrome.stage_border)
            .cursor_pointer()
            .hover(move |this| {
                this.bg(chrome.stage)
                    .border_color(chrome.raised_border_hover)
            })
            .active(move |this| this.bg(chrome.selected))
            .child(
                if saved {
                    Glyph::BookmarkFilled
                } else {
                    Glyph::Bookmark
                }
                .icon(14., if saved { chrome.ink } else { chrome.muted }),
            )
            .child(label(
                if saved { "Saved" } else { "Save" },
                if saved { chrome.ink } else { chrome.muted },
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.saved.remove(&name) {
                    this.saved.insert(name.clone());
                }
                cx.notify();
            }))
    }

    /// The row over the stage: the Preview and Code tabs, then the tools.
    fn render_toolbar(
        &self,
        ix: usize,
        source: Option<(&'static str, bool, &'static str)>,
        chrome: &Chrome,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tab = self.tab;
        let style_open = self.menu == Some(Menu::PreviewStyle);
        let dark = chrome.dark;
        let chrome_copy = *chrome;

        h_flex()
            .mt(px(30.))
            .justify_between()
            .child(
                h_flex()
                    .id("tabs")
                    .h(px(36.))
                    .p(px(3.))
                    .pr(px(8.))
                    .gap(px(2.))
                    .rounded(px(18.))
                    .bg(chrome.tray)
                    .child(
                        tab_item(
                            "tab-preview",
                            Glyph::Eye,
                            "Preview",
                            tab == Tab::Preview,
                            chrome,
                        )
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.show_code(false, cx))),
                    )
                    .child(
                        tab_item("tab-code", Glyph::Code, "Code", tab == Tab::Code, chrome)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.show_code(true, cx))),
                    ),
            )
            .child(
                h_flex()
                    .gap(px(12.))
                    .when(tab == Tab::Preview, |this| {
                        this.child(
                            div()
                                .relative()
                                .child(
                                    picker(
                                        "preview-style",
                                        Glyph::Palette,
                                        "Style",
                                        self.style.label(),
                                        28.,
                                        style_open,
                                        chrome,
                                    )
                                    .cursor_pointer()
                                    .on_click(cx.listener(
                                        |this, _, _, cx| this.toggle_menu(Menu::PreviewStyle, cx),
                                    )),
                                )
                                .when(style_open, |this| {
                                    this.child(self.style_menu(Menu::PreviewStyle, chrome, cx))
                                }),
                        )
                        .child(
                            h_flex()
                                .gap(px(2.))
                                .child(
                                    icon_button(
                                        "preview-light",
                                        Glyph::Sun,
                                        28.,
                                        14.,
                                        !dark,
                                        chrome,
                                    )
                                    .cursor_pointer()
                                    .on_click(
                                        |_, window, cx| {
                                            Gallery::set_mode(ThemeMode::Light, window, cx)
                                        },
                                    ),
                                )
                                .child(
                                    icon_button(
                                        "preview-dark",
                                        Glyph::Moon,
                                        28.,
                                        14.,
                                        dark,
                                        chrome,
                                    )
                                    .cursor_pointer()
                                    .on_click(
                                        |_, window, cx| {
                                            Gallery::set_mode(ThemeMode::Dark, window, cx)
                                        },
                                    ),
                                ),
                        )
                        .child(div().w(px(1.)).h(px(14.)).bg(chrome_copy.rule))
                        .child(
                            icon_button("preview-reset", Glyph::RotateCcw, 28., 14., false, chrome)
                                .tooltip(|window, cx| {
                                    isonomic_ui::component::tooltip::Tooltip::new("Reset the demo")
                                        .build(window, cx)
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.reset_story(ix, window, cx)
                                })),
                        )
                    })
                    .child(copy_button("copy-code", source, chrome)),
            )
    }

    /// Builds the demo of the story at `ix` again, as it was when the app
    /// opened.
    fn reset_story(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.stories[ix].update(cx, |story, cx| {
            if let Some(make) = story.make_story {
                story.story = Some(make(window, cx));
                cx.notify();
            }
        });
        cx.notify();
    }

    /// The stage the demo stands on, centred on it.
    fn render_stage(
        &self,
        view: Option<AnyView>,
        paddings: Pixels,
        chrome: &Chrome,
    ) -> impl IntoElement {
        div()
            .id("stage")
            .h(STAGE_HEIGHT)
            .w_full()
            .rounded(STAGE_RADIUS)
            .bg(chrome.stage)
            .border_1()
            .border_color(chrome.stage_border)
            .overflow_hidden()
            .child(
                v_flex()
                    .id("stage-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .items_center()
                    .p(paddings.max(px(24.)))
                    .when_some(view, |this, view| {
                        this.child(
                            div()
                                .my_auto()
                                .w_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .child(view),
                        )
                    }),
            )
    }
}

/// The light and dark switch: a tray of two round buttons, the one in force
/// raised.
fn mode_tray(id: &'static str, dark: bool, chrome: &Chrome) -> impl IntoElement {
    let item = |name: &'static str, glyph: Glyph, on: bool, mode: ThemeMode| {
        let chrome = *chrome;
        div()
            .id(SharedString::from(format!("{id}-{name}")))
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .when(on, |this| {
                this.bg(chrome.raised).border_1().border_color(chrome.ring)
            })
            .when(!on, |this| {
                this.hover(move |this| this.bg(chrome.hover))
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
fn tab_item(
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
        .cursor_pointer()
        .when(on, |this| {
            this.bg(chrome.tab_on)
                .border(px(0.5))
                .border_color(chrome.rule)
                .shadow(chrome.raised_shadow())
        })
        .when(!on, |this| {
            this.hover(move |this| this.bg(chrome.hover))
                .active(move |this| this.bg(chrome.pressed))
        })
        .child(glyph.icon(14., if on { chrome.ink } else { chrome.muted }))
        .child(label(title, if on { chrome.ink } else { chrome.muted }))
}

/// The line that installs the component, with its copy button.
fn install_line(command: String, chrome: &Chrome) -> impl IntoElement {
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
        .cursor_pointer()
        .hover(move |this| this.bg(chrome.primary_hover))
        .active(move |this| this.bg(chrome.primary_hover).opacity(0.9))
        .when(source.is_none(), |this| this.opacity(0.4).cursor_default())
        .child(Glyph::CopyFilled.icon(14., chrome.on_primary))
        .child(label("Copy", chrome.on_primary))
        .when_some(source, |this, (_, _, code)| {
            this.on_click(move |_, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                window.push_notification(Notification::new().message("Copied the code"), cx);
            })
        })
}
