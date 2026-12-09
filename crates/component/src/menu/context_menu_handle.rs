// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening a context menu from code, such as from Shift+F10 or the Menu key.

use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

use gpui::{App, Bounds, Pixels, Point, Window, point, px};

use super::context_menu::{ContextMenuSharedState, open_menu};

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
/// The handle follows the trigger it was last drawn with, and lets go of it
/// once that trigger is no longer drawn. Attach each handle to one trigger:
/// with several, the one drawn last is the one it opens.
#[derive(Clone, Default)]
pub struct ContextMenuHandle {
    // Weak, so a handle kept in a view keeps neither the trigger's menu nor,
    // through the menu builder, the view itself alive.
    target: Rc<RefCell<Weak<RefCell<ContextMenuSharedState>>>>,
}

impl ContextMenuHandle {
    /// A handle not yet attached to a trigger.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the menu at `position`, in window coordinates, as a secondary
    /// click there would. A point outside the trigger, as it was last drawn,
    /// moves to its nearest edge, since the menu belongs to the trigger. The
    /// menu takes focus and gives it back on dismiss, as when opened by the
    /// pointer.
    ///
    /// Returns `false`, and opens nothing, when no trigger is drawn with this
    /// handle or the trigger has no area.
    pub fn open_at(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) -> bool {
        let Some(shared_state) = self.target.borrow().upgrade() else {
            return false;
        };
        let (builder, bounds) = {
            let state = shared_state.borrow();
            (state.builder.clone(), state.bounds)
        };
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return false;
        }
        open_menu(
            &shared_state,
            &builder,
            clamp_into(position, bounds),
            window,
            cx,
        );
        true
    }

    /// Closes the menu, as Escape does: focus goes back to where it was
    /// before the menu opened, unless it has moved elsewhere since.
    ///
    /// Returns `false`, and does nothing, when the menu is not open.
    pub fn close(&self, window: &mut Window, cx: &mut App) -> bool {
        let Some(shared_state) = self.target.borrow().upgrade() else {
            return false;
        };
        let (open, menu) = {
            let state = shared_state.borrow();
            (state.open, state.menu_view.clone())
        };
        if !open {
            return false;
        }
        match menu {
            Some(menu) => menu.update(cx, |menu, cx| menu.close(window, cx)),
            // Asked to close before the menu was built: it never shows, and
            // focus goes back to where it was if it was left on a menu this
            // open replaced.
            None => {
                let focus_return = {
                    let mut state = shared_state.borrow_mut();
                    state.open = false;
                    state.pending_focus_return.take()
                };
                if let Some((replaced, previous)) = focus_return
                    && replaced.contains_focused(window, cx)
                {
                    window.focus(&previous, cx);
                }
                window.refresh();
            }
        }
        true
    }

    /// Whether the menu is open.
    pub fn is_open(&self) -> bool {
        self.target
            .borrow()
            .upgrade()
            .is_some_and(|state| state.borrow().open)
    }

    pub(super) fn attach(&self, shared_state: &Rc<RefCell<ContextMenuSharedState>>) {
        *self.target.borrow_mut() = Rc::downgrade(shared_state);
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
        Bounds, Context, Entity, FocusHandle, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, VisualTestContext, Window, actions, div, point, prelude::*, px, size,
    };
    use std::{cell::Cell, rc::Rc};

    actions!(context_menu_handle_test, [CopyCell]);

    struct Cells {
        handle: ContextMenuHandle,
        copied: Rc<Cell<bool>>,
        focus: FocusHandle,
        /// Inside the trigger.
        inner: FocusHandle,
        /// Outside both the trigger and the menu.
        elsewhere: FocusHandle,
        shown: bool,
    }

    impl Render for Cells {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let copied = self.copied.clone();
            div()
                .size_full()
                .track_focus(&self.focus)
                .on_action(move |_: &CopyCell, _, _| copied.set(true))
                .when(self.shown, |this| {
                    this.child(
                        div()
                            .id("cells")
                            .w(px(200.))
                            .h(px(100.))
                            .child(div().id("inner").size_4().track_focus(&self.inner))
                            .context_menu(|menu, window, cx| {
                                menu.menu("Copy", Box::new(CopyCell)).submenu(
                                    "More",
                                    window,
                                    cx,
                                    |menu, _, _| menu.menu("Copy again", Box::new(CopyCell)),
                                )
                            })
                            .handle(&self.handle),
                    )
                })
                .child(div().id("elsewhere").size_4().track_focus(&self.elsewhere))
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
        let (view, cx) = cx.add_window_view({
            let handle = handle.clone();
            let copied = copied.clone();
            move |window, cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                Cells {
                    handle,
                    copied,
                    focus,
                    inner: cx.focus_handle(),
                    elsewhere: cx.focus_handle(),
                    shown: true,
                }
            }
        });
        let cx: &mut VisualTestContext = cx;
        let focus = view.read_with(cx, |view, _| view.focus.clone());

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
        // Focus goes back to where it was before the menu opened.
        cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&focus)));

        // Once the trigger is no longer drawn, the handle lets it go.
        view.update(cx, |view, cx| {
            view.shown = false;
            cx.notify();
        });
        cx.update(|window, cx| _ = window.draw(cx));
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(!cx.update(|window, cx| handle.open_at(point(px(5.), px(5.)), window, cx)));
        assert!(!handle.is_open());
    }

    fn open_cells(
        cx: &mut TestAppContext,
    ) -> (ContextMenuHandle, Entity<Cells>, &mut VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::default());
            crate::menu::init(cx);
        });
        let handle = ContextMenuHandle::new();
        let (view, cx) = cx.add_window_view({
            let handle = handle.clone();
            move |window, cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                Cells {
                    handle,
                    copied: Rc::default(),
                    focus,
                    inner: cx.focus_handle(),
                    elsewhere: cx.focus_handle(),
                    shown: true,
                }
            }
        });
        // Focus changes are reported only while the window is active.
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        (handle, view, cx)
    }

    fn open_menu(handle: &ContextMenuHandle, cx: &mut VisualTestContext) {
        assert!(cx.update(|window, cx| handle.open_at(point(px(20.), px(20.)), window, cx)));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(handle.is_open());
    }

    #[gpui::test]
    fn code_closes_the_menu_and_focus_goes_back(cx: &mut TestAppContext) {
        let (handle, view, cx) = open_cells(cx);
        let focus = view.read_with(cx, |view, _| view.focus.clone());
        open_menu(&handle, cx);

        assert!(cx.update(|window, cx| handle.close(window, cx)));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(!handle.is_open());
        cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&focus)));
        // A closed menu has nothing to close.
        assert!(!cx.update(|window, cx| handle.close(window, cx)));
    }

    #[gpui::test]
    fn closing_before_the_menu_is_built_shows_nothing(cx: &mut TestAppContext) {
        let (handle, view, cx) = open_cells(cx);
        let focus = view.read_with(cx, |view, _| view.focus.clone());
        assert!(cx.update(|window, cx| {
            handle.open_at(point(px(20.), px(20.)), window, cx) && handle.close(window, cx)
        }));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(!handle.is_open());
        cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&focus)));
    }

    #[gpui::test]
    fn focus_moved_away_in_code_closes_the_menu_and_stays(cx: &mut TestAppContext) {
        let (handle, view, cx) = open_cells(cx);
        let elsewhere = view.read_with(cx, |view, _| view.elsewhere.clone());
        open_menu(&handle, cx);

        cx.update(|window, cx| elsewhere.focus(window, cx));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(!handle.is_open());
        // The menu does not take focus back to where it opened from.
        cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&elsewhere)));
    }

    #[gpui::test]
    fn focus_moved_into_the_trigger_keeps_the_menu_open(cx: &mut TestAppContext) {
        let (handle, view, cx) = open_cells(cx);
        let inner = view.read_with(cx, |view, _| view.inner.clone());
        open_menu(&handle, cx);

        cx.update(|window, cx| inner.focus(window, cx));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(handle.is_open());
    }

    #[gpui::test]
    fn keyboard_focus_into_a_submenu_keeps_the_menu_open(cx: &mut TestAppContext) {
        let (handle, _, cx) = open_cells(cx);
        open_menu(&handle, cx);
        // Down to "More", then Right into its submenu.
        cx.simulate_keystrokes("down down right");
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(handle.is_open());
        // Focus is in the submenu, not on the top menu.
        cx.update(|window, cx| {
            let state = handle.target.borrow().upgrade().unwrap();
            let menu = state.borrow().menu_view.clone().unwrap();
            let submenu = menu.read(cx).active_submenu().expect("the submenu is open");
            assert!(submenu.read(cx).focus_handle.contains_focused(window, cx));
            assert!(!menu.read(cx).focus_handle.is_focused(window));
        });
    }

    #[gpui::test]
    fn closing_a_reopened_menu_before_it_is_built_gives_focus_back(cx: &mut TestAppContext) {
        let (handle, view, cx) = open_cells(cx);
        let focus = view.read_with(cx, |view, _| view.focus.clone());
        open_menu(&handle, cx);
        // Reopen over the open menu, and close before the new one is built.
        assert!(cx.update(|window, cx| {
            handle.open_at(point(px(40.), px(40.)), window, cx) && handle.close(window, cx)
        }));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        assert!(!handle.is_open());
        cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&focus)));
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
