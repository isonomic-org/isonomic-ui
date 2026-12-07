# Combobox

A dropdown with an optional search box for picking one value, or several,
from a list. The trigger can be redrawn entirely, rows can render any
element, and a footer slot holds an action such as "Add new".

## Select vs Combobox

| Feature | Select | Combobox |
| --- | --- | --- |
| Search box | optional | optional |
| Several values at once | no | yes, with `multiple(true)` |
| Your own trigger | no | yes, with `render_trigger` |
| Your own rows | no | yes, through `SearchableListItem::render` |
| Footer action | no | yes, with `footer` |

Reach for `Select` when one value from a short list is enough. Reach for
`Combobox` when people pick several values, or when the trigger or rows
need a look of their own.

## Import

```rust
use isonomic_ui::component::combobox::{
    Combobox, ComboboxEvent, ComboboxState, ComboboxTriggerContext,
};
use isonomic_ui::component::searchable_list::{SearchableGroup, SearchableListItem, SearchableVec};
```

## Usage

The selection lives in a `ComboboxState` entity, which you create once and
keep in your view. `Combobox::new` renders it.

### Basic single-select

```rust
use isonomic_ui::component::combobox::{Combobox, ComboboxState};
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::*;

struct RegionPicker {
    region: Entity<ComboboxState<SearchableVec<&'static str>>>,
}

impl RegionPicker {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let regions = SearchableVec::new(vec!["Frankfurt", "Oregon", "Singapore", "São Paulo"]);
        let region = cx.new(|cx| ComboboxState::new(regions, vec![], window, cx).searchable(true));
        Self { region }
    }
}

impl Render for RegionPicker {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Combobox::new(&self.region)
            .placeholder("Choose a region")
            .search_placeholder("Filter regions")
            .w(px(260.))
    }
}
```

### Multi-select

With `multiple(true)` each click toggles a row and the list stays open
until Escape or a click outside.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::combobox::ComboboxState;
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::*;

type Labels = ComboboxState<SearchableVec<&'static str>>;

fn label_state(window: &mut Window, cx: &mut App) -> Entity<Labels> {
    let labels = SearchableVec::new(vec!["bug", "design", "docs", "urgent"]);
    cx.new(|cx| {
        ComboboxState::new(labels, vec![IndexPath::new(3)], window, cx)
            .multiple(true)
            .searchable(true)
    })
}
```

### Pre-selected item

The second argument of `ComboboxState::new` lists the index paths that
start selected, as in the example above. Pass an empty `Vec` for none.

### Grouped items

Wrap items in `SearchableGroup`s to list them under headings. A search
that matches a heading keeps its whole group.

```rust
use isonomic_ui::component::combobox::{Combobox, ComboboxState};
use isonomic_ui::component::searchable_list::{SearchableGroup, SearchableVec};
use isonomic_ui::*;

type Grouped = ComboboxState<SearchableVec<SearchableGroup<&'static str>>>;

fn timezone_state(window: &mut Window, cx: &mut App) -> Entity<Grouped> {
    let zones = SearchableVec::new(vec![
        SearchableGroup::new("Europe").items(["Lisbon", "Warsaw", "Helsinki"]),
        SearchableGroup::new("Asia").items(["Seoul", "Jakarta"]),
    ]);
    cx.new(|cx| ComboboxState::new(zones, vec![], window, cx).searchable(true))
}

fn timezone(state: &Entity<Grouped>) -> impl IntoElement {
    Combobox::new(state).placeholder("Time zone")
}
```

### Implementing `SearchableListItem`

`String`, `SharedString` and `&'static str` work out of the box. For your
own type, implement the trait: `title` is the text shown and read aloud,
`value` identifies the row, and `matches` decides what the search finds.
Turning on `highlight_matches` makes rows draw through
`render_highlighted`; override it together with `render` if you change
how rows look.

```rust
use isonomic_ui::component::searchable_list::SearchableListItem;
use isonomic_ui::*;

#[derive(Clone)]
struct Airport {
    city: SharedString,
    iata: SharedString,
    closed: bool,
}

impl SearchableListItem for Airport {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        format!("{} ({})", self.city, self.iata).into()
    }

    fn value(&self) -> &SharedString {
        &self.iata
    }

    fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        self.city.to_lowercase().contains(&query) || self.iata.to_lowercase() == query
    }

    fn disabled(&self) -> bool {
        self.closed
    }
}
```

### Disabled items

Return `true` from `disabled` for rows that cannot be picked, as `closed`
does above. They stay visible but greyed out.

### Custom check icon

