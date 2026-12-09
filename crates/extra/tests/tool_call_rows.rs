// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tool call card as an answered question, and with a detail of its own,
//! in a headless window.

use isonomic_ui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, div, px,
};
use isonomic_ui_extra::{
    inline_diff_review::InlineDiffReview,
    tool_call_card::{ToolCallCard, ToolCallStatus},
};

struct Question;

impl Render for Question {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.)).child(
            ToolCallCard::new("ask", "ask_user", ToolCallStatus::Success)
                .question(
                    "Which account should the March hours be booked to, the client's retainer or the open project?",
                )
                .summary("The open project")
                .duration(std::time::Duration::from_secs(41)),
        )
    }
}

#[isonomic_ui::test]
fn an_answered_question_wraps_with_its_answer_under_it(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let (_, cx) = cx.add_window_view(|_, _| Question);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let question = cx.debug_bounds("tool-call-question").expect("the question");
    let time = cx.debug_bounds("tool-call-time").expect("the time");
    let answer = cx.debug_bounds("tool-call-answer").expect("the answer");
    // More than one line: it wraps rather than clips.
    assert!(
        question.size.height > answer.size.height,
        "{question:?} {answer:?}"
    );
    assert!(answer.top() >= question.bottom(), "{question:?} {answer:?}");
    assert!(question.right() <= px(320.));
    // The time sits level with the question's first line.
    let first_line_middle = question.top() + px(10.);
    assert!(
        (time.center().y - first_line_middle).abs() <= px(1.),
        "{time:?} {question:?}"
    );
}

struct Detail {
    open: bool,
}

impl Render for Detail {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(480.)).child(
            ToolCallCard::new("edit", "edit_file", ToolCallStatus::Success)
                .summary("contracts/terms.md")
                .default_open(self.open)
                .detail(
                    div().debug_selector(|| "the-detail".into()).child(
                        InlineDiffReview::new("terms", "due in thirty days", "due in 14 days")
                            .read_only(true),
                    ),
                )
                .result("{\"ok\":true}"),
        )
    }
}

#[isonomic_ui::test]
fn an_open_card_shows_its_detail_and_a_folded_one_does_not(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let (_, open) = cx.add_window_view(|_, _| Detail { open: true });
    open.update(|window, cx| window.draw(cx).clear(cx));
    assert!(open.debug_bounds("the-detail").is_some());

    let (_, folded) = cx.add_window_view(|_, _| Detail { open: false });
    folded.update(|window, cx| window.draw(cx).clear(cx));
    assert!(folded.debug_bounds("the-detail").is_none());
}

struct ReadOnly;

impl Render for ReadOnly {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(480.)).child(
            InlineDiffReview::new("terms", "due in thirty days", "due in 14 days").read_only(true),
        )
    }
}

#[isonomic_ui::test]
fn a_read_only_review_offers_nothing_to_decide(cx: &mut TestAppContext) {
    use isonomic_ui::{
        ElementId,
        test::{TestQueryExt as _, TestWindowExt as _},
    };
    cx.update(isonomic_ui::init);
    let (_, cx) = cx.add_window_view(|_, _| ReadOnly);
    cx.update(|window, cx| {
        window.render_frame(cx);
        for button in ["accept", "reject", "accept-all", "reject-all"] {
            let id = ElementId::from((ElementId::from("terms"), button));
            assert!(window.try_find(id).is_none(), "{button}");
        }
        assert!(window.try_find_by_label("Changes, 1 change").is_some());
        // No Tab stop: Tab never lands on it.
        window.focus_next(cx);
        window.render_frame(cx);
        let focused = window
            .try_find_by_label("Changes, 1 change")
            .and_then(|e| e.focused());
        assert_ne!(focused, Some(true));
    });
}
