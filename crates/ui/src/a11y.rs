// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The types an element writes into the accessibility tree, under the
//! library's own names, so an application or element crate depends on
//! `isonomic-ui` alone.
//!
//! An element with a role writes its node's properties in
//! `Element::write_a11y_info`, and adds nodes for content it draws itself in
//! `Element::a11y_synthetic_children`, through [`A11ySubtreeBuilder`],
//! [`SyntheticNode`] and [`A11ySubtreeExt`].
//!
//! Import these by name rather than with a glob: [`Action`] here is the
//! accessibility action, not GPUI's action trait.
//!
//! ```
//! use isonomic_ui::a11y::{
//!     A11ySubtreeBuilder, A11ySubtreeExt as _, Node, Rect, Role, SortDirection, SyntheticNode,
//! };
//!
//! /// The header row of a drawn table, sorted by its first column.
//! fn describe_header(columns: &[&str], builder: &mut A11ySubtreeBuilder) {
//!     let headers = columns.iter().enumerate().map(|(ix, title)| {
//!         let mut header = Node::new(Role::ColumnHeader);
//!         header.set_label(*title);
//!         header.set_column_index(ix);
//!         header.set_bounds(Rect::new(ix as f64 * 100., 0., (ix + 1) as f64 * 100., 24.));
//!         if ix == 0 {
//!             header.set_sort_direction(SortDirection::Ascending);
//!         }
//!         SyntheticNode::new(ix, header)
//!     });
//!     builder.push_tree(SyntheticNode::new("header", Node::new(Role::Row)).children(headers));
//! }
//! ```

pub use crate::A11ySubtreeBuilder;
pub use crate::accesskit::{
    Action, ActionData, ActionRequest, Affine, AriaCurrent, AutoComplete, Color, CustomAction,
    HasPopup, Invalid, ListStyle, Live, Node, NodeId, Orientation, Point, Rect, Role, ScrollHint,
    ScrollUnit, Size, SortDirection, TextAlign, TextDecoration, TextDirection, TextPosition,
    TextSelection, Toggled, Vec2, VerticalOffset,
};
pub use isonomic_ui_base::{A11yDisabledExt, A11ySubtreeExt, SyntheticNode, tree_child_id};
