# Tips grid

`TipsGrid` is a card of short tips laid out in a grid, each with a single
action. Taking a tip's action turns it into a done state and moves the
counter in the heading on, such as "2/6 done". Only the tips scroll; the
heading and the close row stay where they are.

## When to use

- Pointing people to features they have not tried yet
- A card of recent additions, or first steps for newcomers, on a
  dashboard or in a dialog

## When not to use

- Steps that depend on one another: use a checklist with progress, such as
  the onboarding checklist
- One single announcement: an alert or a notification is lighter

## Installation

Add both crates to your application. The grid lives in
`isonomic-ui-extra`, on top of the kit in `isonomic-ui`.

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

Add one `Tip` per idea. A description can be any element, so a key cap
from the kit's `Kbd` fits inside it. Mark at most one tip as `primary` to
give it the filled button.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::kbd::Kbd;
use isonomic_ui::*;
use isonomic_ui_extra::tips_grid::{Tip, TipsGrid};

struct Welcome {
    open: bool,
}

impl Render for Welcome {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Keystroke::parse("cmd-k").ok().map(Kbd::new);
        let shortcut = h_flex()
            .gap_1()
            .child("Press")
            .children(palette)
            .child("to open any command.");
        let view = cx.entity();
        TipsGrid::new("welcome-tips")
            .title("Get more out of your notes")
            .columns(2)
            .tip(Tip::new("commands", "Every command in one place").description(shortcut))
            .tip(
                Tip::new("templates", "Start from a template")
                    .description("Meeting notes, plans and checklists, ready to fill.")
                    .action("Browse")
                    .done_label("Browsed")
                    .on_action(|_window, _cx| println!("open the template gallery")),
            )
            .tip(
                Tip::new("team", "Share with your team")
                    .description("Shared spaces, comments and version history.")
                    .action("See plans")
                    .primary(true),
            )
            .on_close(move |_window, cx| {
                view.update(cx, |this, cx| {
                    this.open = false;
                    cx.notify();
                })
            })
    }
}
```

## API reference

### TipsGrid

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id)` | none | An empty card titled "Tips" with three columns. The id also keeps which tips are done. |
| `title` | `impl Into<SharedString>` | `"Tips"` | The heading at the top of the card. |
| `tip` | `Tip` | none | Adds one tip. |
| `tips` | `impl IntoIterator<Item = Tip>` | none | Adds several tips. |
| `columns` | `u16` | `3` | How many tips sit side by side, at least one; use fewer in a narrow panel. |
| `max_height` | `impl Into<Pixels>` | `420` px | How tall the tips grow before they scroll. |
| `on_close` | `Fn(&mut Window, &mut App)` | none | Shows a Close button in a row at the foot of the card. |
| `close_label` | `impl Into<SharedString>` | `"Close"` | Text of the Close button. |
| `Styled` methods | `StyleRefinement` | none | Size and place the card like any other element. |

## More props

### Tip

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id, title)` | none | A tip with its id and title. |
| `description` | `impl IntoElement` | none | A short explanation; it can hold more than text, such as a key cap. |
| `action` | `impl Into<SharedString>` | `"Try it"` | The button's text. |
| `done_label` | `impl Into<SharedString>` | `"Done"` | What shows, with a check, once the action was taken. |
| `primary` | `bool` | `false` | Draws the action as the filled button. |
| `on_action` | `Fn(&mut Window, &mut App)` | none | Runs when the action is taken, right after the tip turns done. |

[`TipsGrid`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tips_grid.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the tips' buttons and Close |
| `Enter` / `Space` | Takes the focused tip's action, or closes the card |

## Accessibility

- Every action is a real button labelled with its text
- A taken tip replaces its button with a check and its done label, in
  words as well as colour
- The counter in the heading spells out how many tips are done out of how
  many

## Motion

- A taken tip changes to its done state at once; nothing fades or slides

## Responsive behavior

- The grid keeps the number of columns you set; pick it from the width
  you give the card, such as one column in a side panel
- Past `max_height` the tips scroll inside the card while the heading and
  the close row stay put
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Related

- [Onboarding checklist](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs):
  getting-started tasks with progress that tick off as they are done
- [Quick decision list](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/quick_decision_list.rs):
  open questions with two fast answers each
