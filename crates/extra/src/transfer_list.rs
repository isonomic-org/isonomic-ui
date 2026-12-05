// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Transfer list: two lists side by side, the items to choose from and the items chosen, with buttons that move the checked items between them.
//!
//! Press a row to check it, or Tab to its checkbox and press Space; the
//! arrow buttons between the lists move the checked rows across, and the
//! double arrows move every item that can move. Items keep the order they were given in on both
//! sides, so moving an item back puts it where it was. A disabled item
//! stays where it is. The chosen items are reported by id through
//! [`TransferList::on_change`]; the checked rows are the list's own state.

use std::collections::BTreeSet;
use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, IconName, PressTintExt as _, Sizable as _, button::Button,
    checkbox::Checkbox, h_flex, v_flex,
};
use isonomic_ui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

/// One item that can be moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferItem {
    /// A stable id, reported in the chosen list.
    pub id: SharedString,
    /// The text shown.
    pub label: SharedString,
    /// A second, quieter line, such as an email address.
    pub detail: Option<SharedString>,
    /// Whether the item is held where it is.
    pub disabled: bool,
}

impl TransferItem {
    /// An item with an id and a label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            disabled: false,
        }
    }

    /// A second line under the label.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Hold the item on its side.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Which list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The items to choose from.
    Source,
    /// The chosen items.
    Target,
}

/// The chosen ids after moving `moving` to `to`, in the items' order.
/// Disabled items and ids not in `items` are left where they are.
pub fn transfer(
    items: &[TransferItem],
    chosen: &[SharedString],
    moving: &BTreeSet<SharedString>,
    to: Side,
) -> Vec<SharedString> {
    items
        .iter()
        .filter(|item| {
            let was = chosen.contains(&item.id);
            if item.disabled || !moving.contains(&item.id) {
                was
            } else {
                to == Side::Target
            }
        })
        .map(|item| item.id.clone())
        .collect()
}

/// The ids on `side` that can move.
pub fn movable(items: &[TransferItem], chosen: &[SharedString], side: Side) -> Vec<SharedString> {
    items
        .iter()
        .filter(|item| !item.disabled && chosen.contains(&item.id) == (side == Side::Target))
        .map(|item| item.id.clone())
        .collect()
}

type ChangeHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

#[derive(Default)]
struct Checked(BTreeSet<SharedString>);

/// Two lists with buttons to move items between them.
#[derive(IntoElement)]
pub struct TransferList {
    id: ElementId,
    items: Vec<TransferItem>,
    chosen: Vec<SharedString>,
    titles: (SharedString, SharedString),
    height: f32,
    on_change: Option<ChangeHandler>,
}

impl TransferList {
    /// Lists for `items`, with the ids in `chosen` on the right.
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<TransferItem>,
        chosen: Vec<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            chosen,
            titles: ("Available".into(), "Chosen".into()),
            height: 260.,
            on_change: None,
        }
    }

    /// The two lists' titles. Default to "Available" and "Chosen".
    pub fn titles(
        mut self,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        self.titles = (source.into(), target.into());
        self
    }

    /// The height of each list in pixels. Defaults to 260.
    pub fn list_height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Run with the chosen ids after a move.
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn part(&self, part: impl Into<SharedString>) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), part.into())
    }
}

