// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cards that wait for an answer can be skipped, with Skip or Escape,
//! and shown as moved on from, in a headless window.

use std::{cell::RefCell, rc::Rc};

use isonomic_ui::{
    AppContext as _, Bounds, Context, ElementId, Entity, Focusable as _, IntoElement,
    ParentElement as _, Point, Render, SharedString, Styled as _, Subscription, TestAppContext,
    Window, WindowBounds, WindowHandle, WindowOptions, base::Root, div, px, size,
    test::TestWindowExt as _,
};
use isonomic_ui_extra::{
    amount_stepper::{AmountEvent, AmountStepper},
    common::Unanswered,
    form_card::{FieldKind, FormCard, FormCardEvent, FormField},
    period_picker::PeriodPicker,
    quick_decision_list::{QuickDecision, QuickDecisionList},
    time_slot_picker::{SlotDay, TimeSlotPicker},
};

type Log = Rc<RefCell<Vec<String>>>;

fn open<V: Render>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) -> (WindowHandle<Root>, Entity<V>) {
    cx.update(isonomic_ui::init);
    let slot: Rc<RefCell<Option<Entity<V>>>> = Default::default();
    let kept = slot.clone();
    let window = cx.update(|cx| {
        let bounds = Bounds {
            origin: Point::default(),
            size: size(px(900.), px(700.)),
        };
        isonomic_ui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            move |window, cx| {
                let view = cx.new(|cx| build(window, cx));
                *kept.borrow_mut() = Some(view.clone());
                view
            },
        )
        .expect("open test window")
        .0
        .downcast::<Root>()
        .expect("Base Root")
    });
    let view = slot.borrow().clone().expect("the view");
    frame(window, cx);
    (window, view)
}

fn frame(window: WindowHandle<Root>, cx: &mut TestAppContext) {
    cx.update_window(window.into(), |_, window, cx| window.render_frame(cx))
        .unwrap();
    cx.run_until_parked();
}

fn act(
    window: WindowHandle<Root>,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut isonomic_ui::App),
) {
    cx.update_window(window.into(), |_, window, cx| {
        f(window, cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

struct FormHarness {
    form: Entity<FormCard>,
    log: Vec<String>,
    _events: Subscription,
}

impl Render for FormHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p_4().child(self.form.clone())
    }
}

fn form(skippable: bool) -> impl FnOnce(&mut Window, &mut Context<FormHarness>) -> FormHarness {
    move |window, cx| {
        let fields = vec![FormField::new("name", "Name", FieldKind::Text).required()];
        let form = cx.new(|cx| FormCard::new("Book", fields, window, cx).skippable(skippable));
        let events = cx.subscribe(&form, |this: &mut FormHarness, _, event, _| {
            this.log.push(match event {
                FormCardEvent::Submit(_) => "submit".into(),
                FormCardEvent::Skipped => "skipped".into(),
            })
        });
        FormHarness {
            form,
            log: Vec::new(),
            _events: events,
        }
    }
}

#[isonomic_ui::test]
fn a_form_is_skipped_with_escape_and_then_takes_no_input(cx: &mut TestAppContext) {
    let (window, view) = open(cx, form(true));
    act(window, cx, |window, cx| window.focus_next(cx));
    act(window, cx, |window, cx| window.press("escape", cx));
    cx.update(|cx| {
        assert_eq!(view.read(cx).log, ["skipped"]);
        let form = view.read(cx).form.read(cx);
        assert_eq!(form.unanswered(), Some(Unanswered::Skipped));
    });
    // Its fields and buttons are gone, so a second Escape reports nothing.
    act(window, cx, |window, cx| {
        assert!(window.try_find("submit").is_none());
        window.press("escape", cx);
    });
    cx.update(|cx| assert_eq!(view.read(cx).log, ["skipped"]));
}

#[isonomic_ui::test]
fn a_form_skips_with_its_button_and_shows_when_moved_on(cx: &mut TestAppContext) {
    let (window, view) = open(cx, form(true));
    act(window, cx, |window, cx| window.click("skip", cx));
    cx.update(|cx| assert_eq!(view.read(cx).log, ["skipped"]));
    // Moving on later keeps the skip.
    let skipped = cx.update(|cx| view.read(cx).form.clone());
    cx.update(|cx| skipped.update(cx, |form, cx| form.set_moved_on(true, cx)));
    cx.update(|cx| assert_eq!(skipped.read(cx).unanswered(), Some(Unanswered::Skipped)));

    let (window, view) = open(cx, form(false));
    act(window, cx, |window, _| {
        assert!(
            window.try_find("skip").is_none(),
            "no Skip unless asked for"
        );
    });
    let form = cx.update(|cx| view.read(cx).form.clone());
    cx.update(|cx| form.update(cx, |form, cx| form.set_moved_on(true, cx)));
    frame(window, cx);
    act(window, cx, |window, _| {
        assert!(window.try_find("submit").is_none())
    });
    cx.update(|cx| {
        assert_eq!(form.read(cx).unanswered(), Some(Unanswered::MovedOn));
        assert!(view.read(cx).log.is_empty());
    });
}

struct StepperHarness {
    stepper: Entity<AmountStepper>,
    log: Vec<String>,
    _events: Subscription,
}

impl Render for StepperHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p_4().child(self.stepper.clone())
    }
}