```rust
use isonomic_ui::component::combobox::{Combobox, ComboboxState};
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn ticked(state: &Entity<ComboboxState<SearchableVec<&'static str>>>) -> impl IntoElement {
    Combobox::new(state).check_icon(Icon::new(IconName::CircleCheck))
}
```

### Footer action

`footer` draws an element under a separator at the bottom of the list,
which stays put while the rows scroll and filter.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::combobox::{Combobox, ComboboxState};
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn with_footer(state: &Entity<ComboboxState<SearchableVec<&'static str>>>) -> impl IntoElement {
    Combobox::new(state).footer(|_, _| {
        Button::new("new-label")
            .ghost()
            .icon(Icon::new(IconName::Plus))
            .label("Create label")
            .w_full()
    })
}
```

### Custom trigger

`render_trigger` replaces the trigger. Its context gives the selection,
the placeholder, and whether the list is open or disabled.

```rust
use isonomic_ui::component::combobox::{Combobox, ComboboxState};
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::component::{ActiveTheme as _, h_flex};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn chips(state: &Entity<ComboboxState<SearchableVec<&'static str>>>) -> impl IntoElement {
    Combobox::new(state).render_trigger(|trigger, _, cx| {
        let picked = trigger.selection();
        let muted = cx.theme().muted_foreground;
        let chip_bg = cx.theme().secondary;
        h_flex()
            .gap_1()
            .flex_wrap()
            .when(picked.is_empty(), |row| row.text_color(muted).child("No labels"))
            .children(picked.iter().map(|(_, name)| {
                div().px_1p5().rounded_sm().bg(chip_bg).text_sm().child(*name)
            }))
    })
}
```

### Sizes, clearing and disabled

The combobox takes the kit's sizes through `Sizable`. `cleanable(true)`
adds a clear button once something is picked, and `disabled(true)` locks
it.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::combobox::{Combobox, ComboboxState};
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::*;

type State = Entity<ComboboxState<SearchableVec<&'static str>>>;

fn variants(a: &State, b: &State, c: &State) -> impl IntoElement {
    div()
        .child(Combobox::new(a).small().cleanable(true))
        .child(Combobox::new(b).large())
        .child(Combobox::new(c).disabled(true))
}
```

### Events

`ComboboxEvent::Change` fires on every toggle and `Confirm` when the list
closes. Both carry the whole selection as values.

```rust
use isonomic_ui::component::combobox::{ComboboxEvent, ComboboxState};
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::*;

type Owners = ComboboxState<SearchableVec<&'static str>>;

struct Filters {
    owners: Entity<Owners>,
    applied: Vec<&'static str>,
    _watch: Subscription,
}

fn watch_owners(
    owners: &Entity<Owners>,
    window: &mut Window,
    cx: &mut Context<Filters>,
) -> Subscription {
    cx.subscribe_in(owners, window, |filters, _, event, _, cx| {
        if let ComboboxEvent::Confirm(values) = event {
            filters.applied = values.clone();
            cx.notify();
        }
    })
}
```

### Changing the selection from code

`set_selected_values` clears the search and selects by value; values not
in the list are ignored. The index-based calls (`set_selected_indices`, plus the single add and
remove) work on the rows as currently shown.
`clear_selection` empties it, and `selected_values` or `selected_value`
read it back. None of these emit an event.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::combobox::ComboboxState;
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::*;

type Tags = ComboboxState<SearchableVec<&'static str>>;

fn reset_to_defaults(tags: &Entity<Tags>, window: &mut Window, cx: &mut App) {
    tags.update(cx, |state, cx| {
        state.set_selected_values(&["docs", "urgent"], window, cx);
        state.add_selected_index(IndexPath::new(0), cx);
    });
    let now = tags.read(cx).selected_values();
    println!("{} tags picked", now.len());
}

fn drop_all(tags: &Entity<Tags>, cx: &mut App) {
    tags.update(cx, |state, cx| state.clear_selection(cx));
}
```

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Tab` | Focuses the trigger. |
| `Enter` | Opens the list, or picks the highlighted row. |
| `Up` / `Down` | Moves through the rows, opening the list if it is closed. |
| `Escape` | Closes the list. |

## Theming

- `background`: the dropdown and search field background
- `input`: the trigger's border
- `foreground`: row and value text
- `muted_foreground`: placeholder and disabled text
- `border`: the list's border
- `radius`: corner rounding

## Overview

Pick one or many values from a searchable, grouped list, with chips for
what is picked, highlighted matches and full keyboard control.

## When to use

- Assigning people, labels, tags or projects when the list is longer than
  anyone wants to read through.
- Filters that take more than one value together, such as owners or
  statuses.

