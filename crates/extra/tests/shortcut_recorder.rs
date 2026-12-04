// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The shortcut recorder and the confirm popover in a headless window:
//! recording by pointer and by keyboard, cancelling and clearing, and
//! confirming or cancelling a question.

use std::{cell::RefCell, rc::Rc};

use isonomic_ui::{
    AppContext as _, Bounds, Context, ElementId, IntoElement, ParentElement as _, Point, Render,
    Role, SharedString, Styled as _, TestAppContext, Window, WindowBounds, WindowHandle,
    WindowOptions,
    base::Root,
    component::button::Button,
    div, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use isonomic_ui_extra::{
    confirm_popover::ConfirmPopover, shortcut_keys::KeyPlatform,
    shortcut_recorder::ShortcutRecorder,
};

#[derive(Default)]
struct Shared {
    shortcut: Option<SharedString>,
    changes: usize,
    confirmed: usize,
}

struct Harness {
    shared: Rc<RefCell<Shared>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let value = self.shared.borrow().shortcut.clone();
        let change = self.shared.clone();
        let confirm = self.shared.clone();
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                ShortcutRecorder::new("rec", value)
                    .label("Open search")
                    .platform(KeyPlatform::Linux)
                    .on_change(move |next, window, _| {
                        let mut shared = change.borrow_mut();
                        shared.shortcut = next;
                        shared.changes += 1;
                        window.refresh();
                    }),
            )
            .child(
                ConfirmPopover::new(
                    "ask",
                    Button::new("delete").label("Delete draft"),
                    "Delete this draft?",
                )
                .description("It cannot be undone.")
                .confirm_label("Delete")
                .destructive()
                .on_confirm(move |_, _| confirm.borrow_mut().confirmed += 1),
            )
    }
}

fn open(cx: &mut TestAppContext) -> (WindowHandle<Root>, Rc<RefCell<Shared>>) {
    let shared: Rc<RefCell<Shared>> = Rc::default();
    let inner = shared.clone();
    cx.update(isonomic_ui::init);
    let window = cx.update(|cx| {
        isonomic_ui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point::default(),
                    size: size(px(640.), px(480.)),
                })),
                ..Default::default()
            },
            cx,
            move |_, cx| cx.new(|_| Harness { shared: inner }),
        )
        .expect("open test window")
        .0
        .downcast::<Root>()
        .expect("Base Root")
    });
    (window, shared)
}

fn act(
    cx: &mut TestAppContext,
    window: WindowHandle<Root>,
    f: impl FnOnce(&mut Window, &mut isonomic_ui::App),
) {
    cx.update_window(window.into(), |_, window, cx| f(window, cx))
        .unwrap();
    cx.run_until_parked();
}

fn label_of(cx: &mut TestAppContext, window: WindowHandle<Root>, id: &'static str) -> String {
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.find(id).label().unwrap_or_default().to_string()
    })
    .unwrap()
}

fn part(id: &'static str, part: &'static str) -> ElementId {
    ElementId::NamedChild(ElementId::from(id).into(), part.into())
}

#[isonomic_ui::test]
fn click_records_a_modified_key_and_backspace_clears(cx: &mut TestAppContext) {
    let (window, shared) = open(cx);
    assert_eq!(
        label_of(cx, window, "rec"),
        "Open search: none. Press to record a new shortcut"
    );

    act(cx, window, |w, cx| w.click("rec", cx));
    assert!(label_of(cx, window, "rec").contains("recording"));

    // A bare key is not a shortcut: recording carries on.
    act(cx, window, |w, cx| w.press("k", cx));
    assert_eq!(shared.borrow().changes, 0);
    assert!(label_of(cx, window, "rec").contains("recording"));

    act(cx, window, |w, cx| w.press("ctrl-shift-k", cx));
    assert_eq!(shared.borrow().shortcut.as_deref(), Some("mod-shift-k"));
    assert_eq!(
        label_of(cx, window, "rec"),
        "Open search: Control Shift K. Press to record a new shortcut"
    );

    // Enter starts recording again from the keyboard; Escape stops it unchanged.
    act(cx, window, |w, cx| w.press("enter", cx));
    assert!(label_of(cx, window, "rec").contains("recording"));
    act(cx, window, |w, cx| w.press("escape", cx));
    assert_eq!(shared.borrow().shortcut.as_deref(), Some("mod-shift-k"));
    assert!(!label_of(cx, window, "rec").contains("recording"));

    act(cx, window, |w, cx| w.press("space", cx));
    act(cx, window, |w, cx| w.press("backspace", cx));
    assert_eq!(shared.borrow().shortcut, None);
    assert_eq!(shared.borrow().changes, 2);
}

#[isonomic_ui::test]
fn leaving_the_field_stops_recording(cx: &mut TestAppContext) {
    let (window, shared) = open(cx);
    act(cx, window, |w, cx| w.click("rec", cx));
    assert!(label_of(cx, window, "rec").contains("recording"));

    // Tab still moves on while recording, and leaving ends the recording.
    act(cx, window, |w, cx| w.press("tab", cx));
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("rec").focused(), Some(false), "focus moved on");
    })
    .unwrap();
    cx.run_until_parked();
    act(cx, window, |w, cx| w.press("shift-tab", cx));
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(
            window.find("rec").focused() == Some(true),
            "back on the field"
        );
    })
    .unwrap();
    assert!(
        !label_of(cx, window, "rec").contains("recording"),
        "coming back does not resume recording"
    );

    // A modified key now does nothing until recording starts again.
    act(cx, window, |w, cx| w.press("ctrl-k", cx));
    assert_eq!(shared.borrow().changes, 0);
}

#[isonomic_ui::test]
fn the_clear_button_clears_and_the_field_shows_the_pointer(cx: &mut TestAppContext) {
    let (window, shared) = open(cx);
    act(cx, window, |w, cx| w.click("rec", cx));
    act(cx, window, |w, cx| w.press("alt-f4", cx));
    assert_eq!(shared.borrow().shortcut.as_deref(), Some("alt-f4"));

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("rec").shows_pointer(), "the field is pressable");
        let clear = window.find_by_label("Clear Open search");
        assert_eq!(clear.role(), Some(Role::Button));
    })
    .unwrap();
    act(cx, window, |w, cx| w.click(part("rec", "clear"), cx));
    assert_eq!(shared.borrow().shortcut, None);
}

#[isonomic_ui::test]
fn the_confirm_popover_runs_only_on_confirm(cx: &mut TestAppContext) {
    let (window, shared) = open(cx);
    act(cx, window, |w, cx| w.click("delete", cx));
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        let body = window.find_by_label("Delete this draft? It cannot be undone.");
        assert_eq!(body.role(), Some(Role::AlertDialog));
    })
    .unwrap();

    act(cx, window, |w, cx| w.click(part("ask", "cancel"), cx));
    assert_eq!(shared.borrow().confirmed, 0);
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(
            window.try_find_by_label("Cancel").is_none(),
            "Cancel closes it"
        );
    })
    .unwrap();

    act(cx, window, |w, cx| w.click("delete", cx));
    act(cx, window, |w, cx| w.click(part("ask", "confirm"), cx));
    assert_eq!(shared.borrow().confirmed, 1);
}
