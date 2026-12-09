// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! An element crate can write accessibility nodes naming `isonomic_ui::a11y`
//! alone. This is mostly a compile test: each type an element writes is
//! named through the module, and the checks confirm they are the types the
//! tree reads. Adding a tree to an element's node needs a frame with
//! accessibility on, which test windows cannot build yet.

use isonomic_ui::a11y::{
    Action, Node, NodeId, Orientation, Rect, Role, SortDirection, SyntheticNode, Toggled,
    tree_child_id,
};

#[test]
fn nodes_are_written_with_the_library_names() {
    let mut header = Node::new(Role::ColumnHeader);
    header.set_label("Name");
    header.set_bounds(Rect::new(0., 0., 120., 24.));
    header.set_sort_direction(SortDirection::Descending);
    header.add_action(Action::Click);
    assert_eq!(header.role(), Role::ColumnHeader);
    assert_eq!(header.bounds(), Some(Rect::new(0., 0., 120., 24.)));
    assert_eq!(header.sort_direction(), Some(SortDirection::Descending));
    assert!(header.supports_action(Action::Click));

    let mut toggle = Node::new(Role::Switch);
    toggle.set_toggled(Toggled::True);
    toggle.set_orientation(Orientation::Horizontal);
    assert_eq!(toggle.toggled(), Some(Toggled::True));

    // Tree ids come back the same way for the same parent and key.
    let row = NodeId(7);
    assert_eq!(tree_child_id(row, 2usize), tree_child_id(row, 2usize));
    assert_ne!(tree_child_id(row, 2usize), tree_child_id(row, 3usize));
    let _ = SyntheticNode::new(0usize, header).child(SyntheticNode::new(1usize, toggle));
}