## When not to use

- A handful of fixed choices: checkboxes or a segmented switcher keep
  every option in view.
- Typing anything at all, with no list to choose from: use a text input.
- Running commands rather than picking values: use the command palette.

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

Load rows into the state with `set_items` when they arrive, and narrow the
list from code with `set_query`.

```rust
use isonomic_ui::component::combobox::ComboboxState;
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::*;

type People = ComboboxState<SearchableVec<SharedString>>;

fn load_people(
    state: &Entity<People>,
    names: Vec<SharedString>,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, cx| {
        state.set_items(SearchableVec::new(names), window, cx);
        state.set_query("an", window, cx);
    });
}
```

## Examples

### Labels with colour dots

Draw each row yourself in `render` to add a colour dot beside the name.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::searchable_list::SearchableListItem;
use isonomic_ui::*;

#[derive(Clone)]
struct Label {
    name: SharedString,
    dot: Hsla,
}

impl SearchableListItem for Label {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.name.clone()
    }

    fn value(&self) -> &SharedString {
        &self.name
    }

    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        h_flex()
            .gap_2()
            .child(div().size(px(8.)).rounded_full().bg(self.dot))
            .child(self.name.clone())
    }
}
```

### Single choice

Leave `multiple` off: picking a row closes the list.

```rust
use isonomic_ui::component::combobox::{Combobox, ComboboxState};
use isonomic_ui::component::searchable_list::SearchableVec;
use isonomic_ui::*;

fn assignee(state: &Entity<ComboboxState<SearchableVec<&'static str>>>) -> impl IntoElement {
    Combobox::new(state)
        .placeholder("Unassigned")
        .highlight_matches(true)
        .empty(|_, _| div().p_2().child("Nobody by that name"))
}
```

## API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ComboboxState::new` | `(D, Vec<IndexPath>, &mut Window, &mut Context<_>)` | none | The state, from a delegate such as `SearchableVec` and the rows selected at the start. |
| `ComboboxState::multiple` | `bool` | `false` | Many values (the list stays open) or one (picking closes it). |
| `ComboboxState::searchable` | `bool` | `false` | Shows the search box above the rows. |
| `Combobox::placeholder` | `impl Into<SharedString>` | none | Shown while nothing is picked. |
| `search_placeholder` | `impl Into<SharedString>` | none | Shown in the empty search box. |
| `empty` | `Fn(&mut Window, &App) -> impl IntoElement` | built-in text | Shown when no row matches. |
| `highlight_matches` | `bool` | `false` | Marks the matched text in each row. |
| `icon` / `check_icon` | `impl Into<Icon>` | caret / check | The trigger's icon and the mark on picked rows. |
| `cleanable` | `bool` | `false` | Adds a clear button once something is picked. |
| `disabled` | `bool` | `false` | Locks the combobox. |
| `appearance` | `bool` | `true` | `false` drops the trigger's border and background. |
| `menu_width` / `menu_max_h` | `impl Into<Length>` | trigger width / built-in | The list's width and its tallest height. |
| `accessibility_label` | `impl Into<SharedString>` | none | Names the combobox for screen readers. |
| `render_trigger` | `Fn(&ComboboxTriggerContext<D>, &mut Window, &mut App) -> impl IntoElement` | built-in | Replaces the trigger. |
| `footer` | `Fn(&mut Window, &mut App) -> impl IntoElement` | none | An element under the rows. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Up` or `Down` | Opens the list, then moves between rows. |
| `Enter` | Picks or unpicks the highlighted row. |
| `Escape` | Closes the list. |
| `Tab` | Leaves the combobox. |

## Accessibility

- The trigger is a combobox that reports whether its list is open, and
  the list is a listbox with its groups.
- Picked rows are reported as selected.
- `title` is what screen readers announce for a row and for the value, so
  keep it meaningful even when `render` draws something richer.
- Name the combobox with `accessibility_label` when no visible label sits
  beside it.

## Motion

- The list opens and closes with the kit's popover motion.
- With reduced motion turned on in the system, it simply appears.

## Responsive behavior

- The list is as wide as the trigger unless `menu_width` says otherwise,
  and `menu_max_h` caps its height so it fits the window.
- Long titles truncate in the trigger and in the rows.
- Colours come from the active theme, so light and dark modes follow the
  rest of the app.

## Related

- [Filter menu](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/filter_menu.rs):
  grouped filters with removable chips.
- [Command palette](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/command_palette.rs):
  search and run commands from one field.
- [Integration picker](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/integration_picker.rs):
  search a list of services and connect one.
- [Source of the combobox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/combobox.rs).
