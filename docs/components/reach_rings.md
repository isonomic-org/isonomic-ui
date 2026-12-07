# Reach rings

Everything that a key, an assistant or a tool can get to, drawn hop by hop
in rings around it. What it reaches directly sits on the first ring, what
those reach on the next, and every affected node is outlined in the danger
colour with its path traced back to the middle, so the extent of the
damage shows at a glance.

## Installation

The rings live in the `isonomic-ui-extra` crate, next to the kit.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
isonomic-ui-extra = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui isonomic-ui-extra --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage

Build one `ReachNode` per thing that can be reached from your own records,
name the kinds for the legend, and react when the reader points at a node.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;
use isonomic_ui_extra::reach_rings::{ReachNode, ReachRings};

struct Access {
    target: &'static str,
    name: &'static str,
    kind: &'static str,
    via: Option<&'static str>,
    writes: bool,
    why: Option<&'static str>,
}

fn token_reach(grants: &[Access]) -> impl IntoElement {
    let nodes = grants.iter().map(|grant| {
        let mut node = ReachNode::new(grant.target, grant.name, grant.kind);
        if let Some(via) = grant.via {
            node = node.through(via).indirect();
        }
        if grant.writes {
            node = node.affected();
        }
        if let Some(why) = grant.why {
            node = node.note(why);
        }
        node
    });
    let hit = grants.iter().filter(|grant| grant.writes).count();
    ReachRings::new("token-reach", "What this token reaches", "deploy-token")
        .subtitle("Created 3 days ago")
        .initials("DT")
        .nodes(nodes)
        .kind_colored("queue", "Queue", hsla(0.47, 0.7, 0.4, 1.0))
        .kind("table", "Table")
        .aside(
            Tag::danger()
                .rounded_full()
                .child(format!("{hit} affected")),
        )
        .on_select(|node, _window, _cx| println!("pointing at {node:?}"))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ReachRings::new` | `(impl Into<ElementId>, title, centre)` | none | The header title and the name of the thing everything is measured from. |
| `initials` | `impl Into<SharedString>` | first two letters of the centre | Letters shown in the middle disc. |
| `icon` | `impl Into<Icon>` | none | An icon for the middle instead of letters. |
| `nodes` | `impl IntoIterator<Item = ReachNode>` | none | Everything it can reach. The depth comes from the `through` chain: the first ring is spaced evenly round the middle and later rings fan out round the node they come through. |
| `kind` | `(key, name)` | none | Names a kind for the legend; kinds take the data colours in the order they are named, then in the order they first appear. |
| `kind_colored` | `(key, name, impl Into<Hsla>)` | none | Names a kind and gives it its own colour. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `aside` | `impl IntoElement` | none | The far end of the header, for example a tag with the number affected. |
| `on_select` | `Fn(&ReachNode, &mut Window, &mut App)` | none | Runs when a node is pointed at or reached with the arrow keys. |
| `Styled` methods | `StyleRefinement` | | Size and spacing of the panel; the rings scale to the width they get. |

Each node is a `ReachNode`:

```rust
use isonomic_ui_extra::reach_rings::ReachNode;

fn nodes() -> Vec<ReachNode> {
    vec![
        // On the first ring, of the kind keyed "table".
        ReachNode::new("orders", "orders table", "table"),
        // One hop further out, reached through "orders"; dashed and outlined.
        ReachNode::new("refunds", "refunds queue", "queue")
            .through("orders")
            .indirect()
            .affected()
            .note("Can be written by the token"),
    ]
}
```

- `new(id, label, kind)`: a node reached straight from the middle, with a
  key into the kinds
- `through(id)`: the node it is reached through; a node whose parent is
  missing hangs off the middle
- `affected()`: outlined in the danger colour, with its path to the middle
  traced
- `indirect()`: its edge and ring are dashed
- `note(text)`: a line under its name while it is picked

`ring_layout(&nodes)` gives the placement on its own, and `hops(depth)` and
`node_reading` give the words the rings use, for tests or your own
summary.
