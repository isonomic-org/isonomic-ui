# DataTable

A grid for large sets of records that stays fast however many rows it holds:
only the rows and columns on screen are drawn. Columns sort, resize, move and
pin; rows, columns or cells can be selected; cells are drawn by your code.

## Key Features

- **Selection** of rows, columns or single cells
- **Virtual scrolling** through tens of thousands of rows
- **Columns** that resize, reorder and pin to either side
- **Sorting** handed to your data from the header controls
- **Keyboard navigation** in every selection mode
- **Custom cells**, **row context menus** and **incremental loading**
- **Events** for selection, clicks and column changes

## Import

```rust
use isonomic_ui::component::table::{
    Column, ColumnFixed, ColumnSort, DataTable, TableDelegate, TableEvent, TableState,
};
```

## Usage

### Basic table

Write a `TableDelegate` that counts rows and columns, describes each column
and draws each cell. A `TableState` entity wraps it and holds scroll,
selection and widths; `DataTable` draws that state.

```rust
use isonomic_ui::component::table::{Column, DataTable, TableDelegate, TableState};
use isonomic_ui::*;

struct Book {
    title: SharedString,
    author: SharedString,
    year: u16,
}

struct Shelf {
    books: Vec<Book>,
    columns: Vec<Column>,
}

impl Shelf {
    fn new() -> Self {
        Self {
            books: vec![Book {
                title: "Dune".into(),
                author: "Herbert".into(),
                year: 1965,
            }],
            columns: vec![
                Column::new("title", "Title").width(220.).sortable(),
                Column::new("author", "Author").width(160.),
                Column::new("year", "Year").width(80.).text_right(),
            ],
        }
    }
}

impl TableDelegate for Shelf {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.books.len()
    }

    fn column(&self, ix: usize, _cx: &App) -> Column {
        self.columns[ix].clone()
    }

    fn render_td(
        &mut self,
        row: usize,
        col: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let book = &self.books[row];
        match self.columns[col].key.as_ref() {
            "title" => book.title.clone(),
            "author" => book.author.clone(),
            _ => book.year.to_string().into(),
        }
    }
}

struct Library {
    table: Entity<TableState<Shelf>>,
}

impl Library {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let table = cx.new(|cx| TableState::new(Shelf::new(), window, cx));
        Self { table }
    }
}

impl Render for Library {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        DataTable::new(&self.table)
    }
}
```

### Column configuration

`Column` is a builder: start from a key and a heading, then add what the
column needs.

```rust
use isonomic_ui::component::table::{Column, ColumnFixed};
use isonomic_ui::*;

fn columns() -> Vec<Column> {
    vec![
        Column::new("sku", "SKU")
            .width(90.)
            .fixed(ColumnFixed::Left),
        Column::new("name", "Product")
            .width(200.)
            .sortable()
            .ascending(),
        Column::new("stock", "In stock").text_right().sortable(),
        Column::new("updated", "Updated").descending(),
        Column::new("notes", "Notes").width(240.).paddings(px(10.)),
        Column::new("state", "State").width(110.).resizable(false),
        Column::new("menu", "")
            .width(48.)
            .fixed_right()
            .movable(false),
    ]
}
```

`fixed` pins a column while the rest scroll sideways; left-pinned columns
come first and right-pinned ones last. `ascending` and `descending` choose
the direction of the first press on a sortable header.

### Virtual scrolling for large datasets

Nothing has to be switched on: `render_td` is only asked for cells in view.
The delegate's `visible_rows_changed` reports which rows are on screen, for
example to fetch details for those alone; keep it quick, it runs on scroll.

### Sorting

A press on a sortable header calls the delegate's `perform_sort` with the
column index and the new direction. Reorder your rows there.
`ColumnSort::Default` means sorting was turned off, so put back the natural
order.

```rust
use isonomic_ui::component::table::ColumnSort;
use isonomic_ui::*;

struct Runner {
    id: u32,
    name: SharedString,
    minutes: u32,
}

// Called from `TableDelegate::perform_sort`.
fn sort_runners(runners: &mut [Runner], col_ix: usize, sort: ColumnSort) {
    match (col_ix, sort) {
        (_, ColumnSort::Default) => runners.sort_by_key(|r| r.id),
        (0, ColumnSort::Ascending) => runners.sort_by(|a, b| a.name.cmp(&b.name)),
        (0, ColumnSort::Descending) => runners.sort_by(|a, b| b.name.cmp(&a.name)),
        (_, ColumnSort::Ascending) => runners.sort_by_key(|r| r.minutes),
        (_, ColumnSort::Descending) => runners.sort_by_key(|r| std::cmp::Reverse(r.minutes)),
    }
}
```

### Context menu

The delegate's `context_menu` receives the row index and a `PopupMenu` to
fill for a right-click on that row. Items dispatch actions, which the view
handles like any other.

