// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The modules and types of components that were renamed, under their
//! former names, so that code written against them keeps building while it
//! moves to the new ones. Each is deprecated and goes in a later release.

/// The copy button under its former name.
pub mod clipboard {
    /// Renamed [`CopyButton`](crate::copy_button::CopyButton).
    #[deprecated(note = "renamed to `copy_button::CopyButton`")]
    pub type Clipboard = crate::copy_button::CopyButton;
}

/// The key hint under its former name.
pub mod kbd {
    pub use crate::key_hint::{KeyPlatform, spoken_keystroke, spoken_keystroke_for};

    /// Renamed [`KeyHint`](crate::key_hint::KeyHint).
    #[deprecated(note = "renamed to `key_hint::KeyHint`")]
    pub type Kbd = crate::key_hint::KeyHint;
}

/// The drawer under its former name.
pub mod sheet {
    /// Renamed [`Drawer`](crate::drawer::Drawer).
    #[deprecated(note = "renamed to `drawer::Drawer`")]
    pub type Sheet = crate::drawer::Drawer;

    /// Renamed [`DrawerSettings`](crate::drawer::DrawerSettings).
    #[deprecated(note = "renamed to `drawer::DrawerSettings`")]
    pub type SheetSettings = crate::drawer::DrawerSettings;
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    // Each former name is the very type it was renamed to.
    #[test]
    fn former_names_are_the_new_types() {
        let _: fn(super::clipboard::Clipboard) -> crate::copy_button::CopyButton = |x| x;
        let _: fn(super::kbd::Kbd) -> crate::key_hint::KeyHint = |x| x;
        let _: fn(super::sheet::Sheet) -> crate::drawer::Drawer = |x| x;
        let _: fn(super::sheet::SheetSettings) -> crate::drawer::DrawerSettings = |x| x;
    }

    // The window's former sheet methods still name the drawer ones.
    #[gpui::test]
    fn former_sheet_methods_open_and_close_the_drawer(cx: &mut gpui::TestAppContext) {
        use crate::WindowExt as _;
        use gpui::AppContext as _;
        cx.update(crate::init);
        let content = cx.new(|_| gpui::Empty);
        let window = cx.update(|cx| {
            cx.open_window(Default::default(), |window, cx| {
                cx.new(|cx| crate::Root::new(content.clone(), window, cx))
            })
            .unwrap()
        });
        let mut cx = gpui::VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| {
            window.open_sheet(cx, |sheet, _, _| sheet.title("Details"));
            assert!(window.has_active_sheet(cx));
            assert!(window.has_active_drawer(cx));
            window.close_sheet(cx);
            assert!(!window.has_active_drawer(cx));
            window.open_sheet_at(crate::Placement::Left, cx, |sheet, _, _| {
                sheet.title("Files")
            });
            assert!(window.has_active_drawer(cx));
            window.close_drawer(cx);
            assert!(!window.has_active_sheet(cx));
        });
    }
}
