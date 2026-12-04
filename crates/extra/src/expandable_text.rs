// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Expandable text: a long passage cut to a few lines, with "Show more" to read the rest and "Show less" to fold it again.
//!
//! The text is wrapped at the width it is laid out in, so the toggle shows
//! only when the text really runs past its lines, and it comes and
//! goes as the width changes. The owner can hold the open state with
//! [`ExpandableText::expanded`] and [`ExpandableText::on_toggle`], or leave
//! it to the element.

use std::rc::Rc;

use isonomic_ui::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    v_flex,
};
use isonomic_ui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, canvas, div, prelude::FluentBuilder as _,
};

/// Whether text that wraps to `wrapped` lines runs past `lines`.
pub fn overflows(wrapped: usize, lines: usize) -> bool {
    wrapped > lines
}

/// The label of the toggle.
pub fn toggle_label(expanded: bool) -> &'static str {
    if expanded { "Show less" } else { "Show more" }
}

type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

struct ExpandState {
    expanded: bool,
    overflows: bool,
}

/// A passage cut to a few lines, with a toggle to read it all.
#[derive(IntoElement)]
pub struct ExpandableText {
    id: ElementId,
    style: StyleRefinement,
    text: SharedString,
    lines: usize,
    expanded: Option<bool>,
    on_toggle: Option<ToggleHandler>,
}

impl ExpandableText {
    /// Show `text` cut to three lines.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            text: text.into(),
            lines: 3,
            expanded: None,
            on_toggle: None,
        }
    }

    /// Cut the text to this many lines. At least one.
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    /// Hold whether the text is open. Without it the element keeps its own.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Run with the new open state when the toggle is pressed.
    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl Styled for ExpandableText {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ExpandableText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            ElementId::NamedChild(self.id.clone().into(), "state".into()),
            cx,
            |_, _| ExpandState {
                expanded: false,
                overflows: false,
            },
        );
        let expanded = self.expanded.unwrap_or(state.read(cx).expanded);
        let overflowing = state.read(cx).overflows;
        let ink = cx.theme().foreground;
        // The text, with a canvas filling it that counts how many lines the
        // whole text wraps to at the width it was given.
        let measure_state = state.clone();
        let measure_text = self.text.clone();
        let lines = self.lines;
        let shown = div()
            .relative()
            .w_full()
            .when(!expanded, |this| this.line_clamp(lines).text_ellipsis())
            .child(self.text.clone())
            .when(!expanded, |this| {
                this.child(
                    canvas(
                        move |bounds, window, cx| {
                            let style = window.text_style();
                            let font_size = style.font_size.to_pixels(window.rem_size());
                            let run = style.to_run(measure_text.len());
                            let wrapped = window
                                .text_system()
                                .shape_text(
                                    measure_text.clone(),
                                    font_size,
                                    &[run],
                                    Some(bounds.size.width),
                                    None,
                                )
                                .map(|shaped| {
                                    shaped
                                        .iter()
                                        .map(|line| line.wrap_boundaries.len() + 1)
                                        .sum::<usize>()
                                })
                                .unwrap_or(0);
                            let cut = overflows(wrapped, lines);
                            if cut != measure_state.read(cx).overflows {
                                measure_state.update(cx, |state, cx| {
                                    state.overflows = cut;
                                    cx.notify();
                                });
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
            });

        let toggle_state = state;
        let on_toggle = self.on_toggle.clone();
        let controlled = self.expanded.is_some();

        v_flex()
            .id(self.id.clone())
            .w_full()
            .items_start()
            .gap_1()
            .text_color(ink)
            .child(shown)
            .when(expanded || overflowing, |this| {
                this.child(
                    div().child(
                        Button::new(ElementId::NamedChild(
                            self.id.clone().into(),
                            "toggle".into(),
                        ))
                        .link()
                        .xsmall()
                        .label(toggle_label(expanded))
                        .on_click(move |_, window, cx| {
                            let next = !expanded;
                            if !controlled {
                                toggle_state.update(cx, |state, cx| {
                                    state.expanded = next;
                                    cx.notify();
                                });
                            }
                            if let Some(on_toggle) = &on_toggle {
                                on_toggle(next, window, cx);
                            }
                        }),
                    ),
                )
            })
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_overflow_shows_the_toggle() {
        assert!(overflows(4, 3));
        assert!(!overflows(3, 3));
        assert!(!overflows(1, 3));
        assert_eq!(toggle_label(false), "Show more");
        assert_eq!(toggle_label(true), "Show less");
    }
}
