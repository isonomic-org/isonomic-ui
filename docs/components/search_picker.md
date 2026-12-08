# Search picker

A field with a list under it that narrows as you type. Matching letters
are drawn in bold accent color, one or several options can be picked, and
when nothing matches exactly the last row offers to create what was typed.

## Overview

`SearchPicker` is a view you keep in an `Entity`. It holds the options,
what is picked and the text field. Matching is forgiving: the typed
letters only have to appear in order, so "hbs" finds "Harbour Supply",
and the closest matches come first. With `multiple` set, picks show as
chips above the field, each with a remove button, and picked options leave
the list. With one choice, the picked row carries a check mark. The
picker reports what happened through `SearchPickerEvent`.

## When to use

- Assigning people, labels, projects or accounts: anything chosen from a
  list that is long to read through.
- Filters that take more than one value, such as owners or categories.
- Tag fields that should also take new values.

## When not to use

- A handful of fixed choices: checkboxes, radio buttons or a segmented
  control keep every option in view.
- Text people make up themselves, with nothing to pick from: a plain
  input is enough.
- Running commands rather than picking values: use the command palette.

## Usage

Create the picker in your view's constructor, render it as a child, and
subscribe to its events to learn what was picked.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::search_picker::{SearchPicker, SearchPickerEvent};

struct AssignReviewer {
    picker: Entity<SearchPicker>,
    reviewer: Option<SharedString>,
    _picked: Subscription,
}

impl AssignReviewer {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let people = [
            "Amara Okafor",
            "Bruno Lindqvist",
            "Chen Wei",
            "Dalia Haddad",
        ];
        let options = people.into_iter().map(SharedString::from).collect();
        let picker = cx.new(|cx| SearchPicker::new(options, false, window, cx));
        let picked = cx.subscribe(&picker, |this, _, event: &SearchPickerEvent, cx| {
            if let SearchPickerEvent::Picked(names) = event {
                this.reviewer = names.first().cloned();
                cx.notify();
            }
        });
        Self {
            picker,
            reviewer: None,
            _picked: picked,
        }
    }
}

impl Render for AssignReviewer {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child(self.picker.clone())
    }
}
```

## Examples

### Labels, with new ones on the fly

Pass `true` for `multiple` to keep several picks as chips. When the
picker asks to create a name, add it to your options and hand the new list
back with `set_options`; `set_picked` sets the chips.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::search_picker::{SearchPicker, SearchPickerEvent};

struct IssueLabels {
    labels: Vec<SharedString>,
    picker: Entity<SearchPicker>,
    _events: Subscription,
}

impl IssueLabels {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let labels: Vec<SharedString> =
            vec!["bug".into(), "docs".into(), "good first issue".into()];
        let picker = cx.new(|cx| {
            let mut picker = SearchPicker::new(labels.clone(), true, window, cx);
            picker.set_picked(vec!["bug".into()], cx);
            picker
        });
        let events = cx.subscribe(&picker, |this, picker, event: &SearchPickerEvent, cx| {
            if let SearchPickerEvent::Create(name) = event {
                this.labels.push(name.clone());
                let labels = this.labels.clone();
                picker.update(cx, |picker, cx| picker.set_options(labels, cx));
            }
        });
        Self {
            labels,
            picker,
            _events: events,
        }
    }
}

impl Render for IssueLabels {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_80().child(self.picker.clone())
    }
}
```

### Single choice

With `multiple` set to `false`, a new pick replaces the old one and the
picked row shows a check. To start with a value, set it after creating
the picker.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::search_picker::SearchPicker;

fn timezone_picker(window: &mut Window, cx: &mut App) -> Entity<SearchPicker> {
    let zones = [
        "Europe/Lisbon",
        "Africa/Nairobi",
        "Asia/Seoul",
        "America/Lima",
    ];
    cx.new(|cx| {
        let mut picker = SearchPicker::new(
            zones.into_iter().map(SharedString::from).collect(),
            false,
            window,
            cx,
        );
        picker.set_picked(vec!["Africa/Nairobi".into()], cx);
        picker
    })
}
```

## API reference

### SearchPicker

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SearchPicker::new` | `Vec<SharedString>`, `bool`, `&mut Window`, `&mut Context<Self>` | none | A picker over the options; `true` keeps more than one pick. |
| `set_picked` | `Vec<SharedString>`, `&mut Context<Self>` | empty | Replaces what is picked. |
| `set_options` | `Vec<SharedString>`, `&mut Context<Self>` | | Replaces the options, for example after creating one. |
| `focus_handle` | `Focusable` | | The field's focus handle, to focus the picker from your code. |

