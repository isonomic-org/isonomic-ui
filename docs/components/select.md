# Select

A field that opens a list of options and keeps the one that was picked.
Options can be searched, grouped under headings, drawn with icons and a
second line, or be any type of yours that implements `SelectItem`. For
several picks at once, or a trigger drawn your own way, use the combobox.

## Import

```rust
use isonomic_ui::component::select::{
    SearchableVec, Select, SelectEvent, SelectGroup, SelectItem, SelectOption, SelectState,
};
```

## Usage

### Basic select

The options live in a `SelectState` entity. Its first argument is the
list, of any type implementing `SelectItem`; `String`, `SharedString` and
`&'static str` already do. The second is the row picked at the start.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::*;

struct Shipping {
    speed: Entity<SelectState<Vec<&'static str>>>,
}

impl Shipping {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let speed = cx.new(|cx| {
            SelectState::new(
                vec!["Standard", "Express", "Overnight"],
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        Self { speed }
    }
}

impl Render for Shipping {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Select::new(&self.speed).w(px(220.))
    }
}
```

### Placeholder

With no row picked at the start, the field shows the placeholder.

```rust
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::*;

fn editor_font(state: &Entity<SelectState<Vec<&'static str>>>) -> impl IntoElement {
    Select::new(state).placeholder("Choose a font")
}

fn empty_state(window: &mut Window, cx: &mut App) -> Entity<SelectState<Vec<&'static str>>> {
    cx.new(|cx| {
        SelectState::new(
            vec!["Inter", "IBM Plex Sans", "Source Serif"],
            None,
            window,
            cx,
        )
    })
}
```

### Accessibility

Name the control with `accessibility_label`; the name stays the same when
the choice changes. The announced value is the chosen item's `title()`
with any `title_prefix`, or the placeholder when nothing is chosen. A
richer `display_title` only changes what is drawn.

```rust
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::*;

fn language_field(state: &Entity<SelectState<Vec<&'static str>>>) -> impl IntoElement {
    Select::new(state)
        .accessibility_label("Interface language")
        .placeholder("Pick a language")
}
```

### Searchable

`searchable(true)` adds a search box at the top of the list. Wrap the
items in `SearchableVec` so they can be filtered. `highlight_matches(true)`
marks the matching part of each row.

```rust
use isonomic_ui::component::select::{SearchableVec, Select, SelectState};
use isonomic_ui::*;

fn city_state(
    window: &mut Window,
    cx: &mut App,
) -> Entity<SelectState<SearchableVec<&'static str>>> {
    let cities = SearchableVec::new(vec!["Lisbon", "Lagos", "Lima", "Lyon", "Lahore"]);
    cx.new(|cx| SelectState::new(cities, None, window, cx).searchable(true))
}

fn city_field(state: &Entity<SelectState<SearchableVec<&'static str>>>) -> impl IntoElement {
    Select::new(state)
        .search_placeholder("Find a city")
        .highlight_matches(true)
}
```

### Implementing SelectItem

Your own type can be an option. `title` is the row text and the announced
value, `value` is what `selected_value` returns, `display_title` changes
what the field shows, and `matches` changes how search finds it.

```rust
use isonomic_ui::component::select::SelectItem;
use isonomic_ui::*;

#[derive(Clone)]
struct Warehouse {
    city: SharedString,
    code: SharedString,
}

impl SelectItem for Warehouse {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.city.clone()
    }

    fn display_title(&self) -> Option<AnyElement> {
        Some(format!("{} · {}", self.code, self.city).into_any_element())
    }

    fn value(&self) -> &SharedString {
        &self.code
    }

    fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        self.city.to_lowercase().contains(&query) || self.code.to_lowercase().contains(&query)
    }
}
```

### Grouped items

`SelectGroup` puts options under a heading. Collect the groups in a
`SearchableVec`.

```rust
use isonomic_ui::component::select::{SearchableVec, SelectGroup, SelectState};
use isonomic_ui::*;

fn by_team(
    window: &mut Window,
    cx: &mut App,
) -> Entity<SelectState<SearchableVec<SelectGroup<&'static str>>>> {
    let mut groups = SearchableVec::new(vec![]);
    groups.push(SelectGroup::new("Design").items(vec!["Ines", "Marek"]));
    groups.push(SelectGroup::new("Engineering").items(vec!["Tomás", "Yuki", "Zara"]));
    cx.new(|cx| SelectState::new(groups, None, window, cx))
}
```

### Sizes

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::*;

fn sizes(state: &Entity<SelectState<Vec<&'static str>>>) -> [Select<Vec<&'static str>>; 3] {
    [
        Select::new(state).small(),
        Select::new(state),
        Select::new(state).large(),
    ]
}
```

### Disabled, invalid and cleanable

`disabled` ignores input, `invalid` turns the edge to the danger color (say
what is wrong next to it), and `cleanable` adds a clear button while a
value is chosen.

```rust
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::*;

fn states(state: &Entity<SelectState<Vec<&'static str>>>) -> [Select<Vec<&'static str>>; 3] {
    [
        Select::new(state).disabled(true),
        Select::new(state).invalid(true),
        Select::new(state).cleanable(true),
    ]
}
```

