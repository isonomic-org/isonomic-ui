// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Synthetic accessibility nodes that hold nodes of their own.
//!
//! An element that draws its own content, such as a grid, describes it to
//! assistive technology with synthetic nodes, added from
//! `Element::a11y_synthetic_children`. The framework's builder adds each as a
//! leaf under the element's node. [`A11ySubtreeExt::push_tree`] adds a whole
//! tree instead, so a grid's rows can hold their cells, as the table and
//! grid roles expect.
//!
//! ```
//! use gpui::A11ySubtreeBuilder;
//! use gpui::accesskit::{Node, Role};
//! use isonomic_ui_base::{A11ySubtreeExt as _, SyntheticNode};
//!
//! /// Called from the grid element's `a11y_synthetic_children`.
//! fn describe_rows(rows: &[Vec<String>], builder: &mut A11ySubtreeBuilder) {
//!     for (row_ix, row) in rows.iter().enumerate() {
//!         let mut row_node = Node::new(Role::Row);
//!         row_node.set_row_index(row_ix);
//!         let cells = row.iter().enumerate().map(|(col_ix, text)| {
//!             let mut cell = Node::new(Role::Cell);
//!             cell.set_label(text.as_str());
//!             cell.set_row_index(row_ix);
//!             cell.set_column_index(col_ix);
//!             SyntheticNode::new(builder.synthetic_node_id(("cell", row_ix, col_ix)), cell)
//!         });
//!         let row_tree =
//!             SyntheticNode::new(builder.synthetic_node_id(("row", row_ix)), row_node)
//!                 .children(cells);
//!         builder.push_tree(row_tree);
//!     }
//! }
//! ```

use std::collections::HashSet;

use gpui::{A11ySubtreeBuilder, accesskit};

/// One synthetic node and the nodes it holds.
///
/// Make ids with `A11ySubtreeBuilder::synthetic_node_id`; they must be unique
/// in the whole tree.
pub struct SyntheticNode {
    id: accesskit::NodeId,
    node: accesskit::Node,
    children: Vec<SyntheticNode>,
}

impl SyntheticNode {
    /// A node with no children yet. Any children already set on `node` are
    /// replaced by the ones added here.
    pub fn new(id: accesskit::NodeId, node: accesskit::Node) -> Self {
        Self {
            id,
            node,
            children: Vec::new(),
        }
    }

    /// Adds a node this one holds, after the ones added before it.
    pub fn child(mut self, child: SyntheticNode) -> Self {
        self.children.push(child);
        self
    }

    /// Adds several nodes this one holds, in order.
    pub fn children(mut self, children: impl IntoIterator<Item = SyntheticNode>) -> Self {
        self.children.extend(children);
        self
    }

    /// This node's id.
    pub fn id(&self) -> accesskit::NodeId {
        self.id
    }
}

/// Adds trees of synthetic nodes under an element's accessibility node.
pub trait A11ySubtreeExt {
    /// Adds `tree` under the element's node: its root becomes a child of the
    /// element, and every node in it the child of the node that holds it.
    ///
    /// A node whose id comes up again later in `tree` is left out there,
    /// with everything it holds. Ids must also differ from the rest of the
    /// frame's tree: a node whose id is already there is left out of its
    /// parent, as the framework does for a repeated leaf. Returns whether the
    /// root was added.
    fn push_tree(&mut self, tree: SyntheticNode) -> bool;
}

impl A11ySubtreeExt for A11ySubtreeBuilder<'_> {
    fn push_tree(&mut self, tree: SyntheticNode) -> bool {
        // The framework appends every pushed node to the element's children,
        // so note them before and set them afterwards: the element keeps
        // only the root, and each node keeps exactly one parent.
        let before = self.parent_node().children().to_vec();
        let root = tree.id;
        let mut seen = HashSet::new();
        let Some(tree) = without_repeats(tree, &mut seen) else {
            return false;
        };
        let pushed = push_post_order(tree, &mut |id, node| self.push_child(id, node));
        let mut children = before;
        if pushed {
            children.push(root);
        }
        self.parent_node().set_children(children);
        pushed
    }
}

/// The tree without any node whose id came earlier in it, so a repeat adds
/// nothing, not even what it holds.
fn without_repeats(
    tree: SyntheticNode,
    seen: &mut HashSet<accesskit::NodeId>,
) -> Option<SyntheticNode> {
    if !seen.insert(tree.id) {
        return None;
    }
    let SyntheticNode { id, node, children } = tree;
    let children = children
        .into_iter()
        .filter_map(|child| without_repeats(child, seen))
        .collect();
    Some(SyntheticNode { id, node, children })
}

