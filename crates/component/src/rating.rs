// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::ThemeStyled as _;
use crate::theme::ActiveTheme;
use crate::{Disableable, Icon, IconName, Sizable, Size, StyledExt, h_flex};
use isonomic_ui_base::{
    A11yDisabledExt as _, LayoutDirection, LogicalStyledExt as _, PressableExt as _,
    TestSupportExt as _,
};
use std::rc::Rc;

use gpui::{
    AccessibleAction, ClickEvent, Entity, FocusHandle, Hsla, KeyDownEvent, Role, SharedString,
    StatefulInteractiveElement,
    accesskit::{ActionData, Orientation},
};
use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, StyleRefinement,
    Styled, Window, div, prelude::FluentBuilder as _,
};
use rust_i18n::t;

/// A simple star Rating element.
#[derive(IntoElement)]
pub struct Rating {
    id: ElementId,
    style: StyleRefinement,
    size: Size,
    disabled: bool,
    value: usize,
    max: usize,
    color: Option<Hsla>,
    accessibility_label: Option<SharedString>,
    on_click: Option<Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>>,
}

impl Rating {
    /// Create a new Rating with an `ElementId`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            size: Size::Medium,
            disabled: false,
            value: 0,
            max: 5,
            color: None,
            accessibility_label: None,
            on_click: None,
        }
    }

    /// Names the rating for assistive technology, e.g. "Hotel rating".
    /// Inside a form field with a text label the field's label is the
    /// default; otherwise it is "Rating".
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Set the star size.
    pub fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }

    /// Disable interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set active color, default will use `yellow` from theme colors.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Set initial value (0..=max).
    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        if self.value > self.max {
            self.value = self.max;
        }
        self
    }

    /// Set maximum number of stars.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        if self.value > self.max {
            self.value = self.max;
        }
        self
    }

    /// Add on_click handler when the rating changes.
    ///
    /// The `&usize` parameter is the new rating value.
    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for Rating {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl Sizable for Rating {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for Rating {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

struct RaitingState {
    /// To save the default value on init state, to detect external value changes.
    default_value: usize,
    /// To store the current selected value.
    value: usize,
    /// To store the currently hovered value.
    hovered_value: usize,
    focus_handle: FocusHandle,
}

type OnClick = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Commits a score asked for from the keyboard or assistive technology.
fn set_score(
    state: &Entity<RaitingState>,
    on_click: &Option<OnClick>,
    new: usize,
    window: &mut Window,
    cx: &mut App,
) {
    if state.read(cx).value == new {
        return;
    }
    state.update(cx, |state, cx| {
        state.value = new;
        cx.notify();
    });
    if let Some(on_click) = on_click {
        on_click(&new, window, cx);
    }
}

/// The score assistive technology asks for when it sets a value: the
/// nearest whole star within the range, or `None` for a value that is not
/// a number.
fn score_for_target(target: f64, max: usize) -> Option<usize> {
    target
        .is_finite()
        .then(|| target.round().clamp(0., max as f64) as usize)
}

/// The score a key asks for, or `None` for a key that does not change it.
/// Left and right swap in a right-to-left layout, so "more" always follows
/// the reading order.
fn rating_step(key: &str, value: usize, max: usize, rtl: bool) -> Option<usize> {
    // A page is a fifth of the stars, and at least one.
    let page = max.div_ceil(5).max(1);
    let next = match (key, rtl) {
        ("pageup", _) => (value + page).min(max),
        ("pagedown", _) => value.saturating_sub(page),
        ("right", false) | ("left", true) | ("up", _) => (value + 1).min(max),
        ("left", false) | ("right", true) | ("down", _) => value.saturating_sub(1),
        ("home", _) => 0,
        ("end", _) => max,
        _ => return None,
    };
    Some(next)
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let size = self.size;
        let disabled = self.disabled;
        let max = self.max;
        let default_value = self.value;
        let active_color = self.color.unwrap_or(cx.theme().yellow);
        let on_click = self.on_click.clone();
        // A rating reads as one adjustable control holding the score.
        let accessibility_label =
            crate::form::resolve_accessible_name(self.accessibility_label.clone(), None, cx)
                .unwrap_or_else(|| t!("Rating.Name").into());

        let state = window.use_keyed_state(id.clone(), cx, |_, cx| RaitingState {
            default_value,
            value: default_value,
            hovered_value: 0,
            focus_handle: cx.focus_handle(),
        });

        // Reset state if outside has changed `value` prop.
        if state.read(cx).default_value != default_value {
            state.update(cx, |state, _| {
                state.default_value = default_value;
                state.value = default_value;
            });
        }
        let value = state.read(cx).value;
        let focus_handle = state.read(cx).focus_handle.clone();
        let focused = focus_handle.is_focused(window);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let spoken_value: SharedString = t!("Rating.Star", value = value, max = max).into();

        h_flex()
            .flex_row_dir(cx)
            .id(id)
            .test_support()
            .role(Role::Slider)
            .aria_label(accessibility_label)
            .aria_orientation(Orientation::Horizontal)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(max as f64)
            .aria_numeric_value_step(1.)
            .aria_numeric_value(value as f64)
            .aria_value(spoken_value)
            // A disabled rating takes focus neither from Tab nor from a press,
            // unless it was disabled while focused, so focus is not lost.
            .when(!disabled || focused, |this| {
                this.track_focus(&focus_handle.tab_stop(!disabled))
            })
            .when(focused && !disabled, |this| {
                this.focus_ring_style(window, cx)
            })
            .when(!disabled, |this| {
                let state = state.clone();
                let on_click = on_click.clone();
                this.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let current = state.read(cx).value;
                    let Some(new) = rating_step(event.keystroke.key.as_str(), current, max, rtl)
                    else {
                        return;
                    };
                    cx.stop_propagation();
                    set_score(&state, &on_click, new, window, cx);
                })
            })
            // Assistive technology adjusts the score as it would a slider's.
            .when(!disabled, |this| {
                let steps = [
                    (AccessibleAction::Increment, "right"),
                    (AccessibleAction::Decrement, "left"),
                ];
                let this = steps.into_iter().fold(this, |this, (action, key)| {
                    let state = state.clone();
                    let on_click = on_click.clone();
                    this.on_a11y_action(action, move |_, window, cx| {
                        let current = state.read(cx).value;
                        if let Some(new) = rating_step(key, current, max, false) {
                            set_score(&state, &on_click, new, window, cx);
                        }
                    })
                });
                let state = state.clone();
                let on_click = on_click.clone();
                this.on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    let Some(ActionData::NumericValue(target)) = data else {
                        return;
                    };
                    if let Some(new) = score_for_target(*target, max) {
                        set_score(&state, &on_click, new, window, cx);
                    }
                })
            })
            .flex_nowrap()
            // Disabled controls sit back at 40%.
            .when(disabled, |this| this.opacity(0.4))
            .refine_style(&self.style)
            .on_hover(window.listener_for(&state, move |state, hovered, _, cx| {
                if !hovered && state.hovered_value != 0 {
                    state.hovered_value = 0;
                    cx.notify();
                }
            }))
            .map(|mut this| {
                for ix in 1..=max {
                    let filled = ix <= value;
                    let hovered = state.read(cx).hovered_value >= ix;

                    this = this.child(
                        div()
                            .id(ix)
                            .p_0p5()
                            .flex_none()
                            .flex_shrink_0()
                            // Empty stars are icon ink; filled and previewed ones
                            // take the rating colour.
                            .text_color(crate::look::ink::icon(cx))
                            .when(filled || hovered, |this| this.text_color(active_color))
                            .child(
                                Icon::new(if filled {
                                    IconName::StarFill
                                } else {
                                    IconName::Star
                                })
                                .with_size(size),
                            )
                            .when(!disabled, |this| {
                                this.pressable(true)
                                    .on_mouse_move(window.listener_for(
                                        &state,
                                        move |state, _, _, cx| {
                                            if state.hovered_value != ix {
                                                state.hovered_value = ix;
                                                cx.notify();
                                            }
                                        },
                                    ))
                                    .on_click({
                                        let state = state.clone();
                                        let on_click = on_click.clone();
                                        move |_: &ClickEvent, window, cx| {
                                            let new = if value >= ix {
                                                ix.saturating_sub(1)
                                            } else {
                                                ix
                                            };

                                            state.update(cx, |state, cx| {
                                                state.value = new;
                                                cx.notify();
                                            });

                                            if let Some(on_click) = &on_click {
                                                on_click(&new, window, cx);
                                            }
                                        }
                                    })
                            }),
                    );
                }

                this
            })
            .a11y_disabled(disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::{rating_step, score_for_target};

    #[test]
    fn a_set_value_lands_on_the_nearest_star_in_range() {
        assert_eq!(score_for_target(2.4, 5), Some(2));
        assert_eq!(score_for_target(2.6, 5), Some(3));
        assert_eq!(score_for_target(-1., 5), Some(0));
        assert_eq!(score_for_target(9., 5), Some(5));
        assert_eq!(score_for_target(f64::NAN, 5), None);
        assert_eq!(score_for_target(f64::INFINITY, 5), None);
    }

    #[test]
    fn increment_and_decrement_step_like_the_reading_order_keys() {
        // The actions reuse the left-to-right step, so they never mirror.
        assert_eq!(rating_step("right", 4, 5, false), Some(5));
        assert_eq!(rating_step("left", 1, 5, false), Some(0));
    }

    #[test]
    fn keys_step_the_score_within_its_range() {
        assert_eq!(rating_step("right", 2, 5, false), Some(3));
        assert_eq!(rating_step("right", 5, 5, false), Some(5));
        assert_eq!(rating_step("left", 0, 5, false), Some(0));
        assert_eq!(rating_step("left", 3, 5, true), Some(4));
        assert_eq!(rating_step("down", 3, 5, false), Some(2));
        assert_eq!(rating_step("home", 3, 5, false), Some(0));
        assert_eq!(rating_step("end", 1, 5, false), Some(5));
        assert_eq!(rating_step("a", 1, 5, false), None);
    }

    #[test]
    fn page_keys_step_a_fifth_of_the_stars() {
        // Five stars: a page is one star.
        assert_eq!(rating_step("pageup", 2, 5, false), Some(3));
        assert_eq!(rating_step("pagedown", 2, 5, false), Some(1));
        // Ten stars: a page is two, and stops at the ends.
        assert_eq!(rating_step("pageup", 3, 10, false), Some(5));
        assert_eq!(rating_step("pageup", 9, 10, false), Some(10));
        assert_eq!(rating_step("pagedown", 1, 10, true), Some(0));
        // Seven stars: a fifth rounds up.
        assert_eq!(rating_step("pageup", 0, 7, false), Some(2));
    }
}
