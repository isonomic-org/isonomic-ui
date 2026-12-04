// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirm popover: a small question anchored to the button that asked it, such as "Delete this draft?", answered with Cancel or the action, without a full dialog.
//!
//! Pressing the trigger opens the popover beside it. The action button runs
//! the confirm handler and closes it; Cancel, Escape or a click outside
//! closes it with nothing done. A destructive action draws its button in
//! the danger colour, the one solid danger fill the design allows, since it
//! is the final confirmation.

use std::rc::Rc;

use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    popover::Popover,
    v_flex,
};
use isonomic_ui::{
    Anchor, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, prelude::FluentBuilder as _, px,
};

/// How weighty the confirmed action is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConfirmTone {
    /// An ordinary action, drawn in the primary colour.
    #[default]
    Normal,
    /// An action that destroys something, drawn in the danger colour.
    Destructive,
}

/// The accessible description of the popover: its question, then its detail.
pub fn spoken_question(title: &str, description: Option<&str>) -> String {
    match description {
        Some(detail) if !detail.trim().is_empty() => format!("{title} {detail}"),
        _ => title.to_string(),
    }
}

type ConfirmHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A button that asks to confirm before it acts.
#[derive(IntoElement)]
pub struct ConfirmPopover {
    id: ElementId,
    trigger: Button,
    title: SharedString,
    description: Option<SharedString>,
    confirm_label: SharedString,
    cancel_label: SharedString,
    tone: ConfirmTone,
    anchor: Anchor,
    on_confirm: Option<ConfirmHandler>,
}

impl ConfirmPopover {
    /// Ask `title` when `trigger` is pressed.
    pub fn new(id: impl Into<ElementId>, trigger: Button, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            trigger,
            title: title.into(),
            description: None,
            confirm_label: "Confirm".into(),
            cancel_label: "Cancel".into(),
            tone: ConfirmTone::Normal,
            anchor: Anchor::TopLeft,
            on_confirm: None,
        }
    }

    /// A line under the question saying what will happen.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// The action button's label, such as "Delete". Defaults to "Confirm".
    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = label.into();
        self
    }

    /// The cancel button's label. Defaults to "Cancel".
    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// Draw the action as destructive.
    pub fn destructive(mut self) -> Self {
        self.tone = ConfirmTone::Destructive;
        self
    }

    /// Which corner of the popover meets the trigger. Defaults to opening
    /// below it, left-aligned.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Run when the action is confirmed.
    pub fn on_confirm(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ConfirmPopover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            trigger,
            title,
            description,
            confirm_label,
            cancel_label,
            tone,
            anchor,
            on_confirm,
        } = self;
        let child = |part: &str| ElementId::NamedChild(id.clone().into(), part.into());
        let (cancel_id, confirm_id, body_id) = (child("cancel"), child("confirm"), child("body"));

        Popover::new(id.clone())
            .anchor(anchor)
            .keep_focus_inside(true)
            .trigger(trigger)
            .content(move |_, _, cx| {
                let theme = cx.theme();
                let (quiet, warning, danger) =
                    (theme.muted_foreground, theme.warning, theme.danger);
                let close = cx.entity();
                let done = cx.entity();
                let on_confirm = on_confirm.clone();
                v_flex()
                    .id(body_id.clone())
                    .test_support()
                    .w(px(280.))
                    .gap_3()
                    .role(Role::AlertDialog)
                    .aria_label(spoken_question(&title, description.as_deref()))
                    .child(
                        h_flex()
                            .items_start()
                            .gap_2()
                            .child(
                                Icon::new(IconName::CircleAlert)
                                    .small()
                                    .mt_0p5()
                                    .text_color(if tone == ConfirmTone::Destructive {
                                        danger
                                    } else {
                                        warning
                                    }),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1()
                                    .child(div().text_label().child(title.clone()))
                                    .when_some(description.clone(), |this, text| {
                                        this.child(div().text_body().text_color(quiet).child(text))
                                    }),
                            ),
                    )
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                Button::new(cancel_id.clone())
                                    .xsmall()
                                    .ghost()
                                    .label(cancel_label.clone())
                                    .on_click(move |_, window, cx| {
                                        close.update(cx, |state, cx| state.dismiss(window, cx))
                                    }),
                            )
                            .child(
                                Button::new(confirm_id.clone())
                                    .xsmall()
                                    .map(|this| match tone {
                                        ConfirmTone::Normal => this.primary(),
                                        ConfirmTone::Destructive => this.danger(),
                                    })
                                    .label(confirm_label.clone())
                                    .on_click(move |_, window, cx| {
                                        done.update(cx, |state, cx| state.dismiss(window, cx));
                                        if let Some(confirm) = &on_confirm {
                                            confirm(window, cx);
                                        }
                                    }),
                            ),
                    )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_is_read_with_its_detail() {
        assert_eq!(
            spoken_question("Delete this draft?", Some("It cannot be undone.")),
            "Delete this draft? It cannot be undone."
        );
        assert_eq!(spoken_question("Archive?", Some("  ")), "Archive?");
        assert_eq!(spoken_question("Archive?", None), "Archive?");
        assert_eq!(ConfirmTone::default(), ConfirmTone::Normal);
    }
}