#[isonomic_ui::test]
fn a_stepper_is_skipped_with_escape_and_stops_stepping(cx: &mut TestAppContext) {
    let (window, view) = open(cx, |window, cx| {
        let stepper = cx.new(|cx| AmountStepper::new("Hours", 4.0, window, cx).skippable(true));
        let events = cx.subscribe(&stepper, |this: &mut StepperHarness, _, event, _| {
            this.log.push(match event {
                AmountEvent::Change(value) => format!("{value}"),
                AmountEvent::Skipped => "skipped".into(),
            })
        });
        StepperHarness {
            stepper,
            log: Vec::new(),
            _events: events,
        }
    });
    let stepper = cx.update(|cx| view.read(cx).stepper.clone());
    act(window, cx, |window, cx| {
        stepper.read(cx).focus_handle(cx).focus(window, cx)
    });
    act(window, cx, |window, cx| window.press("up", cx));
    // Typed and not settled, then skipped: the typing goes with the answer.
    act(window, cx, |window, cx| window.press("9", cx));
    act(window, cx, |window, cx| window.press("escape", cx));
    act(window, cx, |window, cx| window.press("up", cx));
    act(window, cx, |window, cx| window.focus_next(cx));
    cx.update(|cx| {
        assert_eq!(view.read(cx).log, ["5", "skipped"]);
        assert_eq!(stepper.read(cx).value(), 5.0);
        assert_eq!(stepper.read(cx).unanswered(), Some(Unanswered::Skipped));
    });
}

/// Draws one of the cards built from props, with what it reported.
struct PropsHarness {
    log: Log,
    unanswered: Option<Unanswered>,
    moved_on: bool,
    which: &'static str,
}

impl Render for PropsHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let card = match self.which {
            "decisions" => QuickDecisionList::new("decisions")
                .decision(QuickDecision::new("a", "Send it?"))
                .decision(QuickDecision::new("b", "Archive it?"))
                .moved_on(self.moved_on)
                .on_skip(move |id, _, _| log.borrow_mut().push(format!("skip {id}")))
                .into_any_element(),
            "slots" => TimeSlotPicker::new("slots", None)
                .days(vec![SlotDay::new(
                    "tue",
                    "Tue",
                    "18",
                    "Tuesday 18 November",
                )])
                .unanswered(self.unanswered)
                .on_skip(move |_, _| log.borrow_mut().push("skip".into()))
                .into_any_element(),
            _ => PeriodPicker::new("period", (2026, 12, 8))
                .unanswered(self.unanswered)
                .on_skip(move |_, _| log.borrow_mut().push("skip".into()))
                .into_any_element(),
        };
        div().size_full().p_4().child(card)
    }
}

fn props(
    which: &'static str,
    log: Log,
) -> impl FnOnce(&mut Window, &mut Context<PropsHarness>) -> PropsHarness {
    move |_, _| PropsHarness {
        log,
        unanswered: None,
        moved_on: false,
        which,
    }
}

