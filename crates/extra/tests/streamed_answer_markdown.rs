// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The streamed answer with a Markdown body and without its question, in a
//! headless window.

use isonomic_ui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, div, px,
};
use isonomic_ui_extra::streamed_answer::StreamedAnswer;

struct Harness(Entity<StreamedAnswer>);

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.)).child(self.0.clone())
    }
}

const ANSWER: &str =
    "## What changed\n\n- The design seats\n- The **annual** renewal\n\n```\ntotal 1,240\n```\n";

#[isonomic_ui::test]
fn a_markdown_answer_draws_through_the_text_view_and_streams_on(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let (harness, cx) = cx.add_window_view(|_, cx| {
        let answer = cx.new(|cx| {
            let mut answer = StreamedAnswer::new("Why did costs jump?", cx)
                .markdown(true)
                .show_question(false)
                .answer(ANSWER);
            answer.start(cx);
            answer
        });
        Harness(answer)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("streamed-answer-markdown").is_some());
    assert!(cx.debug_bounds("streamed-answer-question").is_none());

    // More text carries on; a shorter text starts over. Neither panics.
    let answer = harness.read_with(cx, |harness, _| harness.0.clone());
    answer.update(cx, |answer, cx| answer.push_text("\nOne more line.", cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    answer.update(cx, |answer, cx| answer.set_answer("Short.", cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("streamed-answer-markdown").is_some());
}

#[isonomic_ui::test]
fn the_question_shows_by_default(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let (_, cx) = cx.add_window_view(|_, cx| {
        Harness(cx.new(|cx| StreamedAnswer::new("Why did costs jump?", cx).answer("Because.")))
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("streamed-answer-question").is_some());
    assert!(cx.debug_bounds("streamed-answer-markdown").is_none());
}
