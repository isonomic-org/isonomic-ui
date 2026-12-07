# Table

A plain table built from parts: a header, a body, an optional footer and
caption, and rows of cells. It holds no state and draws every row it is
given, which suits short lists such as a few invoices or a settings
summary. For long or interactive data use [`DataTable`] instead, which
scrolls virtually and lets people sort, resize and select.

[`DataTable`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/table/data_table.rs

## Import

```rust
use isonomic_ui::component::table::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};
```

## Usage

### Basic Table

Put header cells (`TableHead`) in a row inside `TableHeader`, data cells
(`TableCell`) in rows inside `TableBody`, and add a `TableCaption` if the
table needs a visible description.

```rust
use isonomic_ui::component::table::{
    Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow,
};
use isonomic_ui::*;

fn members() -> impl IntoElement {
    let people = [
        ("Rana", "Design", "4"),
        ("Tomás", "Support", "11"),
        ("Ivo", "Finance", "2"),
    ];
    Table::new()
        .accessibility_label("Team members")
        .child(
            TableHeader::new().child(
                TableRow::new()
                    .child(TableHead::new().child("Person"))
                    .child(TableHead::new().child("Team"))
                    .child(TableHead::new().text_right().child("Open tickets")),
            ),
        )
        .child(TableBody::new().children(people.map(|(name, team, open)| {
            TableRow::new()
                .child(TableCell::new().child(name))
                .child(TableCell::new().child(team))
                .child(TableCell::new().text_right().child(open))
        })))
        .child(TableCaption::new().child("Who is on call this week."))
}
```

### With Footer

`TableFooter` closes the table with its own background, which is the place
for totals. A cell can stretch over several columns with `col_span`.

```rust
use isonomic_ui::component::table::{
    Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};
use isonomic_ui::*;

fn expenses() -> impl IntoElement {
    Table::new()
        .child(
            TableHeader::new().child(
                TableRow::new()
                    .child(TableHead::new().child("Item"))
                    .child(TableHead::new().child("Category"))
                    .child(TableHead::new().text_right().child("Cost")),
            ),
        )
        .child(
            TableBody::new()
                .child(
                    TableRow::new()
                        .child(TableCell::new().child("Train ticket"))
                        .child(TableCell::new().child("Travel"))
                        .child(TableCell::new().text_right().child("€84.00")),
                )
                .child(
                    TableRow::new()
                        .child(TableCell::new().child("Hotel"))
                        .child(TableCell::new().child("Lodging"))
                        .child(TableCell::new().text_right().child("€310.00")),
                ),
        )
        .child(
            TableFooter::new().child(
                TableRow::new()
                    .child(TableCell::new().col_span(2).child("Total"))
                    .child(TableCell::new().text_right().child("€394.00")),
            ),
        )
}
```

### Column Widths

A head or cell shares the free width with its neighbours unless it is given
a width with `w`. Give the head and the cells of one column the same
width so they line up.

```rust
use isonomic_ui::component::table::{TableHead, TableRow};
use isonomic_ui::*;

fn header_row() -> TableRow {
    TableRow::new()
        .child(TableHead::new().w(px(64.)).child("#"))
        .child(TableHead::new().child("Title"))
        .child(TableHead::new().w(px(140.)).child("Updated"))
}
```

### Text Alignment

Content starts at the leading edge. `text_center` and `text_right` move it,
which is what figures and status columns usually want.

```rust
use isonomic_ui::component::table::{TableCell, TableHead};

fn centred_head() -> TableHead {
    TableHead::new().text_center()
}

fn figure() -> TableCell {
    TableCell::new().text_right()
}
```

### With a Border (via Styled)

Every part implements `Styled`. The table itself draws no outline, so add
one, with rounded corners from the theme, when it stands on its own.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::table::{Table, TableBody, TableCell, TableRow};
use isonomic_ui::*;

fn framed(cx: &App) -> impl IntoElement {
    Table::new()
        .border_1()
        .border_color(cx.theme().border)
        .rounded(cx.theme().radius)
        .child(TableBody::new().child(TableRow::new().child(TableCell::new().child("Ready"))))
}
```

### Custom Styling

Any GPUI style works on rows and cells. Striped rows and a hover colour come
from the theme's table colours.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::table::{TableCell, TableRow};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn striped_row(ix: usize, label: &'static str, cx: &App) -> TableRow {
    let hover = cx.theme().table_hover;
    TableRow::new()
        .when(ix % 2 == 1, |row| row.bg(cx.theme().table_even))
        .hover(move |style| style.bg(hover))
        .child(TableCell::new().px_6().child(label))
}
```

## Sub-components

| Component | Description |
| --- | --- |
| `Table` | The outer container, with the table background. |
| `TableHeader` | Holds the heading rows, in the head colours and a heavier weight. |
| `TableBody` | Holds the data rows. |
| `TableFooter` | Holds summary rows, in the foot colours. |
| `TableRow` | One horizontal row of heads or cells, with a line under it. |
| `TableHead` | A heading cell, with alignment, width and span. |
| `TableCell` | A data cell, with alignment, width and span. |
| `TableCaption` | A line of descriptive text under the table. |

## API Reference

### Table

- `new()`: an empty table.
- `child(part)` / `children(parts)`: add a header, body, footer or caption.
- `accessibility_label(label)`: the name screen readers announce; the
  caption is not used for it.
- Implements `Styled` and `Sizable`; the size passes down to every part.

### TableHead / TableCell

- `new()`: an empty cell.
- `w(width)`: a fixed width; otherwise the cell takes a share of the free
  width.
- `col_span(n)`: stretch over `n` columns.
- `text_center()` / `text_right()`: align the content.
- Implements `Styled`, `ParentElement` and `Sizable`.

### TableHeader / TableBody / TableFooter / TableRow / TableCaption

- `new()`: an empty part.
- `TableRow::hover(f)`: a style for the row while the pointer is on it.
- `TableRow::id(id)`: a lasting identity for a row in a list that can
  reorder; without it a row is known by its position.
- Implements `Styled` and `Sizable`; the caption also takes children.

Source: [`table.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/table/table.rs)

## Table vs DataTable

| Feature | Table | DataTable |
| --- | --- | --- |
| Virtual scrolling | No | Yes |
| Sorting by column | No | Yes |
| Resizing columns | No | Yes |
| Moving columns | No | Yes |
| Selecting cells | No | Yes |
| Selecting rows | No | Yes |
| Loading more on scroll | No | Yes |
| Keyboard navigation | No | Yes |
| State | None | `TableState` |
| Suited to | A few fixed rows | Large data people work with |
