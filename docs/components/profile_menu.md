# Profile menu

An account card for the person who is signed in: their name and email at
the top, a short list of account actions, and an optional bar showing how
far they are through setting up their profile or workspace.

## Overview

`ProfileMenu` is the card that opens behind an avatar. It shows the user's
initials in an avatar unless you pass one, lists `ProfileMenuItem` actions
with an icon and an optional badge, and can end with a `ProfileSetup`
section: a progress bar, a done/total count and a link to the next step.

## When to use

- The panel that opens from the avatar in an application header.
- Prompting people to finish setting up, right beside their account
  actions.

## When not to use

- Deep menus with nested levels: use the kit's dropdown menu with
  submenus.
- Setup that takes many steps: give it a checklist of its own.

## Installation

Add the kit and its extra crate. `ProfileMenu` lives in
`isonomic-ui-extra`, which builds on `isonomic-ui`.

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

Name the user, add one item per action and hook each item to your own
handler. Leave out `setup` to hide the progress section.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::profile_menu::{ProfileMenu, ProfileMenuItem, ProfileSetup};

fn open_preferences(_window: &mut Window, _cx: &mut App) {}
fn sign_out(_window: &mut Window, _cx: &mut App) {}
fn open_profile_editor(_window: &mut Window, _cx: &mut App) {}

fn account_card() -> impl IntoElement {
    ProfileMenu::new("account", "Malik Osei")
        .email("malik.osei@harbourlight.example")
        .item(
            ProfileMenuItem::new("preferences", "Preferences")
                .icon(IconName::Settings2)
                .on_select(open_preferences),
        )
        .item(
            ProfileMenuItem::new("plan", "Plan and usage")
                .icon(IconName::ChartPie)
                .badge("New"),
        )
        .item(
            ProfileMenuItem::new("leave", "Sign out")
                .icon(IconName::ExternalLink)
                .on_select(sign_out),
        )
        .setup(
            ProfileSetup::new(1, 3)
                .title("Profile")
                .next("Upload a photo")
                .on_continue(open_profile_editor),
        )
}
```

### A picture instead of initials

`avatar` replaces the default initials with any element, such as the kit's
`Avatar` with an image.

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::*;
use isonomic_ui_extra::profile_menu::ProfileMenu;

fn with_photo(photo: SharedUri) -> impl IntoElement {
    ProfileMenu::new("account-photo", "Hana Sato")
        .email("hana@studio-sato.example")
        .avatar(Avatar::new().src(photo))
}
```

## API reference

`ProfileMenu`:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ProfileMenu::new` | `impl Into<ElementId>`, `impl Into<SharedString>` | none | An id and the signed-in user's name. |
| `ProfileMenu::email` | `impl Into<SharedString>` | none | The email under the name; long addresses end in an ellipsis. |
| `ProfileMenu::avatar` | `impl IntoElement` | initials | Replaces the default avatar. |
| `ProfileMenu::item` | `ProfileMenuItem` | none | Adds an action; call once per action, in order. |
| `ProfileMenu::setup` | `ProfileSetup` | none | Shows setup progress under the actions. |
| `Styled` methods | | | Refine the card, for example its width. |

`ProfileMenuItem`:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ProfileMenuItem::new` | `impl Into<SharedString>`, `impl Into<SharedString>` | none | An id and the label. |
| `ProfileMenuItem::icon` | `impl Into<Icon>` | none | A small icon before the label. |
| `ProfileMenuItem::badge` | `impl Into<SharedString>` | none | A short tinted word after the label, also read with it. |
| `ProfileMenuItem::on_select` | `Fn(&mut Window, &mut App)` | none | Runs when the action is chosen. |

`ProfileSetup`:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ProfileSetup::new` | `u32`, `u32` | none | Steps done and steps in total. |
| `ProfileSetup::title` | `impl Into<SharedString>` | `"Setup"` | What is being set up. |
| `ProfileSetup::next` | `impl Into<SharedString>` | none | The next step, shown as a link until every step is done. |
| `ProfileSetup::on_continue` | `Fn(&mut Window, &mut App)` | none | Runs when the next step is pressed. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves focus into the card and on to the next step link |
| `Up` / `Down` | Moves between the actions, wrapping at the ends |
| `Home` / `End` | Moves to the first or the last action |
| `Enter` / `Space` | Runs the focused action |

## Accessibility

- Every action is a menu item, so screen readers announce it as one; an
  item with a badge is read with the badge, such as "Plan and usage, New".
- The setup bar is a progress indicator named after the setup title, with
  its percentage as the value. The next step is read as "Next:" followed by
  its label.

## Motion

- The setup bar is the kit's `Progress`. It shows its value at once when
  the card opens, and slides to the new value when a step is completed.
- Under reduced motion the bar jumps to the new value.

## Responsive behavior

- Long names, emails and labels shorten with an ellipsis rather than
  wrapping.
- Colors come from the active theme, light or dark.

## Related

- [Profile menu source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/profile_menu.rs)
- [Onboarding checklist](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs):
  a longer list of setup steps with progress.
