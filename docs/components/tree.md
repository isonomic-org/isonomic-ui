# Tree

A list of nested rows for hierarchical data: folders and files, an outline,
categories inside categories. Branches open and close, the arrow keys move
through the rows, and every row is drawn by a closure of yours, so it can
carry icons, badges or anything else.

## Import

```rust
use isonomic_ui::component::tree::{Tree, TreeEntry, TreeEvent, TreeItem, TreeState, tree};
```

## Usage

### Basic tree

The rows live in a `TreeState` entity, built from `TreeItem` values with a
unique id and a label. `tree` draws them with your row closure, which
returns a `ListItem`.

```rust
use isonomic_ui::component::list::ListItem;
use isonomic_ui::component::tree::{TreeItem, TreeState, tree};
use isonomic_ui::*;

fn notes_state(cx: &mut App) -> Entity<TreeState> {
    cx.new(|cx| {
        TreeState::new(cx).items(vec![
            TreeItem::new("work", "Work")
                .expanded(true)
                .child(TreeItem::new("work/q3", "Q3 planning"))
                .child(TreeItem::new("work/hiring", "Hiring")),
            TreeItem::new("home", "Home"),
        ])
    })
}

fn notes(state: &Entity<TreeState>) -> impl IntoElement {
    tree(state, |ix, entry, _selected, _window, _cx| {
        ListItem::new(ix).child(entry.item().label.clone())
    })
}
```

### File tree with icons

`TreeEntry` tells the closure how deep the row is and whether it is an
open folder; use it for the indent and the icon.

```rust
use isonomic_ui::component::list::ListItem;
use isonomic_ui::component::tree::{TreeState, tree};
use isonomic_ui::component::{IconName, h_flex};
use isonomic_ui::*;

fn files(state: &Entity<TreeState>) -> impl IntoElement {
    tree(state, |ix, entry, _selected, _window, _cx| {
        let icon = match (entry.is_folder(), entry.is_expanded()) {
            (false, _) => IconName::File,
            (true, true) => IconName::FolderOpen,
            (true, false) => IconName::Folder,
        };
        ListItem::new(ix)
            .pl(px(14.) * entry.depth() + px(10.))
            .child(
                h_flex()
                    .gap_2()
                    .child(icon)
                    .child(entry.item().label.clone()),
            )
    })
}
```

### Loading items in the background

Build the items off the main thread and hand them over with `set_items`.

```rust
use isonomic_ui::component::tree::{TreeItem, TreeState};
use isonomic_ui::*;

struct Explorer {
    tree: Entity<TreeState>,
}

fn folder_items(folder: &std::path::Path) -> Vec<TreeItem> {
    let Ok(read) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    read.flatten()
        .map(|entry| {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let item = TreeItem::new(path.to_string_lossy().to_string(), name);
            if path.is_dir() {
                item.children(folder_items(&path))
            } else {
                item
            }
        })
        .collect()
}

impl Explorer {
    fn open(&mut self, folder: std::path::PathBuf, cx: &mut Context<Self>) {
        let tree = self.tree.clone();
        cx.spawn(async move |_, cx| {
            let items = folder_items(&folder);
            tree.update(cx, |tree, cx| tree.set_items(items, cx))
        })
        .detach();
    }
}
```

### Reacting to a pick

Pressing a row selects it, and pressing a folder also opens or closes it.
Add `on_click` to the row to act on it too.

```rust
use isonomic_ui::component::list::ListItem;
use isonomic_ui::component::tree::{TreeState, tree};
use isonomic_ui::*;

struct Outline {
    tree: Entity<TreeState>,
    open_page: Option<SharedString>,
}

impl Render for Outline {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        tree(&self.tree, move |ix, entry, selected, _window, _cx| {
            let (id, view) = (entry.item().id.clone(), view.clone());
            ListItem::new(ix)
                .selected(selected)
                .child(entry.item().label.clone())
                .on_click(move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.open_page = Some(id.clone());
                        cx.notify();
                    });
                })
        })
    }
}
```

### Disabled items

```rust
use isonomic_ui::component::tree::TreeItem;

fn archive() -> TreeItem {
    TreeItem::new("archive", "Archive (read only)")
        .disabled(true)
        .child(TreeItem::new("archive/2019", "2019"))
}
```

### Controlling the tree from code

```rust
use isonomic_ui::component::tree::TreeState;
use isonomic_ui::*;

fn jump_to(state: &Entity<TreeState>, id: &SharedString, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.reveal_item(id, ScrollStrategy::Center, cx);
        let ix = state.index_of(id);
        state.set_selected_index(ix, cx);
    });
    if let Some(entry) = state.read(cx).selected_entry() {
        println!("now on {}", entry.item().label);
    }
}

fn clear(state: &Entity<TreeState>, cx: &mut App) {
    state.update(cx, |state, cx| state.set_selected_item(None, cx));
}
```

