# Autonomy level control

Sets how far an assistant may act without checking in. Three levels sit in
a row, and below them the assistant's real actions are sorted into what goes
ahead and what stops for a yes, so the chosen level always shows what it
means. Any action can be locked so it stops every time, whatever the level.

## When to use

- The settings page of an assistant: deciding what it may do unattended
- First-run setup, where people choose how much to trust a new assistant
  before it does anything
- Any place a permission level would otherwise be an abstract word; the
  sorted list turns it into concrete actions

## When not to use

- A single yes or no before one action: use [`ApprovalCard`]
- Switching connected services on and off: use [`IntegrationSettingsCard`]
- Many unrelated permissions with no notion of levels: a list of switches
  reads better

[`ApprovalCard`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs
[`IntegrationSettingsCard`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/integration_settings_card.rs

## Installation

The control is in `isonomic-ui-extra`; add it beside the kit.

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

List the actions with their risk, and hold the level and the locks in your
own view so you can save them. The control calls back on every change.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::autonomy_level_control::{
    ActionRisk, AgentAction, AutonomyLevel, AutonomyLevelControl,
};

struct HelperSettings {
    level: AutonomyLevel,
    locked: Vec<SharedString>,
}

impl Render for HelperSettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on_level = cx.entity();
        let on_locks = cx.entity();
        AutonomyLevelControl::new("calendar-helper")
            .title("Calendar helper")
            .subtitle("What it may change in your diary unasked")
            .action(
                AgentAction::new("look", "Look up free slots", ActionRisk::Safe)
                    .icon(IconName::Search),
            )
            .action(
                AgentAction::new("invite", "Send invitations", ActionRisk::Risky)
                    .icon(IconName::Inbox),
            )
            .action(
                AgentAction::new("cancel", "Cancel meetings", ActionRisk::Destructive)
                    .detail("Tells every guest")
                    .icon(IconName::Delete),
            )
            .level(self.level)
            .locked(self.locked.clone())
            .on_level_change(move |level, _window, cx| {
                on_level.update(cx, |this, cx| {
                    this.level = level;
                    cx.notify();
                })
            })
            .on_locked_change(move |ids, _window, cx| {
                let ids = ids.to_vec();
                on_locks.update(cx, |this, cx| {
                    this.locked = ids;
                    cx.notify();
                })
            })
    }
}
```

## Examples

### Check an action at run time

`asks_first` is the rule the control itself sorts by. Call it before the
assistant acts, so the screen and the behaviour always agree.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::autonomy_level_control::{ActionRisk, AutonomyLevel, asks_first};

fn needs_a_yes(
    action_id: &str,
    risk: ActionRisk,
    level: AutonomyLevel,
    locked: &[SharedString],
) -> bool {
    let is_locked = locked.iter().any(|id| id.as_ref() == action_id);
    asks_first(risk, level, is_locked)
}
```

### Letting the control keep its own state

Leave out `level` and `locked` and the control remembers the choice itself.
`default_level` and `default_locked` set where it starts.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::autonomy_level_control::{
    ActionRisk, AgentAction, AutonomyLevel, AutonomyLevelControl,
};

fn self_managed() -> impl IntoElement {
    AutonomyLevelControl::new("tidy-bot")
        .title("Inbox tidier")
        .action(AgentAction::new("label", "Label messages", ActionRisk::Safe))
        .action(AgentAction::new("archive", "Archive old threads", ActionRisk::Risky))
        .action(AgentAction::new("purge", "Empty the bin", ActionRisk::Destructive))
        .default_level(AutonomyLevel::RunFreely)
        .default_locked(["purge"])
}
```

## API reference

### AutonomyLevelControl

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AutonomyLevelControl::new` | `impl Into<ElementId>` | none | A control with no actions yet. |
| `action` | `AgentAction` | none | Adds the next action. |
| `level` | `AutonomyLevel` | none | The level when you hold it yourself: `AskEveryTime`, `AskWhenRisky` (safe actions run) or `RunFreely`. |
| `default_level` | `AutonomyLevel` | `AskWhenRisky` | The starting level when the control holds it. |
| `on_level_change` | `Fn(AutonomyLevel, &mut Window, &mut App)` | none | Another level was picked. |
| `locked` | `IntoIterator<Item = impl Into<SharedString>>` | none | The ids of actions that always stop, when you hold them yourself. |
| `default_locked` | `IntoIterator<Item = impl Into<SharedString>>` | empty | The starting locks when the control holds them. |
| `on_locked_change` | `Fn(&[SharedString], &mut Window, &mut App)` | none | A lock was set or cleared; gets every locked id. |
| `title` | `impl Into<SharedString>` | `"Permissions"` | The heading, such as the assistant's name. |
| `subtitle` | `impl Into<SharedString>` | `"How much it does before checking with you"` | The line under the heading. |
| `Styled` methods | `w`, `mt_4`, ... | none | Size and place the card. |

### AgentAction

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentAction::new` | `(id, label, ActionRisk)` | none | An action and how much harm it can do: `Safe`, `Risky` or `Destructive`. |
| `detail` | `impl Into<SharedString>` | none | A quiet line under the label. |
| `icon` | `IconName` | none | An icon in front of the label. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| Left or Right (also Up or Down) | Picks the previous or next level |
| `Home` or `End` | Picks the first or last level |
| `Tab` | Moves from the levels to each action's lock |
| `Space` or `Enter` | Sets or clears the focused lock |

## Accessibility

- The levels form a radio group, and a sentence under them says what the
  chosen level lets through
- The two lists are headed "Goes ahead" and "Stops for a yes", each with a
  count
- Every lock is a button named after its action, "Stop every time before:
  Cancel meetings", and reads "Locked" once set

## Motion

- Rows move between the two lists at once when the level or a lock
  changes; the chosen level is drawn raised on the track

## Responsive behavior

- Fills its container up to 400 px wide
- Locks are always shown, so the control works the same with touch
- Light and dark follow the active theme

## Implementation notes

- Use `asks_first(risk, level, locked)` wherever the assistant decides to
  act, so the setting and what happens never drift apart
- The rule: a locked action always asks; `AskEveryTime` asks for all;
  `AskWhenRisky` lets only `Safe` actions through; `RunFreely` lets
  everything through that is not locked
- Risky and destructive actions carry a small warning tag after the name;
  safe ones carry none

## Related

- [`ApprovalCard`]: a single request to act, with approve and deny
- [`RunSteeringPanel`]: send notes to an assistant while it is working
- [`IntegrationSettingsCard`]: a settings card for one connected service
- [`PlanEditor`]: review and reorder an assistant's plan before it runs

[`RunSteeringPanel`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/run_steering_panel.rs
[`PlanEditor`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/plan_editor.rs

## Guides

- [`PermissionPrompt`]: how a request for access looks at the moment the
  assistant needs it, next to this standing setting

[`PermissionPrompt`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/permission_prompt.rs
