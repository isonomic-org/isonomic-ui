# Accordion

A stack of titled sections where each title opens or closes the content
below it. Every section is a collapsible panel that slides open with a
measured height animation, so the content grows into place instead of
appearing at once.

## Import

```rust
use isonomic_ui::component::accordion::{Accordion, AccordionItem};
```

## Usage

### Basic accordion

Give the accordion an id, then add one item per section. The closure gets a
fresh `AccordionItem` to fill with a title and its content.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn basic() -> impl IntoElement {
    Accordion::new("faq")
        .item(|item| item.title("Shipping").child("Orders leave the warehouse within two days."))
        .item(|item| item.title("Returns").child("Send anything back within thirty days."))
        .item(|item| item.title("Warranty").child("Every device is covered for a year."))
}
```

### Several sections open at once

Out of the box, opening one section closes the one that was open. Pass
`true` to `multiple` to let readers keep as many open as they like:

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn several_open() -> impl IntoElement {
    Accordion::new("steps")
        .multiple(true)
        .item(|item| item.title("Plan").child("Outline the change."))
        .item(|item| item.title("Build").child("Write and test it."))
}
```

### Keeping one section open

With `collapsible(false)` a one-at-a-time accordion always shows exactly one
open section: pressing the open title does nothing, and opening another
swaps them.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn always_one_open() -> impl IntoElement {
    Accordion::new("plans")
        .collapsible(false)
        .item(|item| item.title("Monthly").open(true).child("Billed every month."))
        .item(|item| item.title("Yearly").child("Billed once a year."))
}
```

### Borders

Sections are outlined by default. Turn the outline off with `bordered(false)`
for an accordion that sits inside a card of its own.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn borderless() -> impl IntoElement {
    Accordion::new("plain")
        .bordered(false)
        .item(|item| item.title("Details").child("Nothing to frame here."))
}
```

### Sizes

The accordion takes the kit's shared sizes through the `Sizable` trait.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn compact() -> impl IntoElement {
    Accordion::new("compact")
        .small()
        .item(|item| item.title("Compact section").child("Tighter padding."))
}

fn roomy() -> impl IntoElement {
    Accordion::new("roomy")
        .large()
        .item(|item| item.title("Roomy section").child("More space around the title."))
}
```

### Reacting to a toggle

`on_toggle_click` runs whenever a title is pressed. It receives the indices
of the sections that are open after the press.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn with_listener() -> impl IntoElement {
    Accordion::new("tracked")
        .on_toggle_click(|open: &[usize], _window, _cx| {
            println!("open sections: {open:?}");
        })
        .item(|item| item.title("First").child("One"))
        .item(|item| item.title("Second").child("Two"))
}
```

### Disabled

A disabled accordion keeps its sections as they are and ignores presses. A
single item can be disabled on its own too.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn disabled() -> impl IntoElement {
    Accordion::new("locked")
        .disabled(true)
        .item(|item| item.title("Read only").child("This cannot be opened."))
}

fn one_disabled_item() -> impl IntoElement {
    Accordion::new("mixed")
        .item(|item| item.title("Available").child("Open me."))
        .item(|item| item.title("Coming soon").disabled(true).child("Not yet."))
}
```

## API Reference

- [`Accordion`]: the group. It owns the sections, the open state and the
  toggle callback.
- [`AccordionItem`]: one section, with its title, optional icon and content.

### Sizing

Both types implement `Sizable`:

- `xsmall()`: the smallest size
- `small()`: a compact size
- `medium()`: the default
- `large()`: a roomier size

[`Accordion`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/accordion.rs
[`AccordionItem`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/accordion.rs

## Examples

### Titles with an icon

`icon` puts an icon before the title. When the title is a whole element
rather than text, give the item an `accessibility_label` so screen readers
announce it by name.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::component::{Icon, IconName, Sizable as _, h_flex};
use isonomic_ui::*;

fn with_icons() -> impl IntoElement {
    Accordion::new("settings")
        .item(|item| {
            item.icon(IconName::Settings)
                .title("Settings")
                .child("Preferences live here.")
        })
        .item(|item| {
            let heading = h_flex()
                .gap_1()
                .child(Icon::new(IconName::Bell).small())
                .child("Notifications");
            item.title(heading)
            .accessibility_label("Notifications")
            .child("Choose what reaches you.")
        })
}
```

### Accordions inside accordions

A section's content can be any element, including another accordion with an
id of its own.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::*;

fn nested() -> impl IntoElement {
    let chapters = Accordion::new("chapters")
        .item(|chapter| chapter.title("Chapter one").child("First"))
        .item(|chapter| chapter.title("Chapter two").child("Second"));
    Accordion::new("book").item(|part| part.title("Part one").child(chapters))
}
```

## Overview

Accordions and single collapsible sections, both opening with a smooth
height animation. Two forms ship in the kit: the grouped `Accordion` and the
standalone `Collapsible`.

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

Build the sections from your own records, and use a `Collapsible` when only
one section is needed, such as a folded block of reasoning.

```rust
use isonomic_ui::component::accordion::Accordion;
use isonomic_ui::component::collapsible::Collapsible;
use isonomic_ui::*;

struct Step {
    title: SharedString,
    output: SharedString,
}

fn steps(steps: &[Step]) -> impl IntoElement {
    steps
        .iter()
        .fold(Accordion::new("run").multiple(true), |accordion, step| {
            let (title, output) = (step.title.clone(), step.output.clone());
            accordion.item(move |item| item.title(title).child(output))
        })
}

fn reasoning(open: bool, text: SharedString) -> impl IntoElement {
    Collapsible::new()
        .motion_id("reasoning")
        .open(open)
        .header(|_progress, _window, _cx| div().child("Thought for 6 s"))
        .content(text)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Accordion::item` | `FnOnce(AccordionItem) -> AccordionItem` | none | Adds the next section; call once per section, in order. |
| `Accordion::multiple` | `bool` | `false` | `false` keeps at most one section open. |
| `Accordion::collapsible` | `bool` | `true` | `false` keeps one section open at all times. |
| `Accordion::on_toggle_click` | `Fn(&[usize], &mut Window, &mut App)` | none | Called with the indices of the open sections after a press. |
| `AccordionItem::open` | `bool` | `false` | Whether the section starts open. |
| `AccordionItem::title` / `icon` | element / `Icon` | none | The header row: a title and an optional leading icon. |
| `AccordionItem::disabled` | `bool` | `false` | Ignores presses on this section. |
| `Collapsible::open` | `bool` | `false` | Open state of a single section. |
| `Collapsible::header` / `content` | element | none | The row that toggles and the content it reveals. |
