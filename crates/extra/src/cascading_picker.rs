// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cascading picker: a field that chooses through nested levels, such as region, country and city, one column per level.
//!
//! Pressing the field opens columns beside each other: choosing an item
//! with children opens the next column, and choosing an item without
//! children picks the whole path and closes. With the keyboard, Up and Down
//! move in the open column, Right or Enter goes into a branch, Left goes
//! back a level, Enter on a leaf picks it, and Escape closes with nothing
//! changed. The field shows the picked path joined with " / ".

use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, PressTintExt as _, Sizable as _,
    button::Button, h_flex, popover::Popover, v_flex,
};
use isonomic_ui::{
    App, Context, ElementId, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px,
};

/// One choice, perhaps with choices under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CascadeOption {
    /// The value reported in the picked path.
    pub value: SharedString,
    /// The text shown.
    pub label: SharedString,
    /// The next level's choices; empty for a leaf.
    pub children: Vec<CascadeOption>,
    /// Whether the choice can be taken.
    pub disabled: bool,
}

impl CascadeOption {
    /// A leaf choice.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            children: Vec::new(),
            disabled: false,
        }
    }

    /// The choices under this one.
    pub fn children(mut self, children: Vec<CascadeOption>) -> Self {
        self.children = children;
        self
    }

    /// Hold the choice out of reach.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether choosing this picks it, rather than opening a column.
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

/// The options along `path`, one per step, stopping where the path leaves
/// the tree.
pub fn resolve<'a>(options: &'a [CascadeOption], path: &[SharedString]) -> Vec<&'a CascadeOption> {
    let mut level = options;
    let mut found = Vec::new();
    for value in path {
        let Some(option) = level.iter().find(|o| &o.value == value) else {
            break;
        };
        found.push(option);
        level = &option.children;
    }
    found
}

/// The columns open for `path`: the top level, then the children of each
/// branch on the path.
pub fn columns<'a>(
    options: &'a [CascadeOption],
    path: &[SharedString],
) -> Vec<&'a [CascadeOption]> {
    let mut result = vec![options];
    for option in resolve(options, path) {
        if !option.is_leaf() {
            result.push(&option.children);
        }
    }
    result
}

/// The labels of `path` joined for the field, or `None` when it does not
/// name a leaf.
pub fn path_label(options: &[CascadeOption], path: &[SharedString]) -> Option<String> {
    let found = resolve(options, path);
    (found.len() == path.len() && found.last().is_some_and(|o| o.is_leaf())).then(|| {
        found
            .iter()
            .map(|o| o.label.as_ref())
            .collect::<Vec<_>>()
            .join(" / ")
    })
}

/// A key the open picker handles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CascadeKey {
    /// The previous choice in the column.
    Up,
    /// The next choice in the column.
    Down,
    /// Into the highlighted branch.
    Right,
    /// Back to the previous column.
    Left,
    /// Into a branch, or pick a leaf.
    Enter,
}

/// What a key does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CascadeStep {
    /// Highlight this path.
    Browse(Vec<SharedString>),
    /// Pick this path, a leaf, and close.
    Pick(Vec<SharedString>),
    /// Nothing to do.
    Stay,
}

fn first_enabled(level: &[CascadeOption]) -> Option<&CascadeOption> {
    level.iter().find(|o| !o.disabled)
}

