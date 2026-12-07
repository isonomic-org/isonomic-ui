# DescriptionList

Pairs of labels and values set out in a tidy grid. The list can put each
label beside its value or above it, spread items over several columns, draw
borders between cells and follow the kit's sizes. It suits details pages,
specifications, account records and summaries of any kind.

## Import

```rust
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList, DescriptionText};
```

## Usage

### Basic description list

`item` takes a label, a value and how many columns the pair covers.

```rust
use isonomic_ui::component::description_list::DescriptionList;
use isonomic_ui::*;

fn invoice() -> impl IntoElement {
    DescriptionList::new()
        .item("Invoice", "INV-2041", 1)
        .item("Issued", "3 December 2026", 1)
        .item("Due", "2 January 2027", 1)
}
```

### Building items one by one

`DescriptionItem` builds the same pair step by step, which reads well when the
items come from a list.

```rust
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::*;

fn shipment() -> impl IntoElement {
    DescriptionList::new().children([
        DescriptionItem::new("Carrier").value("North Freight"),
        DescriptionItem::new("Tracking").value("NF-88310-27"),
        DescriptionItem::new("Weight").value("4.2 kg"),
    ])
}
```

### Layouts

The horizontal layout, the default, puts the label to the left of its value.
The vertical layout stacks the label over the value.

```rust
use isonomic_ui::component::description_list::DescriptionList;
use isonomic_ui::*;

fn side_by_side() -> impl IntoElement {
    DescriptionList::horizontal()
        .item("Region", "Europe West", 1)
        .item("Endpoint", "eu-west.api.example.com", 1)
}

fn stacked() -> impl IntoElement {
    DescriptionList::vertical()
        .item("Workspace", "Field survey", 1)
        .item("Purpose", "Notes and photos gathered on site visits", 1)
}
```

### Columns and spans

`columns` sets how many cells share a row (three unless you change it, from
one to ten). `span` lets one item stretch over several of them; an item that
does not fit moves to the next row.

```rust
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::*;

fn listing() -> impl IntoElement {
    DescriptionList::new().columns(3).children([
        DescriptionItem::new("Bedrooms").value("2"),
        DescriptionItem::new("Floor").value("4th"),
        DescriptionItem::new("Area").value("74 m²"),
        DescriptionItem::new("Summary")
            .value("Bright corner flat with a balcony over the park")
            .span(3),
        DescriptionItem::new("Address")
            .value("12 Linden Row, Apartment 4B")
            .span(2),
        DescriptionItem::new("Rent").value("1,450 a month"),
    ])
}
```

### Separators

`separator` draws a full width rule, handy for splitting the list into
groups.

```rust
use isonomic_ui::component::description_list::DescriptionList;
use isonomic_ui::*;

fn grouped() -> impl IntoElement {
    DescriptionList::new()
        .item("Plan", "Team", 1)
        .item("Seats", "12", 1)
        .separator()
        .item("Billing contact", "accounts@example.com", 1)
        .item("Renews", "1 March 2027", 1)
}
```

### Sizes

The list takes the kit's shared sizes through the `Sizable` trait; medium is
the default.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::description_list::DescriptionList;
use isonomic_ui::*;

fn roomy() -> impl IntoElement {
    DescriptionList::new()
        .large()
        .item("Status", "Ready to ship", 1)
}

fn standard() -> impl IntoElement {
    DescriptionList::new().item("Status", "Ready to ship", 1)
}

fn compact() -> impl IntoElement {
    DescriptionList::new()
        .small()
        .item("Status", "Ready to ship", 1)
}
```

### Without borders

Borders are on by default. `bordered(false)` gives a lighter list for use
inside a card or panel that already has an outline.

```rust
use isonomic_ui::component::description_list::DescriptionList;
use isonomic_ui::*;

fn plain() -> impl IntoElement {
    DescriptionList::new()
        .bordered(false)
        .item("Owner", "Platform team", 1)
        .item("On call", "Priya Shah", 1)
}
```

### Label width

In the horizontal layout every label column is 120 pixels wide unless you set
`label_width`.

```rust
use isonomic_ui::component::description_list::DescriptionList;
use isonomic_ui::*;

