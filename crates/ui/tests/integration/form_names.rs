// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every form control can be named for assistive technology, and a form
//! field's text label names the control inside it.

use crate::common;

use isonomic_ui::component::{
    checkbox::Checkbox,
    color_picker::{ColorPicker, ColorPickerState},
    combobox::{Combobox, ComboboxState},
    date_field::{DateField, DateFieldState},
    date_picker::{DatePicker, DatePickerState},
    form::{field, v_form},
    input::{
        Editor, EditorState, Input, InputState, NumberInput, OtpInput, OtpState, Textarea,
        TextareaState,
    },
    radio::{Radio, RadioGroup},
    rating::Rating,
    select::{SearchableVec, Select, SelectState},
    slider::{Slider, SliderState},
    switch::Switch,
    time_field::{TimeField, TimeFieldState},
    time_picker::{TimePicker, TimePickerState},
};
use isonomic_ui::test::{TestQueryExt, TestWindowExt};
use isonomic_ui::{
    AppContext, Context, Entity, IntoElement, Role, TestAppContext, Window, div, prelude::*, px,
    size,
};

struct States {
    text: Entity<InputState>,
    textarea: Entity<TextareaState>,
    editor: Entity<EditorState>,
    number: Entity<InputState>,
    select: Entity<SelectState<SearchableVec<&'static str>>>,
    combobox: Entity<ComboboxState<SearchableVec<&'static str>>>,
    slider: Entity<SliderState>,
    otp: Entity<OtpState>,
    date: Entity<DatePickerState>,
    date_field: Entity<DateFieldState>,
    time_field: Entity<TimeFieldState>,
    time: Entity<TimePickerState>,
    color: Entity<ColorPickerState>,
}

impl States {
    fn new(window: &mut Window, cx: &mut isonomic_ui::App) -> Self {
        Self {
            text: cx.new(|cx| InputState::new(window, cx).placeholder("Type here")),
            textarea: cx.new(|cx| TextareaState::new(window, cx)),
            editor: cx.new(|cx| EditorState::new(window, cx)),
            number: cx.new(|cx| InputState::new(window, cx)),
            select: cx.new(|cx| {
                SelectState::new(SearchableVec::new(vec!["Rust", "Go"]), None, window, cx)
            }),
            combobox: cx.new(|cx| {
                ComboboxState::new(SearchableVec::new(vec!["Rust", "Go"]), vec![], window, cx)
            }),
            slider: cx.new(|_| SliderState::new().default_value(20.)),
            otp: cx.new(|cx| OtpState::new(6, window, cx)),
            date: cx.new(|cx| DatePickerState::new(window, cx)),
            date_field: cx.new(|cx| DateFieldState::new(window, cx)),
            time_field: cx.new(|cx| TimeFieldState::new(window, cx)),
            time: cx.new(|cx| TimePickerState::new(window, cx)),
            color: cx.new(|cx| ColorPickerState::new(window, cx)),
        }
    }
}

/// Each control named only through its own `accessibility_label`.
struct Named(States);

impl Render for Named {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let s = &self.0;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Input::new(&s.text).accessibility_label("Project name"))
            .child(Textarea::new(&s.textarea).accessibility_label("Release notes"))
            .child(Editor::new(&s.editor).accessibility_label("Build script"))
            .child(NumberInput::new(&s.number).accessibility_label("Quantity"))
            .child(Select::new(&s.select).accessibility_label("Language"))
            .child(Combobox::new(&s.combobox).accessibility_label("Tags"))
            .child(Checkbox::new("terms").accessibility_label("Accept terms"))
            .child(Switch::new("sync").accessibility_label("Sync"))
            .child(
                RadioGroup::vertical("speed")
                    .accessibility_label("Delivery speed")
                    .child(Radio::new("standard").label("Standard"))
                    .child(Radio::new("express").label("Express")),
            )
            .child(Slider::new(&s.slider).accessibility_label("Volume"))
            .child(
                Rating::new("stars")
                    .max(5)
                    .value(3)
                    .accessibility_label("Hotel rating"),
            )
            .child(OtpInput::new(&s.otp).accessibility_label("Verification code"))
            .child(DatePicker::new(&s.date).accessibility_label("Due date"))
            .child(DateField::new(&s.date_field).accessibility_label("Start date"))
            .child(TimeField::new(&s.time_field).accessibility_label("Start time"))
            .child(TimePicker::new(&s.time).accessibility_label("Alarm"))
            .child(ColorPicker::new(&s.color).accessibility_label("Accent color"))
    }
}

