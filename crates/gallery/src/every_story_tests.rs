// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every page of the gallery, opened and drawn once, so a story that stops
//! the app when it is shown fails a test instead: a debug assertion of the
//! element it builds, or a panic on its first frame, before its size is
//! known.

// The glob also carries GPUI's `test` attribute; keep the built-in one for `#[test]`.
use super::*;
#[allow(unused_imports)]
use core::prelude::v1::test;

/// The whole gallery draws deeper than a test thread's stack allows in a
/// debug build, so the test runs on a thread with the room an application's
/// main thread has.
#[test]
fn every_page_draws() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let mut cx = TestAppContext::single();
            draw_every_page(&mut cx);
            cx.quit();
        })
        .expect("the test thread starts")
        .join()
        .expect("every page draws");
}

fn draw_every_page(cx: &mut TestAppContext) {
    // `crate::init` without the translations, which a process can extend
    // only once and another test already does.
    cx.update(|cx| {
        isonomic_ui::init(cx);
        AppState::init(cx);
        themes::init(cx);
        stories::init(cx);
    });
    // In a window of the kit's own, as the app opens it: stories reach
    // the window's dialogs and focused input through its root.
    let (handle, gallery) = cx
        .update(|cx| {
            isonomic_ui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(1200.), px(900.)),
                    })),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| Gallery::new(None, window, cx)),
            )
        })
        .expect("the window opens");
    let names = cx.update(|cx| gallery.read(cx).page_names(cx));
    assert!(names.len() > 100, "the gallery lists its pages");

    for name in &names {
        // Shown with the panic, so a failure names the page.
        eprintln!("drawing {name}");
        cx.update_window(handle, |_, window, cx| {
            let shown = gallery.update(cx, |gallery, cx| gallery.select_story(name, window, cx));
            assert!(shown, "{name} is listed");
        })
        .unwrap();
        // The first frame lays the story out at no size; the next ones
        // draw it measured.
        for _ in 0..2 {
            cx.run_until_parked();
            cx.update_window(handle, |_, window, cx| window.draw(cx).clear(cx))
                .unwrap();
        }
    }
}
