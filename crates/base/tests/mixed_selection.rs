// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One drag across a TextView set between two plain selectable runs copies
//! the three in the order they read, on every run.
#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

use gpui::{
    AppContext as _, Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, PlatformInput, Point, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, point, px,
};
use isonomic_ui_base::{
    SelectableText, TextSelection, TextSelectionLayer, TextView, TextViewState,
};

const ROW: f32 = 40.;
/// What the three rows copy as, top to bottom.
const READS: &str = "First line\nMiddle line\nLast line";
/// Blank space over the text.
const GAP: f32 = 40.;

struct Mixed {
    middle: Entity<TextViewState>,
}

impl Render for Mixed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(400.))
            .h(px(600.))
            .flex()
            .flex_col()
            .child(TextSelectionLayer)
            .child(div().h(px(GAP)))
            .child(
                div()
                    .h(px(ROW))
                    .child(SelectableText::new("first", "First line")),
            )
            .child(div().h(px(ROW)).child(TextView::new(&self.middle)))
            .child(
                div()
                    .h(px(ROW))
                    .child(SelectableText::new("last", "Last line")),
            )
    }
}

fn open(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(isonomic_ui_base::init);
    let (_, cx) = cx.add_window_view(|_, cx| Mixed {
        middle: cx.new(|cx| TextViewState::markdown("Middle line", cx)),
    });
    cx.run_until_parked();
    // A second frame commits the paint order of every participant.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx
}

fn send(input: PlatformInput, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.dispatch_event(input, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn drag(from: Point<Pixels>, to: Point<Pixels>, cx: &mut VisualTestContext) -> String {
    send(
        PlatformInput::MouseDown(MouseDownEvent {
            position: from,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    send(
        PlatformInput::MouseMove(MouseMoveEvent {
            position: to,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }),
        cx,
    );
    let text = cx.update(TextSelection::selected_text);
    send(
        PlatformInput::MouseUp(MouseUpEvent {
            position: to,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 1,
        }),
        cx,
    );
    text
}

#[gpui::test]
fn a_text_view_between_plain_runs_copies_in_reading_order(cx: &mut TestAppContext) {
    let cx = open(cx);
    // The order used to depend on registration timing; repeat the gesture.
    for _ in 0..3 {
        let text = drag(
            point(px(1.), px(GAP + 8.)),
            point(px(300.), px(GAP + ROW * 2. + 8.)),
            cx,
        );
        assert_eq!(text, READS);
    }
}

#[gpui::test]
fn dragging_up_copies_the_same_order(cx: &mut TestAppContext) {
    let cx = open(cx);
    let text = drag(
        point(px(300.), px(GAP + ROW * 2. + 8.)),
        point(px(1.), px(GAP + 8.)),
        cx,
    );
    assert_eq!(text, READS);
}

#[gpui::test]
fn a_drag_between_blank_points_selects_the_lines_between(cx: &mut TestAppContext) {
    let cx = open(cx);
    // Straight down the blank right edge, from over the text to under it.
    let text = drag(point(px(398.), px(4.)), point(px(398.), px(590.)), cx);
    assert_eq!(text, READS);
    // And back up, ending over the text again.
    let text = drag(point(px(398.), px(590.)), point(px(398.), px(4.)), cx);
    assert_eq!(text, READS);
}

#[gpui::test]
fn a_drag_that_covers_no_whole_line_selects_nothing(cx: &mut TestAppContext) {
    let cx = open(cx);
    // Within the blank space over the text.
    assert_eq!(
        drag(point(px(200.), px(4.)), point(px(200.), px(30.)), cx),
        ""
    );
    // Within the blank space under it.
    let below = GAP + 3. * ROW + 20.;
    assert_eq!(
        drag(point(px(200.), px(below)), point(px(200.), px(590.)), cx),
        ""
    );
}