fn wide_labels() -> impl IntoElement {
    DescriptionList::horizontal()
        .label_width(px(180.))
        .item("Maximum upload size", "2 GB", 1)
        .item(
            "Retention",
            "Files are kept for ninety days after deletion",
            1,
        )
}
```

### Rich values

A label or a value can be any element, turned into an `AnyElement`, or a
`Text`, for example rendered Markdown.

```rust
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

fn with_markdown() -> impl IntoElement {
    DescriptionList::new().columns(2).children([
        DescriptionItem::new("Release").value("4.1"),
        DescriptionItem::new("Highlights")
            .value(markdown("Faster sync and a **new** export dialog.").into_any_element()),
    ])
}
```

### Mixing it all

Columns, spans, separators and a custom label width combine freely.

```rust
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::*;

fn service() -> impl IntoElement {
    DescriptionList::new()
        .columns(3)
        .label_width(px(140.))
        .children([
            DescriptionItem::new("Service").value("search-api"),
            DescriptionItem::new("Owner").value("Discovery"),
            DescriptionItem::new("Tier").value("Critical"),
            DescriptionItem::Separator,
            DescriptionItem::new("About")
                .value("Answers queries for the storefront and the mobile apps")
                .span(3),
            DescriptionItem::new("Runbook")
                .value("Search outages and how to recover")
                .span(2),
            DescriptionItem::new("Uptime").value("99.97%"),
        ])
}
```

## Examples

### Customer profile

```rust
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::*;

fn customer() -> impl IntoElement {
    DescriptionList::new().columns(2).bordered(true).children([
        DescriptionItem::new("Name").value("Amara Osei"),
        DescriptionItem::new("Company").value("Osei Ceramics"),
        DescriptionItem::new("Email").value("amara@example.com"),
        DescriptionItem::new("Customer since").value("April 2023"),
        DescriptionItem::Separator,
        DescriptionItem::new("Notes")
            .value("Prefers delivery on weekdays before noon; order volume peaks in spring.")
            .span(2),
    ])
}
```

### Device details

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::*;

fn device() -> impl IntoElement {
    DescriptionList::vertical()
        .small()
        .bordered(false)
        .children([
            DescriptionItem::new("Hostname").value("build-runner-07"),
            DescriptionItem::new("Kernel").value("6.8.0"),
            DescriptionItem::new("Cores").value("32"),
            DescriptionItem::new("Memory").value("128 GB"),
            DescriptionItem::new("Disk").value("2 TB NVMe"),
        ])
}
```

### Product sheet

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::*;

fn bicycle() -> impl IntoElement {
    DescriptionList::new().columns(3).large().children([
        DescriptionItem::new("Model").value("Trail 500"),
        DescriptionItem::new("Frame").value("Aluminium"),
        DescriptionItem::new("Wheels").value("29 inch"),
        DescriptionItem::new("Gearing")
            .value("1 x 12 speed")
            .span(2),
        DescriptionItem::new("Price").value("1,290"),
        DescriptionItem::Separator,
        DescriptionItem::new("In the box")
            .value("Pedals, a multi-tool and a quick start guide")
            .span(3),
    ])
}
```

### Preferences summary

```rust
use isonomic_ui::component::description_list::{DescriptionItem, DescriptionList};
use isonomic_ui::*;

fn preferences() -> impl IntoElement {
    DescriptionList::horizontal()
        .label_width(px(160.))
        .bordered(false)
        .children([
            DescriptionItem::new("Appearance").value("Follow the system"),
            DescriptionItem::new("Editor font").value("13 pt"),
            DescriptionItem::new("Spell check").value("On"),
            DescriptionItem::new("Sync").value("Every 15 minutes"),
            DescriptionItem::new("Region").value("United Kingdom"),
        ])
}
```

## Design Guidelines

- Reach for the horizontal layout when labels and values are both short
- Switch to the vertical layout when values run long or hold rich content
- Three or four columns at most keep a row easy to scan
- Group related pairs and set the groups apart with separators
- Short, plain labels read faster than long ones
- Pick one size per screen so spacing stays even
- Drop the borders when the list already sits inside a framed container
