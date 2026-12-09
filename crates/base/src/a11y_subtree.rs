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
//! Nodes are named by keys, not ids. A tree's root is keyed among the trees
//! of its element, and every other node among its siblings. Their ids are
//! 64-bit hashes of those keys, kept apart from the ids `synthetic_node_id`
//! gives, so a tree's nodes collide with each other or with leaves the
//! element adds with `push_child` only by hash chance.
//! [`A11ySubtreeExt::tree_node_id`] and [`tree_child_id`] give a node's id
//! back, for example to name it as the active descendant. A key is hashed
//! with its type, so pass the same type there as to [`SyntheticNode::new`]:
//! `0usize` and `0i32` are different keys.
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
//!             // Keyed among the cells of this row.
//!             SyntheticNode::new(col_ix, cell)
//!         });
//!         // Keyed among the trees of this element.
//!         builder.push_tree(SyntheticNode::new(("row", row_ix), row_node).children(cells));
//!     }
//! }
//!
//! /// Names the active cell, from the same call, while the grid is focused.
//! fn mark_active_cell(row_ix: usize, col_ix: usize, builder: &mut A11ySubtreeBuilder) {
//!     let row = builder.tree_node_id(("row", row_ix));
//!     builder.set_active_descendant(isonomic_ui_base::tree_child_id(row, col_ix));
//! }
//! ```

use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
};

use gpui::{A11ySubtreeBuilder, accesskit};

/// Sets tree ids apart from the ids callers derive with
/// `A11ySubtreeBuilder::synthetic_node_id`.
const TREE_MARKER: &str = "isonomic_ui_base::a11y_subtree";

