// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Playground's own look: the colours, faces and small parts of the
//! window around the stories. The stories keep the theme; the chrome is drawn
//! in fixed neutrals, light or dark with the theme's mode. Its icons are the
//! library's own; only the app's mark is drawn here.

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::component::{ActiveTheme as _, Icon};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

/// An icon of the chrome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Glyph {
    BookOpen,
    Bookmark,
    BookmarkFilled,
    CaretRight,
    Check,
    ChevronDown,
    ChevronRight,
    Code,
    CopyFilled,
    Eye,
    Library,
    Mark,
    Moon,
    Palette,
    PanelLeft,
    RotateCcw,
    Search,
    Sun,
}

impl Glyph {
    /// The library's icon drawn for the glyph; `None` for the app's mark.
    fn catalog(self) -> Option<CatalogIcon> {
        Some(match self {
            Glyph::BookOpen => CatalogIcon::BookOpen,
            Glyph::Bookmark => CatalogIcon::Bookmark,
            Glyph::BookmarkFilled => CatalogIcon::BookmarkFilled,
            Glyph::CaretRight => CatalogIcon::CaretRight,
            Glyph::Check => CatalogIcon::Checkmark,
            Glyph::ChevronDown => CatalogIcon::ChevronDown,
            Glyph::ChevronRight => CatalogIcon::ChevronRight,
            Glyph::Code => CatalogIcon::Code,
            Glyph::CopyFilled => CatalogIcon::Copy,
            Glyph::Eye => CatalogIcon::View,
            Glyph::Library => CatalogIcon::Catalog,
            Glyph::Mark => return None,
            Glyph::Moon => CatalogIcon::Moon,
            Glyph::Palette => CatalogIcon::ColorPalette,
            Glyph::PanelLeft => CatalogIcon::OpenPanelLeft,
            Glyph::RotateCcw => CatalogIcon::Reset,
            Glyph::Search => CatalogIcon::Search,
            Glyph::Sun => CatalogIcon::Sun,
        })
    }

    /// The icon at `size`, in `color`.
    pub(crate) fn icon(self, size: f32, color: Hsla) -> Icon {
        match self.catalog() {
            Some(name) => Icon::new(name),
            None => Icon::empty().data(include_bytes!("../../resources/icons/mark.svg")),
        }
        .size(px(size))
        .flex_none()
        .text_color(color)
    }
}

/// The app's mark, drawn at `size` in the colour of headings.
pub(crate) fn logo_mark(size: f32, chrome: &Chrome) -> impl IntoElement {
    Glyph::Mark.icon(size, chrome.strong)
}

/// The chrome's colours.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Chrome {
    pub dark: bool,
    /// Behind the sidebar and the window's strip.
    pub window: Hsla,
    /// The panel that holds the page.
    pub panel: Hsla,
    /// The panel's edge.
    pub panel_border: Hsla,
    /// Text at full strength.
    pub ink: Hsla,
    /// Headings and values, a little softer than `ink`.
    pub strong: Hsla,
    /// Secondary text: descriptions, rows not chosen.
    pub muted: Hsla,
    /// The words of a ghost control.
    pub soft: Hsla,
    /// Quiet text: labels over groups, crumbs.
    pub faint: Hsla,
    /// Placeholders and line numbers.
    pub ghost: Hsla,
    /// The quietest text: the category under a search result.
    pub dim: Hsla,
    /// Icons in rows and controls.
    pub icon: Hsla,
    /// Strokes of small icons in controls.
    pub icon_soft: Hsla,
    /// Chevrons.
    pub chevron: Hsla,
    /// Under the pointer.
    pub hover: Hsla,
    /// Held down.
    pub pressed: Hsla,
    /// The row or option chosen.
    pub selected: Hsla,
    /// A tray of choices, and the pills of the header.
    pub tray: Hsla,
    /// Fields and raised controls.
    pub raised: Hsla,
    /// The chosen tab of a tray.
    pub tab_on: Hsla,
    /// The fine edge of a raised control.
    pub raised_border: Hsla,
    /// The edge of a raised control under the pointer.
    pub raised_border_hover: Hsla,
    /// The edge of the chosen item of a tray.
    pub ring: Hsla,
    /// The stage under a demo and the code.
    pub stage: Hsla,
    /// The stage's edge.
    pub stage_border: Hsla,
    /// The primary control's fill.
    pub primary: Hsla,
    /// The primary control's fill under the pointer.
    pub primary_hover: Hsla,
    /// Text on the primary control.
    pub on_primary: Hsla,
    /// Hairlines between parts.
    pub rule: Hsla,
    /// Code: keywords.
    pub code_keyword: Hsla,
    /// Code: strings and characters.
    pub code_string: Hsla,
}

fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

fn black(alpha: f32) -> Hsla {
    hsla(0., 0., 0., alpha)
}

fn white(alpha: f32) -> Hsla {
    hsla(0., 0., 1., alpha)
}

impl Chrome {
    fn light() -> Chrome {
        Chrome {
            dark: false,
            window: hex(0xf5f5f5),
            panel: hex(0xffffff),
            panel_border: black(0.08),
            ink: hex(0x0a0a0a),
            strong: black(0.88),
            muted: hex(0x737373),
            soft: black(0.61),
            faint: black(0.45),
            ghost: black(0.30),
            dim: black(0.27),
            icon: hex(0x737373),
            icon_soft: black(0.45),
            chevron: black(0.40),
            hover: black(0.04),
            pressed: black(0.08),
            selected: black(0.06),
            tray: black(0.04),
            raised: hex(0xffffff),
            tab_on: hex(0xffffff),
            raised_border: black(0.08),
            raised_border_hover: black(0.16),
            ring: hex(0xe5e5e5),
            stage: hex(0xfafafa),
            stage_border: hsla(0., 0., 0.039, 0.10),
            primary: black(0.88),
            primary_hover: black(0.80),
            on_primary: hex(0xfcfcfc),
            rule: black(0.06),
            code_keyword: hex(0xcf214a),
            code_string: hex(0x17783d),
        }
    }

    /// The chrome for the theme in force.
    pub(crate) fn of(cx: &App) -> Chrome {
        if cx.theme().is_dark() {
            Self::dark()
        } else {
            Self::light()
        }
    }

    fn dark() -> Chrome {
        Chrome {
            dark: true,
            window: hex(0x2a2a2d),
            panel: hex(0x1c1c1e),
            panel_border: white(0.14),
            ink: white(0.90),
            strong: white(0.90),
            muted: white(0.46),
            soft: white(0.62),
            faint: white(0.45),
            ghost: white(0.30),
            dim: white(0.30),
            icon: white(0.46),
            icon_soft: white(0.50),
            chevron: white(0.46),
            hover: white(0.05),
            pressed: white(0.10),
            selected: white(0.08),
            tray: white(0.04),
            raised: hex(0x1c1c1e),
            tab_on: hex(0x2c2c2f),
            raised_border: white(0.14),
            raised_border_hover: white(0.24),
            ring: white(0.14),
            stage: white(0.04),
            stage_border: white(0.20),
            primary: white(0.90),
            primary_hover: white(0.80),
            on_primary: hex(0x161618),
            rule: white(0.08),
            code_keyword: hex(0xff7a93),
            code_string: hex(0x6fd394),
        }
    }

    /// The soft shadow under a raised control.
    pub(crate) fn raised_shadow(&self) -> Vec<BoxShadow> {
        let (near, far) = if self.dark {
            (black(0.40), black(0.20))
        } else {
            (black(0.10), black(0.05))
        };
        vec![
            BoxShadow {
                color: near,
                offset: point(px(0.), px(1.)),
                blur_radius: px(1.),
                spread_radius: px(-1.),
                inset: false,
            },
            BoxShadow {
                color: far,
                offset: point(px(0.), px(1.)),
                blur_radius: px(2.),
                spread_radius: px(0.),
                inset: false,
            },
        ]
    }

    /// The shadow under a menu.
    pub(crate) fn menu_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: black(if self.dark { 0.5 } else { 0.16 }),
            offset: point(px(0.), px(12.)),
            blur_radius: px(32.),
            spread_radius: px(-8.),
            inset: false,
        }]
    }
}

/// The face of the chrome.
pub(crate) const SANS: &str = isonomic_ui::assets::SANS;

/// The face of code.
pub(crate) const MONO: &str = isonomic_ui::assets::MONO;

/// Text of the chrome: Plex Sans at `size` on a line of `line`.
pub(crate) fn text(size: f32, line: f32, weight: FontWeight, color: Hsla) -> Div {
    div()
        .font_family(SANS)
        .text_size(px(size))
        .line_height(px(line))
        .font_weight(weight)
        .text_color(color)
}

