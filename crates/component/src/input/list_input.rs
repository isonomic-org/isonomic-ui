// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A text field with a list of suggestions under it, the counterpart of an
//! HTML input with a data list.
//!
//! Typing searches the list with the field's text and opens it under the
//! field. Up and Down move through the list while the caret stays in the
//! field, Enter picks the highlighted item, Escape closes the list, and a
//! click picks an item. The field keeps whatever the person typed until an
//! item is picked: the list's delegate decides what picking does, usually
//! putting the item's text in the field.

use gpui::{
    App, Bounds, Context, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, StyleRefinement, Styled, Subscription, Window,
    deferred, div, prelude::FluentBuilder as _,
};
use isonomic_ui_base::input::{Enter, Escape, InputEvent, MoveDown, MoveUp};

use super::{Input, InputState};
use crate::{
    ElementExt as _, Sizable, Size, StyledExt as _, ThemeStyled as _,
    actions::{SelectDown, SelectUp},
    list::{List, ListDelegate, ListEvent, ListState},
    sizing::DROPDOWN_LIST_PADDING,
    v_flex,
};

/// A field that suggests items from a list as the person types.
#[derive(IntoElement)]
pub struct ListInput<D: ListDelegate> {
    id: ElementId,
    field: Input,
    input: Entity<InputState>,
    list: Entity<ListState<D>>,
    size: Size,
    max_height: Pixels,
    style: StyleRefinement,
}

impl<D: ListDelegate> ListInput<D> {
    /// Show `field`, the input for `input`, with suggestions from `list`.
    pub fn new(
        id: impl Into<ElementId>,
        field: Input,
        input: &Entity<InputState>,
        list: &Entity<ListState<D>>,
    ) -> Self {
        Self {
            id: id.into(),
            field,
            input: input.clone(),
            list: list.clone(),
            size: Size::default(),
            max_height: gpui::px(240.),
            style: StyleRefinement::default(),
        }
    }

    /// The tallest the list grows before it scrolls; 240 by default.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = height.into();
        self
    }
}

impl<D: ListDelegate> Sizable for ListInput<D> {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl<D: ListDelegate> Styled for ListInput<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the field remembers between frames.
struct Popup {
    open: bool,
    bounds: Bounds<Pixels>,
    _subscriptions: [Subscription; 2],
}

impl Popup {
    fn new<D: ListDelegate>(
        input: &Entity<InputState>,
        list: &Entity<ListState<D>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let searched = list.clone();
        let focus = list.read(cx).focus_handle.clone();
        Self {
            open: false,
            bounds: Bounds::default(),
            _subscriptions: [
                cx.subscribe_in(input, window, move |popup, input, event, window, cx| {
                    match event {
                        InputEvent::Change => {
                            if !input.read(cx).focus_handle(cx).is_focused(window) {
                                return;
                            }
                            let text = input.read(cx).value().to_string();
                            search(&searched, &text, window, cx);
                            popup.set_open(!text.trim().is_empty(), cx);
                        }
                        InputEvent::Blur => {
                            // A click in the list moves focus there for a moment;
                            // only a blur that leaves both closes it.
                            let focus = focus.clone();
                            let popup = cx.entity();
                            window.defer(cx, move |window, cx| {
                                if !focus.contains_focused(window, cx) && !focus.is_focused(window)
                                {
                                    popup.update(cx, |popup, cx| popup.set_open(false, cx));
                                }
                            });
                        }
                        _ => {}
                    }
                }),
                cx.subscribe_in(list, window, {
                    let input = input.clone();
                    move |popup, _, event: &ListEvent, window, cx| match event {
                        ListEvent::Confirm(_) | ListEvent::Cancel => {
                            popup.set_open(false, cx);
                            // Back to typing after a click in the list.
                            input.update(cx, |input, cx| input.focus(window, cx));
                        }
                        ListEvent::Select(_) => {}
                    }
                }),
            ],
        }
    }

    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            cx.notify();
        }
    }
}

/// Search `list` for `text` with nothing highlighted, so Enter keeps what
/// was typed until Up or Down picks a row.
fn search<D: ListDelegate>(
    list: &Entity<ListState<D>>,
    text: &str,
    window: &mut Window,
    cx: &mut App,
) {
    list.update(cx, |list, cx| {
        list.set_query(text, window, cx);
        list._set_selected_index(None, window, cx);
    });
}