/// What `key` does with `path` highlighted. An empty path highlights the
/// first enabled top-level choice on any key.
pub fn step(options: &[CascadeOption], path: &[SharedString], key: CascadeKey) -> CascadeStep {
    let found = resolve(options, path);
    let Some(current) = found.last().copied() else {
        return match first_enabled(options) {
            Some(o) => CascadeStep::Browse(vec![o.value.clone()]),
            None => CascadeStep::Stay,
        };
    };
    let path: Vec<SharedString> = path[..found.len()].to_vec();
    let level: &[CascadeOption] = if found.len() == 1 {
        options
    } else {
        &found[found.len() - 2].children
    };
    let ix = level
        .iter()
        .position(|o| o.value == current.value)
        .unwrap_or(0);
    let sibling = |forward: bool| {
        let mut candidates: Vec<&CascadeOption> = if forward {
            level[ix + 1..].iter().collect()
        } else {
            level[..ix].iter().rev().collect()
        };
        candidates.retain(|o| !o.disabled);
        candidates.first().map(|o| {
            let mut next = path.clone();
            *next.last_mut().expect("a current choice") = o.value.clone();
            CascadeStep::Browse(next)
        })
    };
    let deeper = || {
        first_enabled(&current.children).map(|child| {
            let mut next = path.clone();
            next.push(child.value.clone());
            CascadeStep::Browse(next)
        })
    };
    let outcome = match key {
        CascadeKey::Up => sibling(false),
        CascadeKey::Down => sibling(true),
        // A disabled choice, reached only through the value passed in, is
        // not entered or picked.
        CascadeKey::Right | CascadeKey::Enter if current.disabled => None,
        CascadeKey::Right => deeper(),
        CascadeKey::Left => {
            (path.len() > 1).then(|| CascadeStep::Browse(path[..path.len() - 1].to_vec()))
        }
        CascadeKey::Enter if current.is_leaf() => Some(CascadeStep::Pick(path.clone())),
        CascadeKey::Enter => deeper(),
    };
    outcome.unwrap_or(CascadeStep::Stay)
}

type ChangeHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

struct Browse {
    focus: FocusHandle,
    path: Vec<SharedString>,
}

/// A field that picks a path through nested choices.
#[derive(IntoElement)]
pub struct CascadingPicker {
    id: ElementId,
    options: Rc<Vec<CascadeOption>>,
    value: Vec<SharedString>,
    placeholder: SharedString,
    label: SharedString,
    width: f32,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl CascadingPicker {
    /// A picker over `options` showing `value`, a path of values from the
    /// top level to a leaf, or an empty path.
    pub fn new(
        id: impl Into<ElementId>,
        options: Vec<CascadeOption>,
        value: Vec<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            options: Rc::new(options),
            value,
            placeholder: "Choose\u{2026}".into(),
            label: "Choice".into(),
            width: 260.,
            disabled: false,
            on_change: None,
        }
    }

    /// The text shown while nothing is picked.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// What is being picked, read by a screen reader, such as "Office".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The field's width in pixels. Defaults to 260.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Show the value without letting it change.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Run with the picked path.
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn part(id: &ElementId, part: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(id.clone().into(), part.into())
}

impl RenderOnce for CascadingPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let browse = window.use_keyed_state(part(&self.id, "browse"), cx, |_, cx| Browse {
            focus: cx.focus_handle(),
            path: Vec::new(),
        });
        let focus = browse.read(cx).focus.clone();
        let shown = path_label(&self.options, &self.value);
        let spoken = format!(
            "{}: {}",
            self.label,
            shown.clone().unwrap_or_else(|| "none".into())
        );
        let trigger = Button::new(part(&self.id, "field"))
            .outline()
            .w(px(self.width))
            .disabled(self.disabled)
            .label(shown.unwrap_or_else(|| self.placeholder.to_string()))
            .dropdown_caret(true)
            .accessibility_label(spoken);

        let reset = browse.clone();
        let value = self.value.clone();
        let (id, options, change) = (
            self.id.clone(),
            self.options.clone(),
            self.on_change.clone(),
        );
        Popover::new(self.id.clone())
            .track_focus(&focus)
            .trigger(trigger)
            .on_open_change(move |open, _, cx| {
                if *open {
                    reset.update(cx, |b, cx| {
                        b.path = value.clone();
                        cx.notify();
                    });
                }
            })
            .content(move |_, _, cx| {
                let path = browse.read(cx).path.clone();
                render_columns(&id, &options, &path, &browse, change.clone(), cx)
            })
    }
}