```rust
use isonomic_ui::component::menu::PopupMenu;
use isonomic_ui::*;

actions!(invoices, [OpenInvoice, SendReminder, ArchiveInvoice]);

// Returned from `TableDelegate::context_menu`.
fn invoice_menu(menu: PopupMenu, number: &str) -> PopupMenu {
    menu.menu(format!("Open {number}"), Box::new(OpenInvoice))
        .menu("Send a reminder", Box::new(SendReminder))
        .separator()
        .menu("Archive", Box::new(ArchiveInvoice))
}
```

### Cell rendering

`render_td` may return any element, so a cell can hold a colored status or
buttons. Colors come from the theme.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::{ActiveTheme as _, IconName, h_flex};
use isonomic_ui::*;

fn status_cell(online: bool, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let (fg, bg, label) = match online {
        true => (theme.green, theme.green_light, "Online"),
        false => (theme.red, theme.red_light, "Away"),
    };
    div()
        .px_2()
        .rounded(px(4.))
        .bg(bg)
        .text_color(fg)
        .child(label)
}

fn actions_cell(row_ix: usize) -> impl IntoElement {
    h_flex()
        .gap_1()
        .child(Button::new(("notify", row_ix)).ghost().icon(IconName::Bell))
        .child(
            Button::new(("remove", row_ix))
                .ghost()
                .icon(IconName::Delete),
        )
}
```

When cells of one column return different element types, end each arm with
`.into_any_element()` and return `AnyElement` from `render_td`.

### Accessibility

A screen reader cannot read what `render_td` draws. Return each cell's text
from the delegate's `cell_label` and the reader announces it:

```rust
use isonomic_ui::*;

// The body of `TableDelegate::cell_label(&self, row_ix, col_ix, cx)`.
fn city_label(rows: &[[SharedString; 2]], row_ix: usize, col_ix: usize) -> Option<SharedString> {
    rows.get(row_ix)?.get(col_ix).cloned()
}
```

A row is announced as its labels joined by commas, such as "Lisbon,
Portugal"; implement `row_label` to name rows differently.

### Selection modes

Choose what a click selects when building the state: rows by default,
columns with `col_selectable(true)` and `row_selectable(false)`, or cells; with cells selectable, rows stay selectable through the row
selector column on the left.

```rust
use isonomic_ui::component::table::{TableDelegate, TableState};
use isonomic_ui::*;

fn by_cell<D: TableDelegate>(d: D, window: &mut Window, cx: &mut App) -> Entity<TableState<D>> {
    cx.new(|cx| TableState::new(d, window, cx).cell_selectable(true))
}
```

### Modified clicks

A Cmd (Ctrl on Windows and Linux) or Shift click on a row selects it like a
plain click. If the delegate tracks several selected rows and answers those
clicks itself, build the state with `select_on_modifier_click(false)`.

### Saving and restoring the selection

The table holds a single selection, which is empty or one row, one column
or one cell.
`selection()` hands it back as one `TableSelection`, and `set_selection()`
puts one in place, so saving and restoring a selection takes one call each.

```rust
use isonomic_ui::component::table::{TableDelegate, TableSelection, TableState};
use isonomic_ui::*;

fn describe<D: TableDelegate>(table: &Entity<TableState<D>>, cx: &App) -> String {
    match table.read(cx).selection() {
        TableSelection::None => "nothing selected".into(),
        TableSelection::Row(row) => format!("row {row}"),
        TableSelection::Column(col) => format!("column {col}"),
        TableSelection::Cell(row, col) => format!("cell {row}:{col}"),
    }
}
```

Each of `selected_row()`, `selected_cell()` and `selected_col()` reports
only a selection of the matching kind: a selected cell does not show up in `selected_row()`, so
take the row of a selected cell from `selected_cell()`. The keyboard keeps
its place across modes: after a column was selected, Down carries on from
the row selected before.

### Column resizing and moving

`col_resizable(true)` and `col_movable(true)` on the state let the reader
drag widths and order; its events tell you what to remember:

```rust
use isonomic_ui::component::table::{TableDelegate, TableEvent, TableState};
use isonomic_ui::*;

struct Prefs {
    widths: Vec<Pixels>,
}

fn on_table_event<D: TableDelegate>(
    prefs: &mut Prefs,
    _table: &Entity<TableState<D>>,
    event: &TableEvent,
) {
    match event {
        TableEvent::ColumnWidthsChanged(widths) => prefs.widths = widths.clone(),
        TableEvent::MoveColumn(from, to) => println!("column {from} moved to {to}"),
        _ => {}
    }
}
```

A column only moves on screen if the delegate moves it too: implement
`move_column` to reorder your own column list.

#### Fitting a column to its content

Double-clicking a resize handle widens or narrows the column to suit its
longest content. The
delegate measures in `fit_column`; the table adds padding, clamps to
`min_width` and `max_width`, and emits `ColumnWidthsChanged`. `None`, the
default, changes nothing. A sortable header also holds the sort icon, 0.75rem
plus 2 px padding each side.

```rust
use isonomic_ui::*;