## More API reference

### Events and matching

| Item | Type | Description |
| --- | --- | --- |
| `SearchPickerEvent::Picked` | `Vec<SharedString>` | Everything picked, after each pick or removal. |
| `SearchPickerEvent::Create` | `SharedString` | The trimmed text to create, when the create row is chosen. |
| `fuzzy_positions` | `fn(&str, &str) -> Option<Vec<usize>>` | Where the typed letters fall in a text, or `None` when they do not all appear in order. |
| `fuzzy_score` | `fn(&[usize]) -> usize` | How spread out a match is; lower is closer. |
| `fuzzy_matches` | `fn(impl IntoIterator<Item = &str>, &str) -> Vec<(usize, Vec<usize>)>` | The options that match, in the order the list shows them, each with its index and positions. |

The create row appears whenever the trimmed text is not empty and no
option equals it, ignoring case as matching does. It reads Create followed by the text in
quotation marks.

## Matching rules

The tests replay recorded reference outputs against these rules
(`fixtures/reference/fuzzy-match`). Where the picker differs from the
reference on purpose, the case is listed with the rule below that it
follows. Three groups of inputs are recorded but not compared, since the
reference reads them differently by design: white space in what is typed,
typed characters outside the Basic Multilingual Plane or lone surrogates
(which reach the picker as U+FFFD), and U+0130; the library's own tests
pin the picker's rules for those.

### Letters

The typed letters match the option's characters in order, each at the
first place it can after the one before. Nothing typed matches every
option. Positions are byte offsets of characters (Unicode scalar values): a
character outside the Basic Multilingual Plane is matched whole, never
half of it, while a flag, an emoji with a skin tone or a joined emoji is
several characters, and so is a letter with a combining mark.

### Spaces

Spaces, tabs and other white space in what is typed are skipped, so
"north dental" finds "Northwind Dental" and a white space is never a
matched letter. White space in the options is matched like any other
character.

### Case

Letters compare in lower case, character by character, by the first
character of each lower case; a final sigma counts as a sigma. Accents
count: "cafe" does not find "Café", and a precomposed "é" does not match
"e" followed by a combining accent. Nothing is normalised.

### Ranking

An option equal to what is typed, ignoring case and the spaces around
what is typed, comes first. The rest
are ranked by where the first letter falls and how far the letters
spread: twice the byte offset of the first plus the bytes from the first
letter to the last, lower first. Ties keep the order of the options.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Up` / `Down` | Moves the highlight between rows, wrapping at the ends |
| `Enter` | Picks the highlighted row, or asks to create the typed text |
| `Backspace` | In an empty field, removes the last chip |
| `Tab` | Moves on to the next control |

## Accessibility

- The highlighted row is marked as selected, so screen readers follow it
  as it moves.
- Each chip's remove button is named after it, such as "Remove bug".
- Keyboard focus stays in the field while you move through the list.

## More accessibility

- The field has a search icon and a clear button, and its placeholder
  reads "Type to search".
- When nothing matches and nothing can be created, the list says so in
  words.

## Motion

- The highlight and the chips change at once, with no animation, so the
  picker behaves the same under reduced motion.

## More motion

- Typing resets the highlight to the first row; the list scrolls once it
  is taller than 220 pixels.

## Responsive behavior

- The picker fills its container up to 360 pixels wide.
- Chips wrap onto new lines, and long option names end in an ellipsis.
- Colors come from the active theme, light or dark.

## Related

- [Search picker source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/search_picker.rs)
- [Combobox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/combobox.rs):
  the kit's drop-down picker with a search field.
- [Command palette](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/command_palette.rs):
  searching for actions to run.