### Custom appearance

```rust
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::*;

fn tuned(state: &Entity<SelectState<Vec<&'static str>>>) -> impl IntoElement {
    Select::new(state)
        .w(px(260.))
        .menu_width(px(320.))
        .menu_max_h(rems(12.))
        .title_prefix("Sort: ")
}
```

`appearance(false)` drops the border and background so the select can sit
inside another control.

### Empty state

```rust
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::component::{ActiveTheme as _, h_flex};
use isonomic_ui::*;

fn no_projects(state: &Entity<SelectState<Vec<SharedString>>>) -> impl IntoElement {
    Select::new(state).empty(|_, cx| {
        h_flex()
            .h_20()
            .justify_center()
            .text_color(cx.theme().muted_foreground)
            .child("You have no projects yet")
    })
}
```

### Events

`SelectEvent::Confirm` carries the new value, or `None` when it was
cleared. The state also emits `DismissEvent` whenever the list closes.

```rust
use isonomic_ui::component::select::{SelectEvent, SelectState};
use isonomic_ui::*;

struct Filters {
    period: Entity<SelectState<Vec<&'static str>>>,
    chosen: Option<&'static str>,
    _changes: Subscription,
}

impl Filters {
    fn listen(
        period: &Entity<SelectState<Vec<&'static str>>>,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe(
            period,
            |this, _, event: &SelectEvent<Vec<&'static str>>, cx| {
                let SelectEvent::Confirm(value) = event;
                this.chosen = *value;
                cx.notify();
            },
        )
    }
}
```

### Changing the selection and the items

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::select::SelectState;
use isonomic_ui::*;

fn reset(state: &Entity<SelectState<Vec<&'static str>>>, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.set_selected_index(Some(IndexPath::new(2)), window, cx);
        state.set_selected_value(&"Monthly", window, cx);
        state.set_items(vec!["Weekly", "Monthly", "Yearly"], window, cx);
    });
    let now = state.read(cx).selected_value().copied();
    println!("now {now:?}");
}
```

### Scroll bounce

With `scroll_bounce(true)`, scrolling past either end of the list with a
trackpad pulls it a little further, and it settles back on release. It is on by default on macOS,
iOS and Android, off elsewhere, and reduced motion turns the stretch off.

## Examples

### Option rows with icons and a second line

`SelectOption` is a ready-made row: a value, a label, and optionally an
icon, a hint at the end and a description underneath. Search reaches the
hint and the description too.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::select::{Select, SelectOption, SelectState};
use isonomic_ui::*;

type Plans = Vec<SelectOption<&'static str>>;

fn plan_state(window: &mut Window, cx: &mut App) -> Entity<SelectState<Plans>> {
    let plans = vec![
        SelectOption::new("free", "Free")
            .icon(IconName::User)
            .hint("$0"),
        SelectOption::new("team", "Team")
            .icon(IconName::Settings)
            .hint("$12")
            .description("Shared folders and roles"),
        SelectOption::new("custom", "Enterprise")
            .disabled(true)
            .description("Talk to sales"),
    ];
    cx.new(|cx| SelectState::new(plans, None, window, cx))
}

fn plan_field(state: &Entity<SelectState<Plans>>) -> impl IntoElement {
    Select::new(state)
        .accessibility_label("Plan")
        .title_prefix("Plan: ")
}
```

### Inside another control

A borderless select can share a frame with an input, here a dialling code
before a phone number.

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::component::separator::Separator;
use isonomic_ui::component::{ActiveTheme as _, h_flex};
use isonomic_ui::*;

fn phone_row(
    code: &Entity<SelectState<Vec<&'static str>>>,
    number: &Entity<InputState>,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .border_1()
        .border_color(cx.theme().input)
        .rounded(cx.theme().radius_lg)
        .child(
            div()
                .w(px(110.))
                .child(Select::new(code).appearance(false).pl_3()),
        )
        .child(Separator::vertical())
        .child(div().flex_1().child(Input::new(number).appearance(false)))
}
```

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Tab` | Moves focus to the select |
| `Enter` or `Space` | Opens the list, or picks the highlighted option |
| `Up` or `Down` | Moves through the options |
| letters | Jump to the option whose title starts with them, open or closed |
| `Escape` | Closes the list without changing the value |

## Theming

The select follows the theme: `input_background` and `input` for the
field, `foreground` and `muted_foreground` for text and placeholder,
`accent` and `accent_foreground` for the highlighted row, and `radius` for
the corners.

## Overview

A select picks one value in the look of the kit's input. Two kinds of rows
ship ready: plain text items and `SelectOption` rows with an icon, a hint
and a description.

## When to use

- Choosing a single value from a list of a few to a few dozen entries,
  such as a role, region, currency or plan
- Settings rows beside inputs, sharing their height, edge and focus ring

## When not to use

- Two to four options that should all show: use a segmented switcher
- Long lists people search through, or several picks: use the combobox
- Commands rather than a value, such as Rename or Delete: use a menu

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

Build the options from your records and read the value back when saving.