/// Pushes the nodes a tree holds before the tree's own node, so each node
/// lists only the children that were added. `push` returns whether a node
/// was added.
fn push_post_order(
    tree: SyntheticNode,
    push: &mut impl FnMut(accesskit::NodeId, accesskit::Node) -> bool,
) -> bool {
    let SyntheticNode {
        id,
        mut node,
        children,
    } = tree;
    let added: Vec<_> = children
        .into_iter()
        .filter_map(|child| {
            let child_id = child.id;
            push_post_order(child, push).then_some(child_id)
        })
        .collect();
    node.set_children(added);
    push(id, node)
}

#[cfg(test)]
mod tests {
    use super::{SyntheticNode, push_post_order, without_repeats};
    use gpui::accesskit::{Node, NodeId, Role};
    use std::collections::HashSet;

    fn cell(id: u64) -> SyntheticNode {
        SyntheticNode::new(NodeId(id), Node::new(Role::Cell))
    }

    #[test]
    fn rows_hold_their_cells_and_each_node_is_added_once() {
        let grid = SyntheticNode::new(NodeId(1), Node::new(Role::RowGroup)).children([
            SyntheticNode::new(NodeId(10), Node::new(Role::Row)).children([cell(11), cell(12)]),
            SyntheticNode::new(NodeId(20), Node::new(Role::Row)).child(cell(21)),
        ]);
        let mut added = Vec::new();
        assert!(push_post_order(grid, &mut |id, node| {
            added.push((id, node));
            true
        }));

        let ids: Vec<_> = added.iter().map(|(id, _)| id.0).collect();
        // Children before the node that holds them; the root last.
        assert_eq!(ids, [11, 12, 10, 21, 20, 1]);
        let children = |id: u64| {
            let (_, node) = added.iter().find(|(node_id, _)| node_id.0 == id).unwrap();
            node.children().iter().map(|id| id.0).collect::<Vec<_>>()
        };
        assert_eq!(children(1), [10, 20]);
        assert_eq!(children(10), [11, 12]);
        assert_eq!(children(20), [21]);
        assert!(children(11).is_empty());
        // Every node but the root is held by exactly one other node.
        let held: Vec<_> = added.iter().flat_map(|(_, node)| node.children()).collect();
        assert_eq!(held.len(), held.iter().collect::<HashSet<_>>().len());
        assert_eq!(held.len(), added.len() - 1);
    }

    #[test]
    fn a_node_that_is_not_added_is_dropped_from_its_parent() {
        let row = SyntheticNode::new(NodeId(10), Node::new(Role::Row)).children([
            cell(11),
            cell(12),
            cell(13),
        ]);
        let mut added = Vec::new();
        assert!(push_post_order(row, &mut |id, node| {
            // The tree already holds 12.
            if id.0 == 12 {
                return false;
            }
            added.push((id, node));
            true
        }));
        let (_, row) = added.iter().find(|(id, _)| id.0 == 10).unwrap();
        assert_eq!(row.children(), [NodeId(11), NodeId(13)]);
    }

    #[test]
    fn a_repeated_id_drops_the_later_node_and_what_it_holds() {
        let tree = SyntheticNode::new(NodeId(1), Node::new(Role::RowGroup)).children([
            SyntheticNode::new(NodeId(10), Node::new(Role::Row)).child(cell(11)),
            SyntheticNode::new(NodeId(10), Node::new(Role::Row)).child(cell(12)),
        ]);
        let tree = without_repeats(tree, &mut HashSet::new()).unwrap();
        let mut ids = Vec::new();
        push_post_order(tree, &mut |id, _| {
            ids.push(id.0);
            true
        });
        assert_eq!(ids, [11, 10, 1]);
    }

    #[test]
    fn existing_children_are_replaced_by_the_tree_children() {
        let mut node = Node::new(Role::Row);
        node.push_child(NodeId(99));
        let row = SyntheticNode::new(NodeId(10), node).child(cell(11));
        let mut added = Vec::new();
        push_post_order(row, &mut |id, node| {
            added.push((id, node));
            true
        });
        assert_eq!(added.last().unwrap().1.children(), [NodeId(11)]);
    }
}
