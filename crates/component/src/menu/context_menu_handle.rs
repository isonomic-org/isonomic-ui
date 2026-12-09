// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening a context menu from code, such as from Shift+F10 or the Menu key.

use std::{cell::RefCell, rc::Rc};

use gpui::{App, Bounds, Pixels, Point, Window, point, px};

use super::context_menu::{ContextMenuSharedState, MenuBuilder, open_menu};

/// What the handle needs from the trigger it was last drawn with.
pub(super) struct HandleTarget {
    pub(super) shared_state: Rc<RefCell<ContextMenuSharedState>>,
    pub(super) builder: Option<Rc<MenuBuilder>>,
    pub(super) bounds: Bounds<Pixels>,
}

/// Opens the menu of a [`ContextMenu`](super::ContextMenu) from code.
///
/// Create one handle per trigger, keep it in your view, and attach it with
/// [`ContextMenu::handle`](super::ContextMenu::handle). Calling
/// [`open_at`](Self::open_at) opens the same menu a secondary click opens,
/// so keyboard users reach it too, for example on Shift+F10 or the Menu key:
///
/// ```ignore
/// div()
///     .id("cells")
///     .context_menu(|menu, _, _| menu.menu("Copy", Box::new(Copy)))
///     .handle(&self.menu_handle)
/// ```
///
/// The handle knows its trigger once the trigger has been drawn; before that,
/// `open_at` does nothing and returns `false`.
#[derive(Clone, Default)]
pub struct ContextMenuHandle {
    target: Rc<RefCell<Option<HandleTarget>>>,
}

impl ContextMenuHandle {
    /// A handle not yet attached to a trigger.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the menu at `position`, in window coordinates, as a secondary
    /// click there would. A point outside the trigger is moved to its nearest
    /// edge, since the menu belongs to the trigger. The menu takes focus and
    /// gives it back on dismiss, as when opened by the pointer.
    ///
    /// Returns `false`, and opens nothing, when the trigger has not been
    /// drawn yet.
    pub fn open_at(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) -> bool {
        let Some((shared_state, builder, bounds)) = self.target.borrow().as_ref().map(|target| {
            (
                target.shared_state.clone(),
                target.builder.clone(),
                target.bounds,
            )
        }) else {
            return false;
        };
        open_menu(
            &shared_state,
            &builder,
            clamp_into(position, bounds),
            window,
            cx,
        );
        true
    }

    /// Whether the menu is open.
    pub fn is_open(&self) -> bool {
        self.target
            .borrow()
            .as_ref()
            .is_some_and(|target| target.shared_state.borrow().open)
    }

    pub(super) fn attach(&self, target: HandleTarget) {
        *self.target.borrow_mut() = Some(target);
    }
}

/// The point inside `bounds` nearest to `position`. The far edges are
/// exclusive, so the result is one that `Bounds::contains` accepts.
fn clamp_into(position: Point<Pixels>, bounds: Bounds<Pixels>) -> Point<Pixels> {
    let max = bounds.bottom_right();
    let inside = |value: Pixels, low: Pixels, high: Pixels| {
        let high = (high - px(0.5)).max(low);
        value.clamp(low, high)
    };
    point(
        inside(position.x, bounds.origin.x, max.x),
        inside(position.y, bounds.origin.y, max.y),
    )
}

#[cfg(test)]
mod tests {
    use super::{ContextMenuHandle, clamp_into};
    use crate::menu::ContextMenuExt as _;
    use crate::theme::Theme;
    use gpui::{
        Bounds, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
        VisualTestContext, Window, actions, div, point, prelude::*, px, size,
    };
    use std::{cell::Cell, rc::Rc};

    actions!(context_menu_handle_test, [CopyCell]);

    struct Cells {
        handle: ContextMenuHandle,
        copied: Rc<Cell<bool>>,
    }

    impl Render for Cells {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let copied = self.copied.clone();
            div()
                .size_full()
                .on_action(move |_: &CopyCell, _, _| copied.set(true))
                .child(
                    div()
                        .id("cells")
                        .w(px(200.))
                        .h(px(100.))
                        .context_menu(|menu, _, _| menu.menu("Copy", Box::new(CopyCell)))
                        .handle(&self.handle),
                )
        }
    }

    #[gpui::test]
    fn code_opens_the_same_menu_a_secondary_click_opens(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::default());
            crate::menu::init(cx);
        });
        let handle = ContextMenuHandle::new();
        let copied = Rc::new(Cell::new(false));
        let (_, cx) = cx.add_window_view({
            let handle = handle.clone();
            let copied = copied.clone();
            move |_, _| Cells { handle, copied }
        });
        let cx: &mut VisualTestContext = cx;

        // A handle no trigger has been drawn with has nothing to open.
        let unattached = ContextMenuHandle::new();
        assert!(!cx.update(|window, cx| unattached.open_at(point(px(5.), px(5.)), window, cx)));
        assert!(!unattached.is_open());

        cx.update(|window, cx| _ = window.draw(cx));
        // A point beyond the trigger still opens its menu, at its edge.
        assert!(cx.update(|window, cx| handle.open_at(point(px(400.), px(40.)), window, cx)));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(handle.is_open());

        cx.simulate_keystrokes("down enter");
        cx.run_until_parked();
        assert!(copied.get());
        assert!(!handle.is_open());
    }

    #[test]
    fn a_point_outside_the_trigger_moves_to_its_nearest_edge() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(100.), px(50.)));
        let inside = point(px(40.), px(30.));
        assert_eq!(clamp_into(inside, bounds), inside);
        let clamped = clamp_into(point(px(500.), px(0.)), bounds);
        assert!(bounds.contains(&clamped));
        assert_eq!(clamped.y, px(20.));
        let clamped = clamp_into(point(px(-5.), px(200.)), bounds);
        assert!(bounds.contains(&clamped));
        assert_eq!(clamped.x, px(10.));
    }
}
