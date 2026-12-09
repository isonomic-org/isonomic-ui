// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tokens docs/design-language.md names for a full-window page, such as
//! onboarding, read in both appearances: each text colour meets 4.5:1 on the
//! surface it sits on, in light and in dark.

use gpui::{Hsla, Rgba, TestAppContext};
use isonomic_ui_component::{
    ActiveTheme as _,
    theme::{Theme, ThemeMode},
};

/// WCAG 2.1 relative luminance.
fn luminance(color: Hsla) -> f32 {
    let channel = |c: f32| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let rgb: Rgba = color.into();
    0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
}

fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    let (lighter, darker) = if a > b { (a, b) } else { (b, a) };
    (lighter + 0.05) / (darker + 0.05)
}

#[gpui::test]
fn a_full_window_page_reads_in_both_appearances(cx: &mut TestAppContext) {
    cx.update(isonomic_ui_component::init);
    let mut pages = Vec::new();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        cx.update(|cx| {
            Theme::change(mode, None, cx);
            let theme = cx.theme();
            let page = theme.background;
            // Translucent fills sit on the page.
            let on_page = |fill: Hsla| page.blend(fill);
            let pairs = [
                ("ink on the page", theme.foreground, page),
                ("quiet text on the page", theme.muted_foreground, page),
                (
                    "quiet text on a field or card fill",
                    theme.muted_foreground,
                    on_page(theme.muted),
                ),
                (
                    "sidebar text on the sidebar",
                    theme.sidebar_foreground,
                    on_page(theme.sidebar),
                ),
                (
                    "a selected step's mark",
                    theme.primary_foreground,
                    theme.primary,
                ),
                (
                    "a step to come's number",
                    theme.secondary_foreground,
                    on_page(theme.secondary),
                ),
            ];
            for (what, text, surface) in pairs {
                let ratio = contrast(text, surface);
                assert!(ratio >= 4.5, "{mode:?}: {what} is {ratio:.2}:1");
            }
            pages.push(page);
        });
    }
    assert_ne!(pages[0], pages[1], "the page follows the appearance");
}
