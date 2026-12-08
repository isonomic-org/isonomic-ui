// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::assets::AllAssets;
use isonomic_ui_gallery::{Gallery, create_new_window, init};

fn main() {
    let app = isonomic_ui::application().with_assets(AllAssets);

    // Parse `cargo run -- <story_name>`
    let name = std::env::args().nth(1);

    app.run(move |cx| {
        init(cx);
        // Required for system notifications on Windows; macOS only shows them
        // when running from a bundled .app.
        cx.set_app_identity("com.isonomic.ui.gallery", "Isonomic UI Playground");
        #[cfg(target_os = "macos")]
        macos::set_dock_icon();
        cx.activate(true);

        create_new_window(
            "Isonomic UI Playground",
            move |window, cx| Gallery::view(name.as_deref(), window, cx),
            cx,
        );
    });
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    /// The app icon, the same file the app bundle carries (see
    /// `script/bundle-macos`).
    const APP_ICON: &[u8] = include_bytes!("../resources/macos/AppIcon.icns");

    /// Shows the app icon in the Dock and the app switcher. A bundled app gets
    /// it from its `Info.plist`; `cargo run` starts a bare binary, which
    /// macOS would show with the generic icon of an executable.
    pub(super) fn set_dock_icon() {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let data = NSData::with_bytes(APP_ICON);
        let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
            return;
        };
        // SAFETY: on the main thread, with an image that was decoded.
        unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) };
    }
}
