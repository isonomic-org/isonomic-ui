// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Renders Isonomic UI Playground's whole window offscreen, as the app opens
//! it, at 1280 by 832, and writes one PNG per page and state, in light and
//! dark, to `target/window/<theme>/<state>.png` inside this crate's directory
//! (or under `$SCREENSHOT_DIR`):
//!
//! ```sh
//! cargo test -p isonomic-ui-gallery --features test-support --test window
//! ```
//!
//! State names after `--` render a subset: `... --test window -- library code`.
fn main() {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    window::run();
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    println!("window: skipped; GPUI does not supply a headless renderer on this platform");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod window {
    use isonomic_ui::{
        AppContext as _, HeadlessAppContext,
        assets::AllAssets,
        component::{ActiveTheme as _, Theme, ThemeMode},
        px, size,
        test::TestWindowExt as _,
    };
    use isonomic_ui_gallery::{DocPage, Gallery, StoryRoot};
    use std::{path::PathBuf, sync::Arc, time::Duration};

    const WIDTH: f32 = 1280.;
    const HEIGHT: f32 = 832.;

    /// The states drawn: a name, and what puts the window in it.
    type Setup = fn(&mut Gallery, &mut isonomic_ui::Window, &mut isonomic_ui::Context<Gallery>);

    const STATES: &[(&str, Setup)] = &[
        ("library", |gallery, _, cx| gallery.show_library(cx)),
        ("library-search", |gallery, window, cx| {
            gallery.show_library(cx);
            gallery.set_search("but", window, cx);
        }),
        ("introduction", |gallery, _, cx| {
            gallery.show_doc(DocPage::Introduction, cx)
        }),
        ("installation", |gallery, _, cx| {
            gallery.show_doc(DocPage::Installation, cx)
        }),
        ("theming", |gallery, _, cx| {
            gallery.show_doc(DocPage::Theming, cx)
        }),
        ("accessibility", |gallery, _, cx| {
            gallery.show_doc(DocPage::Accessibility, cx)
        }),
        ("using-with-ai", |gallery, _, cx| {
            gallery.show_doc(DocPage::UsingWithAi, cx)
        }),
        ("agent-components", |gallery, _, cx| {
            gallery.show_doc(DocPage::AgentComponents, cx)
        }),
        ("changelog", |gallery, _, cx| {
            gallery.show_doc(DocPage::Changelog, cx)
        }),
        ("design-overview", |gallery, _, cx| {
            gallery.show_doc(DocPage::Overview, cx)
        }),
        ("design-radius", |gallery, _, cx| {
            gallery.show_doc(DocPage::Radius, cx)
        }),
        ("design-motion", |gallery, _, cx| {
            gallery.show_doc(DocPage::Motion, cx)
        }),
        ("design-layers", |gallery, _, cx| {
            gallery.show_doc(DocPage::Layers, cx)
        }),
        ("library-screens", |gallery, _, cx| {
            gallery.show_library_tab("Screens", cx)
        }),
        ("theming-end", |gallery, _, cx| {
            gallery.show_doc(DocPage::Theming, cx);
            gallery.scroll_to_end(cx);
        }),
        ("button-related", |gallery, window, cx| {
            gallery.select_story("Button", window, cx);
            gallery.scroll_to_end(cx);
        }),
        ("button", |gallery, window, cx| {
            gallery.select_story("Button", window, cx);
        }),
        ("button-code", |gallery, window, cx| {
            gallery.select_story("Button", window, cx);
            gallery.show_code(true, cx);
        }),
        ("button-style-menu", |gallery, window, cx| {
            gallery.select_story("Button", window, cx);
            gallery.open_style_menu(cx);
        }),
        ("button-sidebar-hidden", |gallery, window, cx| {
            gallery.select_story("Button", window, cx);
            gallery.set_sidebar_hidden(true, cx);
        }),
    ];

    pub fn run() {
        let out = PathBuf::from(
            std::env::var("SCREENSHOT_DIR").unwrap_or_else(|_| "target/window".into()),
        );
        let filter: Vec<String> = std::env::args()
            .skip(1)
            .filter(|arg| !arg.starts_with('-'))
            .map(|arg| arg.to_lowercase())
            .collect();

        let mut cx = HeadlessAppContext::with_platform(
            isonomic_ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            isonomic_ui::platform::current_headless_renderer,
        );
        cx.allow_parking();
        cx.update(isonomic_ui_gallery::init);

        let mut gallery = None;
        let (handle, _) = cx
            .update(|cx| {
                isonomic_ui::open_window(
                    isonomic_ui::WindowOptions {
                        window_bounds: Some(isonomic_ui::WindowBounds::Windowed(
                            isonomic_ui::Bounds {
                                origin: Default::default(),
                                size: size(px(WIDTH), px(HEIGHT)),
                            },
                        )),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        let view = Gallery::view(None, window, cx);
                        gallery = Some(view.clone());
                        cx.new(|cx| StoryRoot::new("Isonomic UI Playground", view, window, cx))
                    },
                )
            })
            .expect("failed to open the headless window");
        let gallery = gallery.expect("the window holds the gallery");
        cx.run_until_parked();

        let mut written = 0;
        for (mode, dir) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let dir = out.join(dir);
            std::fs::create_dir_all(&dir).expect("failed to create the screenshot directory");
            for (name, setup) in STATES {
                if !filter.is_empty() && !filter.iter().any(|wanted| wanted == name) {
                    continue;
                }
                cx.update(|cx| Theme::change(mode, None, cx));
                cx.update_window(handle, |_, window, cx| {
                    gallery.update(cx, |gallery, cx| {
                        gallery.set_sidebar_hidden(false, cx);
                        gallery.set_search("", window, cx);
                        gallery.show_code(false, cx);
                        gallery.show_library_tab("All", cx);
                        setup(gallery, window, cx);
                    });
                    window.render_frame(cx);
                })
                .unwrap();
                cx.run_until_parked();
                if name.ends_with("-end") || name.ends_with("-related") {
                    // The page's height is known after its first frame:
                    // scroll to its end again now that it is.
                    cx.update_window(handle, |_, window, cx| {
                        gallery.update(cx, |gallery, cx| gallery.scroll_to_end(cx));
                        window.render_frame(cx);
                    })
                    .unwrap();
                    cx.run_until_parked();
                }
                cx.advance_clock(Duration::from_millis(500));
                cx.run_until_parked();
                cx.update_window(handle, |_, window, cx| window.render_frame(cx))
                    .unwrap();
                assert_eq!(cx.update(|cx| cx.theme().is_dark()), mode.is_dark());

                let image = cx
                    .capture_screenshot(handle)
                    .expect("offscreen rendering must be available");
                let path = dir.join(format!("{name}.png"));
                image
                    .save(&path)
                    .unwrap_or_else(|err| panic!("failed to write {}: {err}", path.display()));
                written += 1;
                println!("wrote {}", path.display());
            }
        }
        println!("window: {written} images in {}", out.display());
    }
}
