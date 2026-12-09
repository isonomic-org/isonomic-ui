// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A story opened on its own, as the component checks open it, leaves out
//! its documentation; the gallery keeps it.

// The glob also carries GPUI's `test` attribute; keep the built-in one for `#[test]`.
use super::*;
#[allow(unused_imports)]
use core::prelude::v1::test;

/// Building every story takes more stack than a test thread has in a debug
/// build, as in `every_story_tests`.
#[test]
fn a_story_on_its_own_has_no_documentation() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let mut cx = TestAppContext::single();
            check_documentation(&mut cx);
            cx.quit();
        })
        .expect("the test thread starts")
        .join()
        .expect("the documentation is where it belongs");
}

fn check_documentation(cx: &mut TestAppContext) {
    cx.update(|cx| {
        isonomic_ui::init(cx);
        AppState::init(cx);
        themes::init(cx);
        stories::init(cx);
    });
    let documented = |embedded: bool, cx: &mut TestAppContext| {
        let (handle, gallery) = cx
            .update(|cx| {
                isonomic_ui::open_window(WindowOptions::default(), cx, |window, cx| {
                    if embedded {
                        Gallery::embedded_view("Accordion", window, cx)
                    } else {
                        cx.new(|cx| Gallery::new(Some("Accordion"), window, cx))
                    }
                })
            })
            .expect("the window opens");
        let count = cx.update(|cx| gallery.read(cx).documented_stories(cx));
        cx.update_window(handle, |_, window, _| window.remove_window())
            .unwrap();
        count
    };
    assert!(documented(false, cx) > 0, "the gallery shows documentation");
    assert_eq!(documented(true, cx), 0, "a story on its own shows none");
}