#[isonomic_ui::test]
fn every_form_control_exposes_its_accessibility_label(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let (handle, _) = common::open_window(cx, Some(size(px(600.), px(1600.))), |window, cx| {
        cx.new(|cx| Named(States::new(window, cx)))
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        for (label, role) in [
            ("Project name", Role::TextInput),
            ("Release notes", Role::MultilineTextInput),
            ("Build script", Role::MultilineTextInput),
            ("Quantity", Role::SpinButton),
            ("Language", Role::ComboBox),
            ("Tags", Role::ComboBox),
            ("Accept terms", Role::CheckBox),
            ("Sync", Role::Switch),
            ("Delivery speed", Role::RadioGroup),
            ("Volume", Role::Slider),
            ("Hotel rating", Role::RadioGroup),
            ("Verification code", Role::TextInput),
            ("Due date", Role::ComboBox),
            ("Start date", Role::DateInput),
            ("Start time", Role::TimeInput),
            ("Alarm", Role::TimeInput),
            ("Accent color", Role::Button),
        ] {
            let node = window
                .try_find_by_label(label)
                .unwrap_or_else(|| panic!("no control is named {label:?}"));
            assert_eq!(node.role(), Some(role), "role of {label:?}");
        }
        // Each star in the rating is a choice of its own.
        assert_eq!(
            window
                .within("stars")
                .find_all_by_role(Role::RadioButton)
                .len(),
            5
        );
        assert!(window.try_find_by_label("3 of 5").is_some());
    })
    .unwrap();
}

/// Controls inside labelled form fields, with no names of their own.
struct Labelled(States);

impl Render for Labelled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let s = &self.0;
        v_form()
            .child(field().label("Project name").child(Input::new(&s.text)))
            .child(
                field()
                    .label("Release notes")
                    .child(Textarea::new(&s.textarea)),
            )
            .child(field().label("Quantity").child(NumberInput::new(&s.number)))
            .child(field().label("Language").child(Select::new(&s.select)))
            .child(field().label("Sync").child(Switch::new("sync")))
            .child(
                field().label("Delivery speed").child(
                    RadioGroup::vertical("speed")
                        .child(Radio::new("standard").label("Standard"))
                        .child(Radio::new("express").label("Express")),
                ),
            )
            .child(field().label("Volume").child(Slider::new(&s.slider)))
            .child(
                field()
                    .label("Verification code")
                    .child(OtpInput::new(&s.otp)),
            )
            .child(field().label("Due date").child(DatePicker::new(&s.date)))
            .child(
                field()
                    .label("Start time")
                    .child(TimeField::new(&s.time_field)),
            )
            // A control's own visible label comes before the field's.
            .child(
                field()
                    .label("Consent")
                    .child(Checkbox::new("terms").label("Accept terms")),
            )
            // So does its own accessibility label.
            .child(
                field()
                    .label("Hue")
                    .child(ColorPicker::new(&s.color).accessibility_label("Accent color")),
            )
            // A field whose label is an element names its control explicitly.
            .child(
                field()
                    .label_fn(|_, _| div().child("Stars"))
                    .accessibility_label("Hotel rating")
                    .child(Rating::new("stars")),
            )
    }
}

#[isonomic_ui::test]
fn a_form_field_label_names_the_control_inside_it(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let (handle, _) = common::open_window(cx, Some(size(px(600.), px(1600.))), |window, cx| {
        cx.new(|cx| Labelled(States::new(window, cx)))
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        for (label, role) in [
            ("Project name", Role::TextInput),
            ("Release notes", Role::MultilineTextInput),
            ("Language", Role::ComboBox),
            ("Sync", Role::Switch),
            ("Delivery speed", Role::RadioGroup),
            ("Volume", Role::Slider),
            ("Verification code", Role::TextInput),
            ("Due date", Role::ComboBox),
            ("Start time", Role::TimeInput),
            ("Accept terms", Role::CheckBox),
            ("Accent color", Role::Button),
            ("Hotel rating", Role::RadioGroup),
        ] {
            let node = window
                .try_find_by_label(label)
                .unwrap_or_else(|| panic!("no control is named {label:?}"));
            assert_eq!(node.role(), Some(role), "role of {label:?}");
        }
        // The number input takes the name; the text box inside it does not
        // repeat it.
        let quantity = window.find_all_by_label("Quantity");
        assert_eq!(quantity.len(), 1, "one node named Quantity");
        assert_eq!(quantity[0].role(), Some(Role::SpinButton));
        // A control that names itself leaves the field's label unspoken.
        assert!(window.try_find_by_label("Consent").is_none());
        assert!(window.try_find_by_label("Hue").is_none());
        // The radios keep their own names.
        assert!(window.try_find_by_label("Standard").is_some());
    })
    .unwrap();
}

struct Unlabelled([Entity<InputState>; 2]);

impl Render for Unlabelled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(Input::new(&self.0[0]))
            .child(Input::new(&self.0[1]).aria_label("Search"))
    }
}

#[isonomic_ui::test]
fn outside_a_field_an_input_falls_back_to_its_placeholder(cx: &mut TestAppContext) {
    cx.update(isonomic_ui::init);
    let (handle, _) = common::open_window(cx, Some(size(px(400.), px(300.))), |window, cx| {
        cx.new(|cx| {
            Unlabelled([
                cx.new(|cx| InputState::new(window, cx).placeholder("Filter")),
                cx.new(|cx| InputState::new(window, cx).placeholder("Query")),
            ])
        })
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find_by_label("Filter").is_some());
        // The older builder name still names the input.
        assert!(window.try_find_by_label("Search").is_some());
        assert!(window.try_find_by_label("Query").is_none());
    })
    .unwrap();
}
