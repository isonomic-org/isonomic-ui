// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The single main call to action on a page: a large pill with a soft glow.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    Disableable, Icon, Sizable as _, Size, StyledExt as _,
    button::{Button, ButtonRounded},
    look::{self, TextRole as _},
};

/// The pill's height.
const HEIGHT: f32 = 44.;
/// The ring that holds the trailing icon.
const RING: f32 = 28.;
/// Room between the label and the pill's ends.
const PAD: f32 = 20.;
/// Room between the ring and the pill's end.
const RING_PAD: f32 = 8.;

/// A page's single main call to action, such as "Start new account" on a
/// welcome screen: 44px high, fully rounded, its label at the title size,
/// with an optional icon in a ring at its end and a soft glow under it.
///
/// It is a [`Button`] underneath, so it has the button's cursor, hover,
/// pressed and focus states and is announced as a button. The width is the
/// caller's: set it with `w` or let the pill hug its label.
///
/// Use one to a page. Ordinary actions take a [`Button`].
#[derive(IntoElement)]
pub struct CallToAction {
    id: ElementId,
    label: SharedString,
    trailing_icon: Option<Icon>,
    button: Button,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl CallToAction {
    /// A call to action reading `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        let id = id.into();
        Self {
            button: Button::new(id.clone()).with_size(Size::Large),
            id,
            label: label.into(),
            trailing_icon: None,
            on_click: None,
        }
    }

    /// An icon at the pill's end, in a ring, such as an arrow.
    pub fn trailing_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// Runs when the call to action is pressed.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Shows a spinner in place of the label's start and stops answering
    /// presses until the work is done.
    pub fn loading(mut self, loading: bool) -> Self {
        self.button = self.button.loading(loading);
        self
    }
}

impl Disableable for CallToAction {
    fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }
}

impl Styled for CallToAction {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl RenderOnce for CallToAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let enabled = !self.button.is_disabled();
        let (lift, on_hover) = look::tracked_hover(
            ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "cta".into()),
            enabled,
            window,
            cx,
        );
        let glow = look::mix_shadows(
            &look::surface::call_to_action(cx),
            &look::surface::call_to_action_hover(cx),
            lift,
        );
        let has_ring = self.trailing_icon.is_some();
        // The label stays centred on the pill: a ring at the end is matched
        // by as much room at the start.
        let content = {
            let mut row = div().text_title().justify_between();
            row.style().clone()
        };
        let ring = self.trailing_icon.map(|icon| {
            div()
                .flex_none()
                .size(px(RING))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(look::ink::hairline(cx))
                .child(icon.with_size(Size::Small))
        });

        let mut button = self
            .button
            .accessibility_label(self.label.clone())
            .rounded(ButtonRounded::Size(px(HEIGHT / 2.)))
            .content_style(content, Size::Small)
            .on_hover(on_hover)
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .when(has_ring, |this| this.child(div().flex_none().w(px(RING))))
            .child(div().min_w_0().text_ellipsis().child(self.label))
            .children(ring);
        // The pill's own shape and glow, under anything the caller set.
        let caller = button.style().clone();
        button
            .h(px(HEIGHT))
            .pl(px(if has_ring { RING_PAD } else { PAD }))
            .pr(px(if has_ring { RING_PAD } else { PAD }))
            .gap(px(12.))
            .when(enabled, |this| this.shadow(glow))
            .refine_style(&caller)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IconName;

    #[test]
    fn keeps_its_label_and_trailing_icon() {
        let cta =
            CallToAction::new("start", "Start new account").trailing_icon(IconName::ArrowRight);
        assert_eq!(cta.label.as_ref(), "Start new account");
        assert!(cta.trailing_icon.is_some());
        assert!(CallToAction::new("start", "Start").trailing_icon.is_none());
    }

    #[test]
    fn disabling_reaches_the_button_underneath() {
        let cta = CallToAction::new("start", "Start").disabled(true);
        assert!(cta.button.is_disabled());
    }
}
