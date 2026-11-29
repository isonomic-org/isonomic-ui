// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The one cursor rule for pressable controls.
//!
//! Everything a person can press — buttons, links, checkboxes, switches,
//! radios, tabs, menu items, select triggers, accordion headers, pagination
//! items, rows that open something — shows the pointing hand while it can be
//! pressed. A disabled control shows the arrow. Text fields keep the text
//! cursor, and elements that cannot be pressed are left alone.
//!
//! Base controls call [`PressableExt::pressable`] before they apply the
//! caller's style, so a caller can still refine the cursor for one instance.
//!
//! Something a person moves by dragging it (a movable grid item, a reorder
//! handle) shows the open hand at rest and the closed hand while it is held:
//! [`PressableExt::grabbable`]. Edges that resize show a resize cursor.
//!
//! `crates/ui/tests/cursor_rule.rs` checks the sources: every press handler
//! sits in a function that also sets a cursor.

use gpui::{CursorStyle, Styled};

/// Applies the pressable cursor rule to an element.
pub trait PressableExt: Styled + Sized {
    /// Shows the pointing hand while `enabled`, and the arrow otherwise.
    ///
    /// The arrow is set explicitly when disabled, so a disabled control inside
    /// a pressable row or card does not inherit the row's pointing hand.
    fn pressable(self, enabled: bool) -> Self {
        self.cursor(pressable_cursor(enabled))
    }

    /// Shows the open hand while the element can be picked up, and the
    /// closed hand while `dragging`.
    fn grabbable(self, dragging: bool) -> Self {
        self.cursor(grab_cursor(dragging))
    }
}

impl<T: Styled> PressableExt for T {}

/// The cursor a pressable control shows in the given state.
pub fn pressable_cursor(enabled: bool) -> CursorStyle {
    if enabled {
        CursorStyle::PointingHand
    } else {
        CursorStyle::Arrow
    }
}

/// The cursor something a person drags shows: the closed hand while held.
pub fn grab_cursor(dragging: bool) -> CursorStyle {
    if dragging {
        CursorStyle::ClosedHand
    } else {
        CursorStyle::OpenHand
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{InteractiveElement as _, div};

    #[test]
    fn enabled_controls_show_the_pointing_hand() {
        let mut element = div().id("pressable").pressable(true);
        assert_eq!(
            element.interactivity().base_style.mouse_cursor,
            Some(CursorStyle::PointingHand)
        );
    }

    #[test]
    fn disabled_controls_show_the_arrow() {
        let mut element = div().id("pressable").pressable(false);
        assert_eq!(
            element.interactivity().base_style.mouse_cursor,
            Some(CursorStyle::Arrow)
        );
    }

    #[test]
    fn draggable_elements_show_the_hand_and_close_it_while_held() {
        let mut element = div().id("grab").grabbable(false);
        assert_eq!(
            element.interactivity().base_style.mouse_cursor,
            Some(CursorStyle::OpenHand)
        );
        let mut element = div().id("grab").grabbable(true);
        assert_eq!(
            element.interactivity().base_style.mouse_cursor,
            Some(CursorStyle::ClosedHand)
        );
    }
}
