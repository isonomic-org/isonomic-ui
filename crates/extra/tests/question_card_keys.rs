// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The question card from the keyboard, in a headless window: a question
//! that must be answered with one of its options.

use std::{cell::RefCell, rc::Rc};

use isonomic_ui::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Point, Render,
    Styled as _, Subscription, TestAppContext, Window, WindowBounds, WindowHandle, WindowOptions,
    base::Root, div, px, size, test::TestWindowExt as _,
};
use isonomic_ui_extra::question_card::{
    Question, QuestionAnswer, QuestionCard, QuestionCardEvent, QuestionOption,
};

struct Harness {
    card: Entity<QuestionCard>,
    answers: Vec<QuestionAnswer>,
    _events: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p_4().child(self.card.clone())
    }
}

fn open(cx: &mut TestAppContext, question: Question) -> (WindowHandle<Root>, Entity<Harness>) {
    cx.update(isonomic_ui::init);
    let slot: Rc<RefCell<Option<Entity<Harness>>>> = Default::default();
    let kept = slot.clone();
    let window = cx.update(|cx| {
        let bounds = Bounds {
            origin: Point::default(),
            size: size(px(800.), px(400.)),
        };
        isonomic_ui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            move |window, cx| {
                let view = cx.new(|cx| {
                    let card = cx.new(|cx| QuestionCard::new(window, cx).questions([question]));
                    let events = cx.subscribe(&card, |this: &mut Harness, _, event, _| {
                        if let QuestionCardEvent::Answered { answer, .. } = event {
                            this.answers.push(answer.clone());
                        }
                    });
                    Harness {
                        card,
                        answers: Vec::new(),
                        _events: events,
                    }
                });
                *kept.borrow_mut() = Some(view.clone());
                view
            },
        )
        .expect("open test window")
        .0
        .downcast::<Root>()
        .expect("Base Root")
    });
    let view = slot.borrow().clone().expect("harness view");
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        view.read(cx)
            .card
            .clone()
            .update(cx, |card, cx| card.reveal(window, cx));
    })
    .unwrap();
    (window, view)
}

fn press(window: WindowHandle<Root>, key: &str, cx: &mut TestAppContext) {
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.press(key, cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn three() -> Question {
    Question::new("currency", "Which currency?")
        .option(QuestionOption::new("eur", "Euro"))
        .option(QuestionOption::new("usd", "Dollar"))
        .option(QuestionOption::new("gbp", "Pound"))
}

#[isonomic_ui::test]
fn without_own_words_the_keys_stay_on_the_options(cx: &mut TestAppContext) {
    let (window, view) = open(cx, three().own_words(false));
    // The number after the last option belonged to the field: now nothing.
    press(window, "4", cx);
    // Down past the last option stays on it, and Enter picks it.
    for _ in 0..5 {
        press(window, "down", cx);
    }
    press(window, "enter", cx);
    cx.update(|cx| {
        assert_eq!(
            view.read(cx).answers,
            [QuestionAnswer::Option("gbp".into())]
        );
    });
}

#[isonomic_ui::test]
fn with_own_words_down_from_the_last_option_reaches_the_field(cx: &mut TestAppContext) {
    let (window, view) = open(cx, three());
    for _ in 0..3 {
        press(window, "down", cx);
    }
    // The keyboard is in the field, so Enter on an empty field answers
    // nothing.
    press(window, "enter", cx);
    cx.update(|cx| assert!(view.read(cx).answers.is_empty()));
}

#[isonomic_ui::test]
fn several_picks_without_own_words_send_with_enter(cx: &mut TestAppContext) {
    let (window, view) = open(cx, three().multiple(true).own_words(false));
    // Enter with nothing ticked does nothing; then 2 and 3 tick, Enter sends.
    for key in ["enter", "2", "3", "enter"] {
        press(window, key, cx);
    }
    cx.update(|cx| {
        assert_eq!(
            view.read(cx).answers,
            [QuestionAnswer::Options(vec!["usd".into(), "gbp".into()])]
        );
    });
}

#[isonomic_ui::test]
fn cards_without_own_words_keep_the_keyboard_on_the_last_line(cx: &mut TestAppContext) {
    use isonomic_ui_extra::question_card::QuestionLayout;
    let (window, view) = open(cx, three().layout(QuestionLayout::Cards).own_words(false));
    // Two across: Euro, Dollar / Pound. Down twice reaches Pound and stays.
    for _ in 0..3 {
        press(window, "down", cx);
    }
    press(window, "enter", cx);
    cx.update(|cx| {
        assert_eq!(
            view.read(cx).answers,
            [QuestionAnswer::Option("gbp".into())]
        );
    });
}

#[isonomic_ui::test]
fn an_approval_without_own_words_answers_with_its_two_rows(cx: &mut TestAppContext) {
    let (window, view) = open(cx, Question::approval("send", "Send it?").own_words(false));
    for _ in 0..3 {
        press(window, "down", cx);
    }
    press(window, "3", cx);
    press(window, "enter", cx);
    cx.update(|cx| assert_eq!(view.read(cx).answers, [QuestionAnswer::Decline]));
}