impl RenderOnce for TransferList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let checked = window.use_keyed_state(self.part("checked"), cx, |_, _| Checked::default());
        // Forget checks on items that moved or went away.
        let known: BTreeSet<SharedString> = self.items.iter().map(|i| i.id.clone()).collect();
        checked.update(cx, |c, _| c.0.retain(|id| known.contains(id)));
        let marks = checked.read(cx).0.clone();
        let items = Rc::new(self.items.clone());
        let chosen = Rc::new(self.chosen.clone());

        let list =
            |side: Side, title: SharedString, cx: &mut App| {
                let theme = cx.theme();
                let (border, quiet, selected, radius) = (
                    theme.border,
                    theme.muted_foreground,
                    theme.list_active,
                    theme.radius,
                );
                let on_side: Vec<&TransferItem> = self
                    .items
                    .iter()
                    .filter(|i| self.chosen.contains(&i.id) == (side == Side::Target))
                    .collect();
                let side_name = match side {
                    Side::Source => "source",
                    Side::Target => "target",
                };
                let checked_here = on_side.iter().filter(|i| marks.contains(&i.id)).count();
                let rows = on_side.into_iter().map(|item| {
                    let is_checked = marks.contains(&item.id);
                    let enabled = !item.disabled;
                    let toggle = {
                        let checked = checked.clone();
                        let id = item.id.clone();
                        move |cx: &mut App| {
                            checked.update(cx, |c, cx| {
                                if !c.0.remove(&id) {
                                    c.0.insert(id.clone());
                                }
                                cx.notify();
                            })
                        }
                    };
                    let by_box = toggle.clone();
                    h_flex()
                        .id(self.part(format!("row-{}", item.id)))
                        .test_support()
                        .role(Role::ListItem)
                        .aria_label(match &item.detail {
                            Some(detail) => format!("{}, {detail}", item.label),
                            None => item.label.to_string(),
                        })
                        .aria_selected(is_checked)
                        .w_full()
                        .px_2()
                        .py_1()
                        .gap_2()
                        .rounded(radius)
                        .when(is_checked, |this| this.bg(selected))
                        .when(!enabled, |this| this.opacity(0.5))
                        .pressable(enabled)
                        .when(enabled && !is_checked, |this| this.press_tint(cx))
                        .when(enabled && is_checked, |this| {
                            this.press_tint_on(selected, cx)
                        })
                        .when(enabled, |this| this.on_click(move |_, _, cx| toggle(cx)))
                        .child(
                            Checkbox::new(self.part(format!("check-{}", item.id)))
                                .checked(is_checked)
                                .accessibility_label(format!("Select {}", item.label))
                                .when(!enabled, |this| this.disabled(true))
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    by_box(cx);
                                }),
                        )
                        .child(
                            v_flex()
                                .min_w_0()
                                .child(div().text_body().truncate().child(item.label.clone()))
                                .when_some(item.detail.clone(), |this, detail| {
                                    this.child(
                                        div()
                                            .text_caption()
                                            .text_color(quiet)
                                            .truncate()
                                            .child(detail),
                                    )
                                }),
                        )
                });
                let count = self
                    .items
                    .iter()
                    .filter(|i| self.chosen.contains(&i.id) == (side == Side::Target))
                    .count();
                v_flex()
                    .flex_1()
                    .min_w(px(180.))
                    .border_1()
                    .border_color(border)
                    .rounded(theme.radius_lg)
                    .overflow_hidden()
                    .child(
                        h_flex()
                            .justify_between()
                            .px_3()
                            .py_2()
                            .border_b_1()
                            .border_color(border)
                            .child(div().text_label().child(title.clone()))
                            .child(div().text_caption().text_color(quiet).child(
                                if checked_here > 0 {
                                    format!("{checked_here} of {count} selected")
                                } else if count == 1 {
                                    "1 item".to_string()
                                } else {
                                    format!("{count} items")
                                },
                            )),
                    )
                    .child(
                        v_flex()
                            .id(self.part(side_name))
                            .test_support()
                            .role(Role::List)
                            .aria_label(title)
                            .h(px(self.height))
                            .overflow_y_scroll()
                            .p_1()
                            .gap_0p5()
                            .children(rows)
                            .when(count == 0, |this| {
                                this.child(
                                    div()
                                        .p_3()
                                        .text_caption()
                                        .text_color(quiet)
                                        .child("Nothing here"),
                                )
                            }),
                    )
            };

        let source = list(Side::Source, self.titles.0.clone(), cx);
        let target = list(Side::Target, self.titles.1.clone(), cx);

        let checked_on = |side: Side| -> BTreeSet<SharedString> {
            movable(&items, &chosen, side)
                .into_iter()
                .filter(|id| marks.contains(id))
                .collect()
        };
        let mover = |part: &str,
                     icon: IconName,
                     label: String,
                     moving: BTreeSet<SharedString>,
                     to: Side| {
            let (items, chosen, change, checked) = (
                items.clone(),
                chosen.clone(),
                self.on_change.clone(),
                checked.clone(),
            );
            let enabled = !moving.is_empty();
            Button::new(self.part(part.to_string()))
                .icon(icon)
                .outline()
                .small()
                .disabled(!enabled)
                .accessibility_label(label.clone())
                .tooltip(label)
                .on_click(move |_, window, cx| {
                    let next = transfer(&items, &chosen, &moving, to);
                    checked.update(cx, |c, cx| {
                        c.0.retain(|id| !moving.contains(id));
                        cx.notify();
                    });
                    if let Some(change) = &change {
                        change(next, window, cx);
                    }
                })
        };
        let right = checked_on(Side::Source);
        let left = checked_on(Side::Target);
        let all_right: BTreeSet<_> = movable(&items, &chosen, Side::Source).into_iter().collect();
        let all_left: BTreeSet<_> = movable(&items, &chosen, Side::Target).into_iter().collect();
        let to = self.titles.1.to_lowercase();
        let back = self.titles.0.to_lowercase();

        h_flex()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .items_center()
            .gap_3()
            .child(source)
            .child(
                v_flex()
                    .gap_2()
                    .child(mover(
                        "move-right",
                        IconName::ChevronRight,
                        format!("Move selected to {to}"),
                        right,
                        Side::Target,
                    ))
                    .child(mover(
                        "move-all-right",
                        IconName::ArrowRight,
                        format!("Move all to {to}"),
                        all_right,
                        Side::Target,
                    ))
                    .child(mover(
                        "move-left",
                        IconName::ChevronLeft,
                        format!("Move selected to {back}"),
                        left,
                        Side::Source,
                    ))
                    .child(mover(
                        "move-all-left",
                        IconName::ArrowLeft,
                        format!("Move all to {back}"),
                        all_left,
                        Side::Source,
                    )),
            )
            .child(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<TransferItem> {
        vec![
            TransferItem::new("a", "Ada"),
            TransferItem::new("b", "Ben"),
            TransferItem::new("c", "Cy").disabled(true),
            TransferItem::new("d", "Dee"),
        ]
    }

    fn ids(list: &[&str]) -> Vec<SharedString> {
        list.iter()
            .map(|s| SharedString::from(s.to_string()))
            .collect()
    }

    fn set(list: &[&str]) -> BTreeSet<SharedString> {
        ids(list).into_iter().collect()
    }

    #[test]
    fn moving_keeps_the_given_order() {
        let chosen = transfer(&items(), &ids(&["d"]), &set(&["b", "a"]), Side::Target);
        assert_eq!(chosen, ids(&["a", "b", "d"]));
        let back = transfer(&items(), &chosen, &set(&["a"]), Side::Source);
        assert_eq!(back, ids(&["b", "d"]));
    }

    #[test]
    fn disabled_and_unknown_items_stay_put() {
        let chosen = transfer(&items(), &ids(&["c"]), &set(&["c", "zz"]), Side::Source);
        assert_eq!(chosen, ids(&["c"]));
        let chosen = transfer(&items(), &[], &set(&["c"]), Side::Target);
        assert!(chosen.is_empty());
    }

    #[test]
    fn only_enabled_items_on_a_side_can_move() {
        assert_eq!(
            movable(&items(), &ids(&["a"]), Side::Source),
            ids(&["b", "d"])
        );
        assert_eq!(
            movable(&items(), &ids(&["a", "c"]), Side::Target),
            ids(&["a"])
        );
    }
}
