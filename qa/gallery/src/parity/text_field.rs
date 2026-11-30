// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text fields with the reference's sample data: a filled search field, a
//! labelled field with a description and a labelled text area; and, as
//! states, a field showing an error and a disabled one.

use isonomic_ui::component::{
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    v_flex,
};
use isonomic_ui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, Window, px,
};
use isonomic_ui_extra::labelled_field::LabelledField;

struct Fixture {
    states: bool,
    search: Entity<InputState>,
    name: Entity<InputState>,
    instructions: Entity<TextareaState>,
    key: Entity<InputState>,
    model: Entity<InputState>,
    _events: Vec<Subscription>,
}

pub fn fields(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Fixture::new(false, window, cx)).into()
}

pub fn states(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Fixture::new(true, window, cx)).into()
}

impl Fixture {
    fn new(states: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filled = |value: &'static str, placeholder: &'static str| {
            move |cx: &mut Context<InputState>, window: &mut Window| {
                let mut s = InputState::new(window, cx).placeholder(placeholder);
                s.set_value(value, window, cx);
                s
            }
        };
        let search = filled("glossary", "Search memories");
        let search = cx.new(|cx| search(cx, window));
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("release-notes"));
        let instructions = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 5)
                .placeholder("Keep product names in English…")
        });
        let key = filled("sk-live-12", "");
        let key = cx.new(|cx| key(cx, window));
        let model = filled("opus-5.5", "");
        let model = cx.new(|cx| model(cx, window));
        let events = vec![
            cx.subscribe(&search, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&name, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&instructions, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&key, |_, _, _: &InputEvent, cx| cx.notify()),
        ];
        Self {
            states,
            search,
            name,
            instructions,
            key,
            model,
            _events: events,
        }
    }
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let column = v_flex().w_full().max_w(px(384.)).gap_4();
        if self.states {
            return column
                .child(
                    LabelledField::new("api-key", "API key")
                        .error(Some("That key is too short.".into()))
                        .input(Input::new(&self.key)),
                )
                .child(
                    LabelledField::new("disabled", "Disabled")
                        .input(Input::new(&self.model).disabled(true)),
                );
        }
        column
            .child(Input::new(&self.search).search(true).cleanable(true))
            .child(
                LabelledField::new("agent-name", "Agent name")
                    .description("Shown in traces and approvals.")
                    .input(Input::new(&self.name)),
            )
            .child(
                LabelledField::new("instructions", "Instructions")
                    .textarea(Textarea::new(&self.instructions)),
            )
    }
}