/// The id of a button of decision `decision` in the list `list`.
fn decision_button(list: &str, decision: &str, button: &str) -> ElementId {
    let row = ElementId::NamedChild(
        std::sync::Arc::new(ElementId::from(SharedString::from(list.to_string()))),
        SharedString::from(decision.to_string()),
    );
    ElementId::NamedChild(
        std::sync::Arc::new(row),
        SharedString::from(button.to_string()),
    )
}

#[isonomic_ui::test]
fn escape_skips_the_decision_the_keyboard_is_on(cx: &mut TestAppContext) {
    let log = Log::default();
    let (window, _) = open(cx, props("decisions", log.clone()));
    // Each decision has three buttons: the fourth Tab reaches the second's.
    for _ in 0..4 {
        act(window, cx, |window, cx| window.focus_next(cx));
    }
    act(window, cx, |window, cx| window.press("escape", cx));
    assert_eq!(*log.borrow(), ["skip b"]);
    // Its Skip button skips the other one, once.
    let skip_a = decision_button("decisions", "a", "skip");
    act(window, cx, |window, cx| window.click(skip_a.clone(), cx));
    assert_eq!(*log.borrow(), ["skip b", "skip a"]);
}

#[isonomic_ui::test]
fn a_decision_list_moved_on_from_takes_no_answers(cx: &mut TestAppContext) {
    let log = Log::default();
    let (window, view) = open(cx, props("decisions", log.clone()));
    cx.update(|cx| {
        view.update(cx, |view, cx| {
            view.moved_on = true;
            cx.notify();
        })
    });
    frame(window, cx);
    act(window, cx, |window, _| {
        for button in ["primary", "secondary", "skip"] {
            let id = decision_button("decisions", "a", button);
            assert!(window.try_find(id).is_none(), "{button}");
        }
    });
    assert!(log.borrow().is_empty());
}

#[isonomic_ui::test]
fn escape_in_the_pickers_skips(cx: &mut TestAppContext) {
    for which in ["slots", "period"] {
        let log = Log::default();
        let (window, _) = open(cx, props(which, log.clone()));
        act(window, cx, |window, cx| window.focus_next(cx));
        act(window, cx, |window, cx| window.press("escape", cx));
        assert_eq!(*log.borrow(), ["skip"], "{which}");
    }
}

#[isonomic_ui::test]
fn a_confirmed_time_offers_no_skip(cx: &mut TestAppContext) {
    struct Confirmed;
    impl Render for Confirmed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                TimeSlotPicker::new("slots", Some(600))
                    .days(vec![SlotDay::new(
                        "tue",
                        "Tue",
                        "18",
                        "Tuesday 18 November",
                    )])
                    .confirming(true)
                    .confirmed(true)
                    .on_skip(|_, _| {}),
            )
        }
    }
    let (window, _) = open(cx, |_, _| Confirmed);
    let skip = ElementId::NamedChild(
        std::sync::Arc::new(ElementId::from(SharedString::from("slots"))),
        "skip".into(),
    );
    act(window, cx, |window, _| {
        assert!(window.try_find(skip).is_none())
    });
}

#[isonomic_ui::test]
fn the_pickers_skip_with_their_button_and_go_quiet(cx: &mut TestAppContext) {
    for which in ["slots", "period"] {
        let log = Log::default();
        let (window, view) = open(cx, props(which, log.clone()));
        let skip = ElementId::NamedChild(
            std::sync::Arc::new(ElementId::from(SharedString::from(which))),
            "skip".into(),
        );
        act(window, cx, |window, cx| window.click(skip.clone(), cx));
        assert_eq!(*log.borrow(), ["skip"], "{which}");

        for why in [Unanswered::Skipped, Unanswered::MovedOn] {
            cx.update(|cx| {
                view.update(cx, |view, cx| {
                    view.unanswered = Some(why);
                    cx.notify();
                })
            });
            frame(window, cx);
            act(window, cx, |window, _| {
                assert!(window.try_find(skip.clone()).is_none(), "{which}: {why:?}");
            });
        }
    }
}