/// The face of running text.
pub(crate) const SERIF: &str = isonomic_ui::assets::SERIF;

/// Running text: descriptions and paragraphs, in Plex Serif at `size` on a
/// line of `line`.
pub(crate) fn body(size: f32, line: f32, color: Hsla) -> Div {
    text(size, line, FontWeight::NORMAL, color).font_family(SERIF)
}

/// A label of a control: 500 at 13 on 20.
pub(crate) fn label(content: impl Into<SharedString>, color: Hsla) -> Div {
    text(13., 20., FontWeight::MEDIUM, color)
        .whitespace_nowrap()
        .child(content.into())
}

/// A round control holding one icon, quiet until the pointer is on it.
pub(crate) fn icon_button(
    id: impl Into<ElementId>,
    glyph: Glyph,
    size: f32,
    icon_size: f32,
    on: bool,
    chrome: &Chrome,
) -> Stateful<Div> {
    let chrome = *chrome;
    div()
        .id(id)
        .size(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .when(on, |this| this.bg(chrome.tray))
        .hover(move |this| this.bg(chrome.hover))
        .active(move |this| this.bg(chrome.pressed))
        .child(glyph.icon(icon_size, if on { chrome.ink } else { chrome.chevron }))
}

/// A pill of the header: the tray's fill, 28 high, round ends.
pub(crate) fn pill(id: impl Into<ElementId>, chrome: &Chrome) -> Stateful<Div> {
    let chrome = *chrome;
    div()
        .id(id)
        .h(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .rounded(px(14.))
        .bg(chrome.tray)
        .cursor_pointer()
        .hover(move |this| this.bg(chrome.selected))
        .active(move |this| this.bg(chrome.pressed))
}

/// A ghost control with an icon, a label and its value, and a chevron: the
/// Style and Section pickers.
pub(crate) fn picker(
    id: impl Into<ElementId>,
    glyph: Glyph,
    name: &'static str,
    value: impl Into<SharedString>,
    height: f32,
    open: bool,
    chrome: &Chrome,
) -> Stateful<Div> {
    let chrome = *chrome;
    div()
        .id(id)
        .h(px(height))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(8.))
        .pr(px(10.))
        .rounded(px(6.))
        .cursor_pointer()
        .when(open, |this| this.bg(chrome.tray))
        .hover(move |this| this.bg(chrome.hover))
        .active(move |this| this.bg(chrome.pressed))
        .child(glyph.icon(16., chrome.icon))
        .child(
            div()
                .flex()
                .gap(px(6.))
                .child(label(name, chrome.ink))
                .child(label(value, chrome.faint).font_weight(FontWeight::NORMAL)),
        )
        .child(Glyph::ChevronDown.icon(14., chrome.muted))
}

/// The panel of a menu, under the control that opened it.
pub(crate) fn menu_panel(width: f32, chrome: &Chrome) -> Div {
    div()
        .w(px(width))
        .p(px(4.))
        .flex()
        .flex_col()
        .bg(chrome.raised)
        .border(px(0.5))
        .border_color(if chrome.dark {
            white(0.12)
        } else {
            black(0.10)
        })
        .rounded(px(12.))
        .shadow(chrome.menu_shadow())
}

/// The title over a menu's options.
pub(crate) fn menu_title(title: &'static str, chrome: &Chrome) -> Div {
    div()
        .pt(px(6.))
        .pb(px(4.))
        .px(px(10.))
        .child(text(12., 16., FontWeight::MEDIUM, chrome.dim).child(title))
}

/// An option of a menu, checked when it is the one in force.
pub(crate) fn menu_item(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    checked: bool,
    chrome: &Chrome,
) -> Stateful<Div> {
    let chrome = *chrome;
    div()
        .id(id)
        .h(px(32.))
        .px(px(10.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(9.))
        .rounded(px(8.))
        .cursor_pointer()
        .hover(move |this| this.bg(chrome.hover))
        .active(move |this| this.bg(chrome.pressed))
        .child(
            label(title, if checked { chrome.strong } else { chrome.soft })
                .when(!checked, |this| this.font_weight(FontWeight::NORMAL)),
        )
        .when(checked, |this| {
            this.child(Glyph::Check.icon(14., chrome.strong))
        })
}