fn render_columns(
    id: &ElementId,
    options: &Rc<Vec<CascadeOption>>,
    path: &[SharedString],
    browse: &isonomic_ui::Entity<Browse>,
    change: Option<ChangeHandler>,
    cx: &mut Context<isonomic_ui::component::popover::PopoverState>,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let (border, quiet, selected, radius) = (
        theme.border,
        theme.muted_foreground,
        theme.list_active,
        theme.radius,
    );
    let popover = cx.entity();
    let focus = browse.read(cx).focus.clone();
    let cols = columns(options, path);
    let column_views: Vec<_> = cols
        .iter()
        .enumerate()
        .map(|(depth, level)| {
            let rows = level.iter().map(|option| {
                let on_path = path.get(depth) == Some(&option.value);
                let enabled = !option.disabled;
                let mut target: Vec<SharedString> = path[..depth.min(path.len())].to_vec();
                target.push(option.value.clone());
                let leaf = option.is_leaf();
                let (browse, change, popover) = (browse.clone(), change.clone(), popover.clone());
                h_flex()
                    .id(part(id, format!("item-{depth}-{}", option.value)))
                    .test_support()
                    .role(Role::TreeItem)
                    .aria_label(option.label.clone())
                    .aria_selected(on_path)
                    .when(!leaf, |this| this.aria_expanded(on_path))
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded(radius)
                    .when(on_path, |this| this.bg(selected))
                    .when(!enabled, |this| this.opacity(0.5))
                    .pressable(enabled)
                    .when(enabled && !on_path, |this| this.press_tint(cx))
                    .when(enabled && on_path, |this| this.press_tint_on(selected, cx))
                    .when(enabled, |this| {
                        this.on_click(move |_, window, cx| {
                            browse.update(cx, |b, cx| {
                                b.path = target.clone();
                                cx.notify();
                            });
                            if leaf {
                                popover.update(cx, |p, cx| p.dismiss(window, cx));
                                if let Some(change) = &change {
                                    change(target.clone(), window, cx);
                                }
                            }
                        })
                    })
                    .child(div().text_body().truncate().child(option.label.clone()))
                    .when(!leaf, |this| {
                        this.child(Icon::new(IconName::ChevronRight).xsmall().text_color(quiet))
                    })
            });
            v_flex()
                .id(part(id, format!("column-{depth}")))
                .role(Role::Group)
                .w(px(180.))
                .max_h(px(280.))
                .overflow_y_scroll()
                .p_1()
                .gap_0p5()
                .when(depth > 0, |this| this.border_l_1().border_color(border))
                .children(rows)
        })
        .collect();

    let keys = browse.clone();
    let opts = options.clone();
    let picked = change.clone();
    let closer = popover;
    h_flex()
        .id(part(id, "columns"))
        .test_support()
        .role(Role::Tree)
        .aria_label("Choices")
        .track_focus(&focus)
        .items_start()
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = match event.keystroke.key.as_str() {
                "up" => CascadeKey::Up,
                "down" => CascadeKey::Down,
                "right" => CascadeKey::Right,
                "left" => CascadeKey::Left,
                "enter" | "space" => CascadeKey::Enter,
                _ => return,
            };
            cx.stop_propagation();
            let path = keys.read(cx).path.clone();
            match step(&opts, &path, key) {
                CascadeStep::Browse(next) => keys.update(cx, |b, cx| {
                    b.path = next;
                    cx.notify();
                }),
                CascadeStep::Pick(next) => {
                    closer.update(cx, |p, cx| p.dismiss(window, cx));
                    if let Some(change) = &picked {
                        change(next, window, cx);
                    }
                }
                CascadeStep::Stay => {}
            }
        })
        .children(column_views)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<CascadeOption> {
        vec![
            CascadeOption::new("eu", "Europe").children(vec![
                CascadeOption::new("fr", "France").children(vec![
                    CascadeOption::new("par", "Paris"),
                    CascadeOption::new("lyo", "Lyon").disabled(true),
                    CascadeOption::new("mar", "Marseille"),
                ]),
                CascadeOption::new("de", "Germany"),
            ]),
            CascadeOption::new("as", "Asia").disabled(true),
            CascadeOption::new("am", "Americas"),
        ]
    }

    fn p(list: &[&str]) -> Vec<SharedString> {
        list.iter()
            .map(|s| SharedString::from(s.to_string()))
            .collect()
    }

    #[test]
    fn a_path_opens_a_column_per_branch() {
        let t = tree();
        assert_eq!(columns(&t, &[]).len(), 1);
        assert_eq!(columns(&t, &p(&["eu"])).len(), 2);
        assert_eq!(columns(&t, &p(&["eu", "fr", "par"])).len(), 3);
        assert_eq!(columns(&t, &p(&["eu", "nowhere"])).len(), 2);
    }

    #[test]
    fn only_a_leaf_path_has_a_label() {
        let t = tree();
        assert_eq!(
            path_label(&t, &p(&["eu", "fr", "par"])).as_deref(),
            Some("Europe / France / Paris")
        );
        assert_eq!(path_label(&t, &p(&["eu", "fr"])), None);
        assert_eq!(path_label(&t, &p(&["eu", "xx"])), None);
        assert_eq!(path_label(&t, &[]), None);
    }

    #[test]
    fn arrows_move_and_skip_disabled_choices() {
        let t = tree();
        assert_eq!(
            step(&t, &[], CascadeKey::Down),
            CascadeStep::Browse(p(&["eu"]))
        );
        assert_eq!(
            step(&t, &p(&["eu"]), CascadeKey::Down),
            CascadeStep::Browse(p(&["am"]))
        );
        assert_eq!(step(&t, &p(&["am"]), CascadeKey::Down), CascadeStep::Stay);
        assert_eq!(
            step(&t, &p(&["am"]), CascadeKey::Up),
            CascadeStep::Browse(p(&["eu"]))
        );
        assert_eq!(
            step(&t, &p(&["eu", "fr", "par"]), CascadeKey::Down),
            CascadeStep::Browse(p(&["eu", "fr", "mar"]))
        );
    }

    #[test]
    fn right_and_enter_go_in_left_goes_back_enter_picks_a_leaf() {
        let t = tree();
        assert_eq!(
            step(&t, &p(&["eu"]), CascadeKey::Right),
            CascadeStep::Browse(p(&["eu", "fr"]))
        );
        assert_eq!(
            step(&t, &p(&["eu", "fr"]), CascadeKey::Enter),
            CascadeStep::Browse(p(&["eu", "fr", "par"]))
        );
        assert_eq!(
            step(&t, &p(&["eu", "fr", "par"]), CascadeKey::Enter),
            CascadeStep::Pick(p(&["eu", "fr", "par"]))
        );
        assert_eq!(
            step(&t, &p(&["eu", "fr"]), CascadeKey::Left),
            CascadeStep::Browse(p(&["eu"]))
        );
        assert_eq!(step(&t, &p(&["eu"]), CascadeKey::Left), CascadeStep::Stay);
        assert_eq!(step(&t, &p(&["am"]), CascadeKey::Right), CascadeStep::Stay);
        assert_eq!(step(&t, &p(&["as"]), CascadeKey::Enter), CascadeStep::Stay);
    }

    #[test]
    fn a_disabled_branch_is_not_entered() {
        let t = vec![
            CascadeOption::new("eu", "Europe")
                .disabled(true)
                .children(vec![CascadeOption::new("fr", "France")]),
        ];
        assert_eq!(step(&t, &p(&["eu"]), CascadeKey::Right), CascadeStep::Stay);
        assert_eq!(step(&t, &p(&["eu"]), CascadeKey::Enter), CascadeStep::Stay);
    }
}