// The body of `TableDelegate::fit_column`.
fn widest(texts: &[SharedString], window: &mut Window) -> Option<Pixels> {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    texts
        .iter()
        .map(|text| {
            let run = style.to_run(text.len());
            window
                .text_system()
                .shape_line(text.clone(), font_size, &[run], None)
                .width
        })
        .max()
}
```

To fit a column programmatically call `TableState::fit_col`;
`TableState::col_width` reports the width a column is drawn at.

### Incremental loading

While the delegate's `has_more` is `true`, nearing the end (within
`load_more_threshold` rows, 20 by default) calls `load_more`. It repeats, so
guard it with a flag and report the flag from `loading`.

```rust
use std::time::Duration;

use isonomic_ui::component::table::{TableDelegate, TableState};
use isonomic_ui::*;

trait Feed: TableDelegate {
    fn append(&mut self, page: Vec<SharedString>);
}

// Called from `TableDelegate::load_more`, after setting the loading flag.
fn fetch_page<D: Feed>(cx: &mut Context<TableState<D>>) -> Task<()> {
    cx.spawn(async move |table, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(400))
            .await;
        let page = (0..100).map(|n| format!("Item {n}").into()).collect();
        let _ = table.update(cx, |table, cx| {
            table.delegate_mut().append(page);
            cx.notify();
        });
    })
}
```

### Table styling

`DataTable` takes the shared sizes through `Sizable`: `small()` and
`large()` for the usual densities, or a pixel size for an exact row height.
`header_row_height` sets every header row apart from the body.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::scroll::ScrollbarMode;
use isonomic_ui::component::table::{DataTable, TableDelegate, TableState};
use isonomic_ui::*;

fn styled<D: TableDelegate>(state: &Entity<TableState<D>>) -> impl IntoElement {
    DataTable::new(state)
        .with_size(px(30.))
        .header_row_height(px(40.))
        .stripe(true)
        .bordered(true)
        .fixed_cols_border(true)
        .scrollbar_visible(true, true)
        .scrollbar_mode(ScrollbarMode::Always)
}
```

`render_th` draws a header cell; `group_headers` adds spanning rows above.

## Examples

### Filtering

Keep every record in the delegate along with the indices that pass the
filter. `rows_count` returns the number of passing rows and `render_td`
looks records up through them. After changing the filter, call `refresh` on
the state.

```rust
use isonomic_ui::*;

struct Order {
    id: u32,
    warehouse: SharedString,
}

struct Orders {
    all: Vec<Order>,
    shown: Vec<usize>,
}

impl Orders {
    fn only_warehouse(&mut self, name: &str) {
        self.shown = (0..self.all.len())
            .filter(|&ix| self.all[ix].warehouse == name)
            .collect();
    }

    fn row(&self, row_ix: usize) -> &Order {
        &self.all[self.shown[row_ix]]
    }
}
```

Write edits back by record id, never by the visible row index, since a
record's index changes whenever the filter or the sort does.

### Market prices

Signed changes take the theme's green or red.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;

fn move_cell(move_pct: f64, cx: &App) -> impl IntoElement {
    let tone = if move_pct >= 0.0 {
        cx.theme().green
    } else {
        cx.theme().red
    };
    div().text_color(tone).child(format!("{move_pct:+.2}%"))
}
```

### Directory of people

A fixed avatar column, a pinned name and an unselectable actions column.

```rust
use isonomic_ui::component::table::Column;
use isonomic_ui::*;

fn directory_columns() -> Vec<Column> {
    vec![
        Column::new("photo", "").width(44.).movable(false),
        Column::new("name", "Name").sortable().fixed_left(),
        Column::new("team", "Team").width(140.).sortable(),
        Column::new("actions", "").width(90.).selectable(false),
    ]
}
```

### Cell selection

With cell selection on, the cell events report presses and double-clicks.

```rust
use isonomic_ui::component::table::{TableDelegate, TableEvent, TableState};
use isonomic_ui::*;

struct Sheet<D: TableDelegate> {
    table: Entity<TableState<D>>,
    editing: Option<(usize, usize)>,
    _events: Subscription,
}