impl<D: ListDelegate> RenderOnce for ListInput<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input = self.input.clone();
        let list = self.list.clone();
        let popup = window.use_keyed_state(
            ElementId::NamedChild(self.id.clone().into(), "popup".into()),
            cx,
            |window, cx| {
                list.update(cx, |list, cx| list.set_searchable(false, cx));
                Popup::new(&input, &list, window, cx)
            },
        );
        let (open, bounds) = {
            let popup = popup.read(cx);
            (popup.open, popup.bounds)
        };
        let has_rows = list.read(cx).has_items(cx);
        let showing = open && has_rows;

        let measured = popup.clone();
        let down = (popup.clone(), list.clone(), input.clone());
        let up = (popup.clone(), list.clone());
        let enter = (popup.clone(), list.clone());
        let escape = popup.clone();
        let dismiss = popup.clone();

        div()
            .id(self.id.clone())
            .relative()
            .refine_style(&self.style)
            .on_prepaint(move |bounds, _, cx| {
                measured.update(cx, |popup, _| popup.bounds = bounds);
            })
            .capture_action(move |_: &MoveDown, window: &mut Window, cx: &mut App| {
                let (popup, list, input) = &down;
                if popup.read(cx).open {
                    list.update(cx, |list, cx| {
                        list.on_action_select_next(&SelectDown, window, cx)
                    });
                } else {
                    let text = input.read(cx).value().to_string();
                    search(list, &text, window, cx);
                    popup.update(cx, |popup, cx| popup.set_open(true, cx));
                }
                cx.stop_propagation();
            })
            .capture_action(move |_: &MoveUp, window: &mut Window, cx: &mut App| {
                let (popup, list) = &up;
                if popup.read(cx).open {
                    list.update(cx, |list, cx| {
                        list.on_action_select_prev(&SelectUp, window, cx)
                    });
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Enter, window: &mut Window, cx: &mut App| {
                let (popup, list) = &enter;
                let picks = popup.read(cx).open && list.read(cx).selected_index().is_some();
                if picks {
                    list.update(cx, |list, cx| list.confirm_selected(window, cx));
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Escape, _: &mut Window, cx: &mut App| {
                if escape.read(cx).open {
                    escape.update(cx, |popup, cx| popup.set_open(false, cx));
                    cx.stop_propagation();
                }
            })
            .child(self.field.with_size(self.size))
            .when(showing, |this| {
                this.child(
                    deferred(crate::popover::dropdown_popup(
                        ("list-input-popup", popup.entity_id()),
                        bounds,
                        v_flex()
                            .occlude()
                            .w(bounds.size.width)
                            .popover_style(cx)
                            .child(
                                List::new(&list)
                                    .with_size(self.size)
                                    .max_h(self.max_height)
                                    .paddings(gpui::Edges::all(DROPDOWN_LIST_PADDING)),
                            )
                            .on_mouse_down_out(move |_, _, cx| {
                                dismiss.update(cx, |popup, cx| popup.set_open(false, cx));
                            }),
                        // Suggestions open as the field is typed in; keep the
                        // entrance, as the other text-field popups do.
                        false,
                        cx,
                    ))
                    .with_priority(isonomic_ui_base::POPUP_PRIORITY),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IndexPath, list::ListItem};
    use gpui::{AppContext as _, Render, Task, TestAppContext, VisualTestContext};

    const FRUITS: &[&str] = &["Apple", "Apricot", "Banana", "Cherry"];

    struct Fruits {
        field: Entity<InputState>,
        shown: Vec<&'static str>,
        selected: Option<usize>,
    }

    impl ListDelegate for Fruits {
        type Item = ListItem;

        fn perform_search(
            &mut self,
            query: &str,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) -> Task<()> {
            let query = query.to_lowercase();
            self.shown = FRUITS
                .iter()
                .copied()
                .filter(|fruit| fruit.to_lowercase().starts_with(&query))
                .collect();
            Task::ready(())
        }

        fn items_count(&self, _: usize, _: &App) -> usize {
            self.shown.len()
        }

        fn render_item(
            &mut self,
            ix: IndexPath,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) -> Option<Self::Item> {
            Some(ListItem::new(ix).child(*self.shown.get(ix.row)?))
        }

        fn set_selected_index(
            &mut self,
            ix: Option<IndexPath>,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) {
            self.selected = ix.map(|ix| ix.row);
        }

        fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
            if let Some(&fruit) = self.selected.and_then(|row| self.shown.get(row)) {
                self.field
                    .update(cx, |field, cx| field.set_value(fruit, window, cx));
            }
        }
    }

    struct Harness {
        field: Entity<InputState>,
        list: Entity<ListState<Fruits>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ListInput::new("fruit", Input::new(&self.field), &self.field, &self.list)
        }
    }

    fn harness(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<Harness>) {
        cx.update(crate::init);
        let (view, cx) = cx.add_window_view(|window, cx| {
            let field = cx.new(|cx| InputState::new(window, cx));
            let list = cx.new(|cx| {
                ListState::new(
                    Fruits {
                        field: field.clone(),
                        shown: Vec::new(),
                        selected: None,
                    },
                    window,
                    cx,
                )
            });
            Harness { field, list }
        });
        cx.update(|window, cx| {
            let field = view.read(cx).field.clone();
            field.update(cx, |field, cx| field.focus(window, cx));
        });
        cx.run_until_parked();
        (cx, view)
    }

    fn value(cx: &mut VisualTestContext, view: &Entity<Harness>) -> String {
        cx.update(|_, cx| view.read(cx).field.read(cx).value().to_string())
    }

    #[gpui::test]
    fn typing_searches_and_enter_picks_the_highlighted_item(cx: &mut TestAppContext) {
        let (cx, view) = harness(cx);
        cx.simulate_input("ap");
        cx.run_until_parked();
        assert_eq!(
            cx.update(|_, cx| view.read(cx).list.read(cx).delegate().shown.len()),
            2,
            "the list is searched with the field's text"
        );
        cx.simulate_keystrokes("down down enter");
        cx.run_until_parked();
        assert_eq!(value(cx, &view), "Apricot");
    }

    #[gpui::test]
    fn escape_closes_the_list_and_keeps_the_typed_text(cx: &mut TestAppContext) {
        let (cx, view) = harness(cx);
        cx.simulate_input("ch");
        cx.run_until_parked();
        cx.simulate_keystrokes("down escape enter");
        cx.run_until_parked();
        assert_eq!(
            value(cx, &view),
            "ch",
            "nothing is picked once the list is closed"
        );
        cx.simulate_keystrokes("down down enter");
        cx.run_until_parked();
        assert_eq!(value(cx, &view), "Cherry", "Down opens it again");
    }
}