```rust
use isonomic_ui::component::select::{Select, SelectOption, SelectState};
use isonomic_ui::*;

struct Region {
    id: u32,
    name: SharedString,
    zone: SharedString,
}

fn region_state(
    regions: &[Region],
    window: &mut Window,
    cx: &mut App,
) -> Entity<SelectState<Vec<SelectOption<u32>>>> {
    let options = regions
        .iter()
        .map(|region| SelectOption::new(region.id, region.name.clone()).hint(region.zone.clone()))
        .collect();
    cx.new(|cx| SelectState::new(options, None, window, cx))
}

fn saved_region(state: &Entity<SelectState<Vec<SelectOption<u32>>>>, cx: &App) -> Option<u32> {
    state.read(cx).selected_value().copied()
}
```

## API Reference

### Select

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `&Entity<SelectState<D>>` | none | The field for a state. |
| `placeholder` | `impl Into<SharedString>` | none | Shown while nothing is chosen. |
| `accessibility_label` | `impl Into<SharedString>` | none | The control's name for screen readers. |
| `title_prefix` | `impl Into<SharedString>` | none | Text before the chosen title, such as "Plan: ". |
| `icon` | `impl Into<Icon>` | chevron | Replaces the trailing icon. |
| `cleanable` | `bool` | `false` | A clear button while a value is chosen. |
| `search_placeholder` | `impl Into<SharedString>` | none | Placeholder of the search box. |
| `highlight_matches` | `bool` | `false` | Marks the matching text in rows. |
| `menu_width` / `menu_max_h` | `impl Into<Length>` | auto / 20 rem | Size of the list. |
| `empty` | `Fn(&mut Window, &App) -> impl IntoElement` | none | What the list shows with no options. |
| `disabled` / `invalid` | `bool` | `false` | Ignores input / shows the danger edge. |
| `appearance` | `bool` | `true` | Border and background of the field. |
| `scroll_bounce` | `bool` | by platform | Stretch at the list's ends. |
| `Sizable`, `Styled`, `focus_ring` | | medium | Size, width and spacing, focus ring. |

## More props

### SelectState

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(D, Option<IndexPath>, &mut Window, &mut Context<Self>)` | none | Items and the row picked at the start. |
| `searchable` | `bool` | `false` | Adds the search box. |
| `selected_value` / `selected_index` | `-> Option<…>` | none | The chosen value or its position. |
| `set_selected_value` / `set_selected_index` | value / `Option<IndexPath>` | none | Changes the choice without an event. |
| `set_items` | `D` | none | Replaces the options, keeping the choice if it is still there. |
| `focus` | method | none | Focuses the field. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Down` or `Up` | Move between options; disabled ones cannot be picked |
| `Enter` or `Space` | With the list closed, open it; with it open, take the current row |
| letters | Jump to the option starting with what you type |
| `Escape` | Close the list without a change |
| `Tab` | Move on |

## Accessibility

- The field has the combobox role, with the chosen title as its value
- Disabled options are drawn faded and cannot be confirmed
- Name the field with `accessibility_label` when no visible label does

## Motion

- The list fades in while sliding a few pixels from the field's edge;
  opened from the keyboard, it appears at once
- The chevron turns over as the list opens
- With reduced motion, everything switches at once

## Responsive behavior

- The field fills the width you give it; a long choice ends in an ellipsis
- The list drops down under the field, flips upward when there is too
  little room below, and never leaves the window
- Colors come from the active theme, light or dark

## Related

- [Combobox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/combobox.rs):
  one or many picks from a searchable list
- [Segmented switcher](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/segmented_switcher.rs):
  two to six options, all in view
- [Filter menu](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/filter_menu.rs):
  grouped filters with removable chips

## Usage with option groups

Groups take `SelectOption` rows as well, for a list with headings, icons
and a search box.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::select::{SearchableVec, SelectGroup, SelectOption, SelectState};
use isonomic_ui::*;

type Tools = SearchableVec<SelectGroup<SelectOption<&'static str>>>;

fn tool_state(window: &mut Window, cx: &mut App) -> Entity<SelectState<Tools>> {
    let mut tools = SearchableVec::new(vec![]);
    tools.push(SelectGroup::new("Files").items(vec![
        SelectOption::new("read", "Read file").icon(IconName::File),
        SelectOption::new("write", "Write file").description("Asks before saving"),
    ]));
    tools.push(SelectGroup::new("Web").item(SelectOption::new("fetch", "Fetch page")));
    cx.new(|cx| SelectState::new(tools, None, window, cx).searchable(true))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SelectOption::new` | `(V, impl Into<SharedString>)` | none | A value and its label. |
| `SelectOption::icon` | `impl Into<Icon>` | none | An icon before the label. |
| `SelectOption::hint` | `impl Into<SharedString>` | none | A short note at the end of the row. |
| `SelectOption::description` | `impl Into<SharedString>` | none | A second line under the label. |
| `SelectOption::disabled` | `bool` | `false` | Shown but cannot be picked. |
| `SelectGroup::new` / `item` / `items` | heading, item(s) | none | A titled group of options. |