impl<D: TableDelegate> Sheet<D> {
    fn new(delegate: D, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let table = cx.new(|cx| TableState::new(delegate, window, cx).cell_selectable(true));
        let _events = cx.subscribe_in(&table, window, |this, _table, event, _window, cx| {
            match event {
                TableEvent::DoubleClickedCell(row, col) => this.editing = Some((*row, *col)),
                TableEvent::ClearSelection => this.editing = None,
                _ => {}
            }
            cx.notify();
        });
        Self {
            table,
            editing: None,
            _events,
        }
    }
}
```

#### What cell selection adds

- **Click** selects a cell, and the selected cell is outlined
- **A row selector column** at the left picks whole rows
- **Arrow keys** move from cell to cell
- **Double-click** and **right-click** report the cell, for editing or a menu

#### Selecting cells from code

```rust
use isonomic_ui::component::table::{TableDelegate, TableState};
use isonomic_ui::*;

fn jump_to_total<D: TableDelegate>(table: &Entity<TableState<D>>, cx: &mut App) {
    table.update(cx, |table, cx| table.set_selected_cell(12, 4, cx));
}
```

`selected_cell()` reads the cell back (it is `None` when the selection is a
row or column), and `clear_selection(cx)` selects nothing.

#### Columns that cannot be selected

`selectable(false)` keeps a column of buttons out of selection.

```rust
use isonomic_ui::component::table::Column;
use isonomic_ui::*;

fn tools_column() -> Column {
    Column::new("tools", "Tools").selectable(false)
}
```

#### Drawing the selected cell differently

In `render_td`, `cx.entity().read(cx).selected_cell()` names the selected
cell, so it can be drawn another way, such as an input while editing.

## Keyboard Shortcuts

### Row selection mode (default)

- `Up` / `Down`: previous or next row
- `Left` / `Right`: previous or next column
- `Home`: the first row
- `End`: the last row
- `PageUp` / `PageDown`: a page at a time
- `Escape`: clear the selection

The whole table is a single tab stop: Tab and Shift+Tab move focus on to the
next or previous control in either mode.

### Cell selection mode

- `Up` / `Down`: the cell above or below, in the same column
- `Left` / `Right`: the cell to the left or right, in the same row
- `Home`: the first cell of the row
- `End`: the last cell of the row
- `PageUp` / `PageDown`: a page up or down the column
- `Escape`: clear the selection

## API Reference

### Core types

- [`DataTable`]: the element that draws a table state
- [`TableState`]: the entity holding the delegate, scroll, selection and widths
- [`TableDelegate`]: the trait your data source implements
- [`Column`]: one column's settings
- `TableEvent`: selection, click and column events
- `TableSelection`: an enum of `None`, `Row`, `Column` and `Cell`

### Column types

- `ColumnSort`: `Default`, `Ascending` or `Descending`
- `ColumnFixed`: `Left` or `Right`

### Methods

#### TableState

- `new(delegate, window, cx)`: make the state around a delegate
- `row_selectable`, `col_selectable`, `cell_selectable`: what a click selects
- `col_resizable`, `col_movable`, `sortable`: column features
- `loop_selection`, `row_header`, `select_on_modifier_click`: keyboard
  wrapping, the row selector column, and modified clicks
- `selection()` / `set_selection(selection, cx)`: the selection as one value
- `selected_row()`, `selected_col()`, `selected_cell()` and their `set_`
  forms; `clear_selection(cx)`
- `scroll_to_row`, `scroll_to_col`, `visible_range()`: scrolling
- `col_width(col_ix)`, `fit_col(col_ix, window, cx)`: column widths
- `delegate()`, `delegate_mut()`, `refresh(cx)`: reach the delegate and
  reread it

#### Column

- `new(key, name)`, `width`, `min_width`, `max_width`
- `sortable()`, `ascending()`, `descending()`
- `text_right()`, `text_center()`, `paddings(edges)`, `p_0()`
- `fixed(ColumnFixed)`, `fixed_left()`, `fixed_right()`: left-pinned columns
  come first, right-pinned ones last
- `resizable(bool)`, `movable(bool)`, `selectable(bool)`

### Events

- `SelectRow(row)`, `DoubleClickedRow(row)`, `RightClickedRow(Option<row>)`
- `SelectColumn(col)`, `MoveColumn(from, to)`, `ColumnWidthsChanged(widths)`
- `SelectCell(row, col)`, `DoubleClickedCell(row, col)`,
  `RightClickedCell(row, col)`
- `ClearSelection`

## Scroll bounce

```rust
use isonomic_ui::component::table::{DataTable, TableDelegate, TableState};
use isonomic_ui::*;

fn springy<D: TableDelegate>(state: &Entity<TableState<D>>) -> impl IntoElement {
    DataTable::new(state).scroll_bounce(true)
}
```

With `scroll_bounce(true)`, rows taller than the table stretch a little past
their ends under precise scrolling, such as a trackpad, and spring back.
Line-by-line mouse wheels never bounce, and a wheel turn cancels a spring in
progress. The headers and scrollbars stay put, and a table whose rows fit
does not bounce. macOS, iOS and Android enable it by default, other
platforms do not; reduced motion turns the stretch off.
