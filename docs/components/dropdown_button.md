# DropdownButton

A split button: a main button that runs its own action, joined to a caret
half that opens a menu of related choices. Pressing the main half never
opens the menu, and the menu never fires the main action, yet the pair
hovers and highlights as one control.

Variant, size, outline, disabled and selected can be set once on the
[`DropdownButton`] and apply to both halves. Everything about the action
itself, its label, icon, tooltip, spinner and press handler, belongs
to the inner [`Button`].

The caret half has no visible text, so screen readers announce it as the
localized "More options". Give it a more precise name with
`menu_accessibility_label`, such as "More export formats".

## Import

```rust
use isonomic_ui::component::button::{Button, DropdownButton};
```

## Usage

Pass the main button to `button` and build the menu in `dropdown_menu`. The
builder runs each time the menu opens.

```rust
use isonomic_ui::component::button::{Button, DropdownButton};
use isonomic_ui::*;

actions!(export, [AsCsv, AsPdf, AsSheet]);

fn export_button() -> impl IntoElement {
    DropdownButton::new("export")
        .button(Button::new("export-main").label("Export"))
        .dropdown_menu(|menu, _window, _cx| {
            menu.menu("As CSV", Box::new(AsCsv))
                .menu("As PDF", Box::new(AsPdf))
                .separator()
                .menu("To a spreadsheet", Box::new(AsSheet))
        })
}
```

### Variants

The control takes the same variants as `Button` through `ButtonVariants`,
plus `outline`.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _, DropdownButton};
use isonomic_ui::component::h_flex;
use isonomic_ui::*;

actions!(publish, [Schedule]);

fn variants() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(
            DropdownButton::new("publish")
                .primary()
                .button(Button::new("publish-now").label("Publish"))
                .dropdown_menu(|menu, _, _| menu.menu("Schedule", Box::new(Schedule))),
        )
        .child(
            DropdownButton::new("publish-outline")
                .outline()
                .button(Button::new("publish-outline-now").label("Publish"))
                .dropdown_menu(|menu, _, _| menu.menu("Schedule", Box::new(Schedule))),
        )
}
```

When no variant or size is set on the `DropdownButton`, both halves follow
the inner button's own variant and size. A value set on the outer control
wins over the inner one.

### Inner button options

Options that belong to the action go on the inner button. The caret half
keeps working while the main half shows a spinner.

```rust
use isonomic_ui::component::button::{Button, DropdownButton};
use isonomic_ui::component::{IconName, Sizable as _};
use isonomic_ui::*;

actions!(drafts, [SaveCopy, SaveTemplate]);

fn save_button(saving: bool) -> impl IntoElement {
    DropdownButton::new("save")
        .small()
        .menu_accessibility_label("More save options")
        .button(
            Button::new("save-main")
                .icon(IconName::File)
                .label("Save")
                .loading(saving)
                .tooltip("Save this draft")
                .on_click(|_, _window, _cx| println!("draft saved")),
        )
        .dropdown_menu(|menu, _, _| {
            menu.menu("Save a copy", Box::new(SaveCopy))
                .menu("Save as template", Box::new(SaveTemplate))
        })
}
```

### With custom anchor

The menu hangs from the top right corner of the control by default. Use
`dropdown_menu_with_anchor` to choose another corner.

```rust
use isonomic_ui::component::button::{Button, DropdownButton};
use isonomic_ui::*;

actions!(share, [CopyLink, Invite]);

fn share_button() -> impl IntoElement {
    DropdownButton::new("share")
        .button(Button::new("share-main").label("Share"))
        .dropdown_menu_with_anchor(Anchor::TopLeft, |menu, _, _| {
            menu.menu("Copy link", Box::new(CopyLink))
                .menu("Invite people", Box::new(Invite))
        })
}
```

### Disabled and selected

`disabled` turns off both halves; `selected` shows the control pressed, for
a split button that stands for a mode that is on.

```rust
use isonomic_ui::component::button::{Button, DropdownButton};
use isonomic_ui::component::{Disableable as _, Selectable as _, h_flex};
use isonomic_ui::*;

actions!(record, [Settings]);

fn states(recording: bool, allowed: bool) -> impl IntoElement {
    h_flex().gap_2().child(
        DropdownButton::new("record")
            .selected(recording)
            .disabled(!allowed)
            .button(Button::new("record-main").label("Record"))
            .dropdown_menu(|menu, _, _| menu.menu("Recording settings", Box::new(Settings))),
    )
}
```

[`Button`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/button/button.rs
[`DropdownButton`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/button/dropdown_button.rs
