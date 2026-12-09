// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A form field's text label, offered as the accessible name of the control
//! laid out inside it.
//!
//! A component renders while its parent lays out, so a field can hold its
//! label in scope while its children render. The first form control that
//! renders inside the field takes the label; a control that renders after it,
//! such as the text box inside a number input or a second control in the
//! same field, finds the label taken. A control's own accessibility label,
//! and then its own visible label, still come before the field's.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, SharedString, Window,
};
use std::panic::Location;

#[derive(Default)]
struct FieldLabels {
    /// One entry per field being laid out; `None` once a control took it.
    stack: Vec<Option<SharedString>>,
}

impl Global for FieldLabels {}

/// Takes the label of the innermost form field being laid out, if it has a
/// text label and no control inside it has taken it yet.
pub(crate) fn take_field_label(cx: &mut App) -> Option<SharedString> {
    if !cx.has_global::<FieldLabels>() {
        return None;
    }
    cx.global_mut::<FieldLabels>()
        .stack
        .last_mut()
        .and_then(Option::take)
}

/// The name a form control exposes: its own accessibility label, then its
/// own visible label, then the label of the field it sits in. The field's
/// label is taken whichever wins, so a control nested inside this one does
/// not repeat the name.
pub(crate) fn resolve_accessible_name(
    explicit: Option<SharedString>,
    visible: Option<SharedString>,
    cx: &mut App,
) -> Option<SharedString> {
    let inherited = take_field_label(cx);
    explicit.or(visible).or(inherited)
}

/// Wraps a field's controls, holding its label in scope while they lay out.
pub(crate) struct FieldLabelScope {
    label: Option<SharedString>,
    child: AnyElement,
}

impl FieldLabelScope {
    pub(crate) fn new(label: Option<SharedString>, child: impl IntoElement) -> Self {
        Self {
            label: label.filter(|label| !label.trim().is_empty()),
            child: child.into_any_element(),
        }
    }
}

impl IntoElement for FieldLabelScope {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for FieldLabelScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        cx.default_global::<FieldLabels>()
            .stack
            .push(self.label.clone());
        let layout_id = self.child.request_layout(window, cx);
        cx.global_mut::<FieldLabels>().stack.pop();
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