fn hash_key(key: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

/// The id of the node keyed `key` among the nodes `parent` holds, in a tree
/// added with [`A11ySubtreeExt::push_tree`]. Start from
/// [`A11ySubtreeExt::tree_node_id`] for the root.
pub fn tree_child_id(parent: accesskit::NodeId, key: impl Hash) -> accesskit::NodeId {
    child_id(parent, hash_key(key))
}

fn child_id(parent: accesskit::NodeId, key: u64) -> accesskit::NodeId {
    accesskit::NodeId(hash_key((TREE_MARKER, parent.0, key)))
}

/// One synthetic node and the nodes it holds.
pub struct SyntheticNode {
    key: u64,
    node: accesskit::Node,
    children: Vec<SyntheticNode>,
}

impl SyntheticNode {
    /// A node named `key`: among the trees of its element when it is a root,
    /// otherwise among the nodes its parent holds. Any children already set
    /// on `node` are replaced by the ones added here.
    pub fn new(key: impl Hash, node: accesskit::Node) -> Self {
        Self {
            key: hash_key(key),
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
}

/// Adds trees of synthetic nodes under an element's accessibility node.
pub trait A11ySubtreeExt {
    /// Adds `tree` under the element's node: its root becomes a child of the
    /// element, and every node in it the child of the node that holds it.
    ///
    /// A node whose key repeats an earlier sibling's is left out, with
    /// everything it holds. Root keys must differ across the trees one
    /// `a11y_synthetic_children` call adds: a repeated root is refused whole,
    /// as the framework refuses a repeated leaf (debug builds stop on it), and
    /// the frame's tree stays well formed. A node below the root can only be
    /// refused if its derived id happens to equal another node's; its parent
    /// then lists that other node too, and the frame's tree is malformed.
    /// Returns whether the tree was added.
    fn push_tree(&mut self, tree: SyntheticNode) -> bool;

    /// The id of the root of the tree keyed `key`, as
    /// [`push_tree`](Self::push_tree) derives it.
    fn tree_node_id(&self, key: impl Hash) -> accesskit::NodeId;

    /// Names `id`, one of this element's synthetic nodes, as the active
    /// descendant of the element's node, so assistive technology that
    /// follows the relation announces it, for example the active cell of a
    /// drawn grid. Call it from the focused element, with an id from
    /// [`tree_node_id`](Self::tree_node_id), [`tree_child_id`] or
    /// `synthetic_node_id`; the last call in a frame wins.
    ///
    /// This sets the active-descendant relation only. The window still
    /// reports the element itself as focused, so a screen reader that tracks
    /// focus rather than the relation keeps announcing the element; keep its
    /// value or description current too.
    fn set_active_descendant(&mut self, id: accesskit::NodeId);
}

impl A11ySubtreeExt for A11ySubtreeBuilder<'_> {
    fn push_tree(&mut self, tree: SyntheticNode) -> bool {
        let root = self.synthetic_node_id((TREE_MARKER, tree.key));
        // The framework appends every pushed node to the element's children,
        // so note them before and set them afterwards: the element keeps
        // only the root, and each node keeps exactly one parent.
        let before = self.parent_node().children().to_vec();
        let pushed = push_pre_order(root, tree, &mut |id, node| self.push_child(id, node));
        let mut children = before;
        if pushed {
            children.push(root);
        }
        self.parent_node().set_children(children);
        pushed
    }

    fn tree_node_id(&self, key: impl Hash) -> accesskit::NodeId {
        self.synthetic_node_id((TREE_MARKER, hash_key(key)))
    }

    fn set_active_descendant(&mut self, id: accesskit::NodeId) {
        self.parent_node().set_active_descendant(id);
    }
}

/// Pushes `tree` under `id`, then the nodes it holds, each under an id
/// derived from its parent's and its own key. A child whose key repeats an
/// earlier sibling's is left out, and nothing a refused node holds is pushed,
/// so no node is left that nothing holds. `push` returns whether a node was
/// added.
fn push_pre_order(
    id: accesskit::NodeId,
    tree: SyntheticNode,
    push: &mut impl FnMut(accesskit::NodeId, accesskit::Node) -> bool,
) -> bool {
    let SyntheticNode {
        mut node, children, ..
    } = tree;
    let mut keys = HashSet::new();
    let children: Vec<_> = children
        .into_iter()
        .filter(|child| keys.insert(child.key))
        .map(|child| (child_id(id, child.key), child))
        .collect();
    node.set_children(children.iter().map(|(id, _)| *id).collect::<Vec<_>>());
    if !push(id, node) {
        return false;
    }
    for (child_id, child) in children {
        push_pre_order(child_id, child, push);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{SyntheticNode, push_pre_order, tree_child_id};
    use gpui::accesskit::{Node, NodeId, Role};
    use std::collections::{HashMap, HashSet};

    fn cell(key: usize) -> SyntheticNode {
        SyntheticNode::new(key, Node::new(Role::Cell))
    }

    fn push_all(root: NodeId, tree: SyntheticNode) -> (bool, Vec<(NodeId, Node)>) {
        let mut added = Vec::new();
        let pushed = push_pre_order(root, tree, &mut |id, node| {
            added.push((id, node));
            true
        });
        (pushed, added)
    }

    #[test]
    fn rows_hold_their_cells_and_each_node_has_one_parent() {
        let root = NodeId(1);
        let grid = SyntheticNode::new("grid", Node::new(Role::RowGroup)).children([
            SyntheticNode::new(0usize, Node::new(Role::Row)).children([cell(0), cell(1)]),
            SyntheticNode::new(1usize, Node::new(Role::Row)).child(cell(0)),
        ]);
        let (pushed, added) = push_all(root, grid);
        assert!(pushed);

        let row = |ix: usize| tree_child_id(root, ix);
        let nodes: HashMap<_, _> = added.iter().map(|(id, node)| (*id, node)).collect();
        assert_eq!(added.len(), 6, "every node is added once");
        assert_eq!(added[0].0, root, "the root comes first");
        assert_eq!(nodes[&root].children(), [row(0), row(1)]);
        assert_eq!(
            nodes[&row(0)].children(),
            [tree_child_id(row(0), 0usize), tree_child_id(row(0), 1usize)]
        );
        // The same cell key in another row is another node.
        assert_eq!(nodes[&row(1)].children(), [tree_child_id(row(1), 0usize)]);
        assert_ne!(tree_child_id(row(0), 0usize), tree_child_id(row(1), 0usize));
        // Every node but the root is held by exactly one other node, and
        // every child listed is a node that was added.
        let held: Vec<_> = added.iter().flat_map(|(_, node)| node.children()).collect();
        assert_eq!(held.len(), held.iter().collect::<HashSet<_>>().len());
        assert_eq!(held.len(), added.len() - 1);
        assert!(held.iter().all(|id| nodes.contains_key(id)));
    }

    #[test]
    fn a_repeated_sibling_key_drops_the_later_node_and_what_it_holds() {
        let root = NodeId(1);
        let tree = SyntheticNode::new("grid", Node::new(Role::RowGroup)).children([
            SyntheticNode::new(0usize, Node::new(Role::Row)).child(cell(0)),
            SyntheticNode::new(0usize, Node::new(Role::Row)).children([cell(5), cell(6)]),
        ]);
        let (_, added) = push_all(root, tree);
        assert_eq!(added.len(), 3);
        assert_eq!(added[0].1.children(), [tree_child_id(root, 0usize)]);
    }

    #[test]
    fn a_refused_root_adds_nothing_it_holds() {
        let root = NodeId(1);
        let row = SyntheticNode::new(0usize, Node::new(Role::Row)).child(cell(0));
        let mut ids = Vec::new();
        assert!(!push_pre_order(root, row, &mut |id, _| {
            ids.push(id);
            false
        }));
        assert_eq!(ids, [root]);
    }

    #[test]
    fn a_refused_child_stays_listed_in_its_parent() {
        // Only a derived id that equals another node's is refused below the
        // root; the parent was added first and still lists it.
        let root = NodeId(1);
        let row = SyntheticNode::new(0usize, Node::new(Role::Row)).children([cell(0), cell(1)]);
        let refused = tree_child_id(root, 0usize);
        let mut added = Vec::new();
        assert!(push_pre_order(root, row, &mut |id, node| {
            if id == refused {
                return false;
            }
            added.push((id, node));
            true
        }));
        assert_eq!(added.len(), 2);
        assert_eq!(
            added[0].1.children(),
            [refused, tree_child_id(root, 1usize)]
        );
    }

    #[test]
    fn existing_children_are_replaced_by_the_tree_children() {
        let root = NodeId(1);
        let mut node = Node::new(Role::Row);
        node.push_child(NodeId(99));
        let (_, added) = push_all(root, SyntheticNode::new(0usize, node).child(cell(3)));
        assert_eq!(added[0].1.children(), [tree_child_id(root, 3usize)]);
    }
}