## API Reference

### TreeState

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `&mut App` | empty | Creates the state. |
| `items` / `set_items` | `impl Into<Vec<TreeItem>>` | empty | Sets the roots, at build time or later. |
| `selected_index` / `set_selected_index` | `Option<usize>` | none | The selected row, by position among visible rows. |
| `selected_item` / `set_selected_item` | `Option<&TreeItem>` | none | The selected row, by item. |
| `selected_entry` / `entry` | `-> Option<&TreeEntry>` | none | The selected row, or the row at a position. |
| `index_of` | `&SharedString` | none | Position of a visible row by id. |
| `reveal_item` | `(&SharedString, ScrollStrategy)` | none | Opens its ancestors and scrolls to it. |
| `scroll_to_item` | `(usize, ScrollStrategy)` | none | Scrolls a row into view. |
| `focus` | `(&mut Window, &mut App)` | none | Gives the tree keyboard focus. |

### TreeItem

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id, label)` | none | An item; ids must be unique in the tree. |
| `child` / `children` | `TreeItem` / `impl IntoIterator<Item = TreeItem>` | none | Nested items; any make it a folder. |
| `expanded` / `disabled` | `bool` | `false` | Starts open / cannot be picked. |
| `is_folder` / `is_expanded` / `is_disabled` | `-> bool` | none | Reads the item. |
| `id`, `label`, `children` | public fields | none | The item's data. |

### TreeEntry

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `item` | `-> &TreeItem` | none | The item for this row. |
| `depth` | `-> usize` | none | 0 for roots. |
| `is_folder` / `is_expanded` / `is_disabled` | `-> bool` | none | Row facts for drawing. |

### The tree function

`tree(state, render_item)` is the same as `Tree::new(state, render_item)`.

#### The row closure

```text
Fn(usize, &TreeEntry, bool, &mut Window, &mut App) -> ListItem
```

- `usize`: the row's position among the visible rows
- `&TreeEntry`: the item and its depth
- `bool`: whether the row is selected
- returns the `ListItem` to draw; disabled and selected states are applied
  to it for you

## Examples

### Loading a folder when it opens

`TreeState` emits `TreeEvent::Expanded` and `TreeEvent::Collapsed` with the
item's id. Fill a folder the first time it opens.

```rust
use std::collections::HashSet;

use isonomic_ui::component::tree::{TreeEvent, TreeItem, TreeState};
use isonomic_ui::*;

struct LazyFolders {
    tree: Entity<TreeState>,
    loaded: HashSet<SharedString>,
    roots: Vec<TreeItem>,
}

fn fetch(folder: &str) -> Vec<TreeItem> {
    vec![TreeItem::new(format!("{folder}/a.txt"), "a.txt")]
}

impl LazyFolders {
    fn watch(tree: &Entity<TreeState>, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe(tree, |this, tree, event: &TreeEvent, cx| {
            let TreeEvent::Expanded(id) = event else {
                return;
            };
            if !this.loaded.insert(id.clone()) {
                return;
            }
            for root in &mut this.roots {
                if root.id == *id {
                    root.children = fetch(id);
                }
            }
            let roots = this.roots.clone();
            tree.update(cx, |tree, cx| tree.set_items(roots, cx));
        })
    }
}
```

### Search and filter

Filter your items and set the result; matching branches open.

```rust
use isonomic_ui::component::tree::TreeItem;

fn filter(items: &[TreeItem], query: &str) -> Vec<TreeItem> {
    let query = query.to_lowercase();
    items
        .iter()
        .filter_map(|item| {
            let kids = filter(&item.children, &query);
            let hit = item.label.to_lowercase().contains(&query);
            if !hit && kids.is_empty() {
                return None;
            }
            let found = TreeItem::new(item.id.clone(), item.label.clone());
            Some(if kids.is_empty() {
                found
            } else {
                found.children(kids).expanded(true)
            })
        })
        .collect()
}
```

### Several rows ticked

The tree selects one row; keep your own set for ticks and draw a checkbox.

```rust
use std::collections::HashSet;

use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::h_flex;
use isonomic_ui::component::list::ListItem;
use isonomic_ui::component::tree::{TreeState, tree};
use isonomic_ui::*;

struct Ticked {
    tree: Entity<TreeState>,
    ticked: HashSet<SharedString>,
}

impl Render for Ticked {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        tree(&self.tree, move |ix, entry, _selected, _window, cx| {
            let id = entry.item().id.clone();
            let on = view.read(cx).ticked.contains(&id);
            let view = view.clone();
            ListItem::new(ix)
                .child(
                    h_flex()
                        .gap_2()
                        .child(Checkbox::new(("tick", ix)).checked(on))
                        .child(entry.item().label.clone()),
                )
                .on_click(move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        if !this.ticked.remove(&id) {
                            this.ticked.insert(id.clone());
                        }
                        cx.notify();
                    });
                })
        })
    }
}
```

## Keyboard navigation

| Key | Action |
| --- | --- |
| `Up` / `Down` | Previous or next row, wrapping round at the ends |
| `Right` | Opens a closed folder |
| `Left` | Closes an open folder, or moves to the parent |
| `Enter` | Opens or closes a folder |

In right-to-left layouts `Left` and `Right` swap. Bind your own keys to
actions on a parent with a key context, as you would for any view.

### Giving the tree keyboard focus

The selected row is where the arrows start from. Call `focus` to move
keyboard focus into the tree, for example when its panel opens:

```rust
use isonomic_ui::component::tree::TreeState;
use isonomic_ui::*;

fn focus_tree(state: &Entity<TreeState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| state.focus(window, cx));
}
```

## Scroll bounce

`scroll_bounce(true)` lets a long tree stretch past its ends under precise
scrolling, such as a trackpad, and settle back. A notched wheel moves in
steps and never triggers it. It is on by default on macOS, iOS and Android, and
reduced motion turns it off. `context_menu` adds a right-click menu built
per row.

## Overview

A tree that browses and picks one item from a hierarchy, with rows you
draw yourself.

## When to use

- Folders and files: a workspace, a repository, the outputs of a run
- Any hierarchy where one item is picked, such as projects and their
  documents or nested categories
- A side panel beside a viewer, where the selected row decides what shows

## When not to use

- Which agent started which, with status and cost: use the agent run tree
- Rows with many columns or sorting: use the data table
- Showing the path to the current page in a header: use the breadcrumb
- Choices without nesting: use a select or a menu

## Installation

Add the kit to your application. Everything on this page lives in the
`isonomic-ui` crate.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage with your data

Map your records to items; nested records become children.

```rust
use isonomic_ui::component::tree::TreeItem;

struct Category {
    slug: String,
    name: String,
    subs: Vec<Category>,
}

fn to_items(categories: &[Category]) -> Vec<TreeItem> {
    categories
        .iter()
        .map(|c| TreeItem::new(c.slug.clone(), c.name.clone()).children(to_items(&c.subs)))
        .collect()
}
```

## More examples

### A count beside each folder

Put a count at the end of folder rows with `suffix`.

```rust
use isonomic_ui::component::list::ListItem;
use isonomic_ui::component::tree::{TreeState, tree};
use isonomic_ui::*;

fn counted(state: &Entity<TreeState>) -> impl IntoElement {
    tree(state, |ix, entry, _selected, _window, _cx| {
        let count = entry.item().children.len();
        let row = ListItem::new(ix).child(entry.item().label.clone());
        if entry.is_folder() {
            row.suffix(move |_, _| div().text_xs().child(count.to_string()))
        } else {
            row
        }
    })
}
```

## More props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Tree::new` / `tree` | `(&Entity<TreeState>, row closure)` | none | The tree element. |
| `Tree::context_menu` | `Fn(usize, &TreeEntry, PopupMenu, &mut Window, &mut Context<TreeState>) -> PopupMenu` | none | A right-click menu per row. |
| `Tree::scroll_bounce` | `bool` | by platform | Stretch at the ends. |
| `TreeEvent` | `Expanded(id)` / `Collapsed(id)` | none | Emitted when a folder opens or closes. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| click | Selects the row; on a folder it also opens or closes it |
| arrows | Move, open and close as listed above |
| `Enter` | Opens or closes the selected folder |

The tree is not a Tab stop of its own; call `focus` to send keyboard focus
to it.

## Accessibility

- The tree has the tree role and each row the tree item role, named by its
  label, with its selected state and, for folders, whether it is open
- Disabled rows are drawn faded and cannot be picked

## Motion

- Folders open and close at once; the rows below move to their places

## Responsive behavior

- The tree fills its container and scrolls with a scrollbar; give the
  parent a height
- Indent is up to your row closure, so deep levels can be capped

## More responsive behavior

- Colors come from the active theme; in right-to-left layouts the arrow
  keys swap

## Performance

- Only the rows in view are drawn, so large trees stay fast
- Closed folders' children are not drawn at all

## Related

- [Agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs):
  agents and the sub-agents they started, live
- [Breadcrumb](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/breadcrumb.rs):
  the trail from the top level down to the current page
- [Folder tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/folder_tree.rs):
  a ready-made folder and file tree
