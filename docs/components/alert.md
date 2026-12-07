# Alert

A callout that draws the reader's eye to a message. It comes in a neutral
tone and four status tones (info, success, warning and error), can carry a
title and an icon of your choice, can offer a close button, and can stretch
across the window as a banner. Use it for status messages, notices and
feedback after an action.

## Import

```rust
use isonomic_ui::component::alert::{Alert, AlertVariant};
```

## Usage

### Basic alert

An alert needs an id and the message to show.

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn basic() -> impl IntoElement {
    Alert::new("sync-note", "Your library syncs every fifteen minutes.")
}
```

### Alert with a title

`title` adds a bold line above the message.

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn titled() -> impl IntoElement {
    Alert::new(
        "draft-kept",
        "We kept a copy of the draft you were editing.",
    )
    .title("Draft restored")
}
```

### Variants

Each status tone has its own constructor, which also picks a matching icon
and colour from the theme. `with_variant` sets the tone from an
`AlertVariant` value when it is only known at run time.

```rust
use isonomic_ui::component::alert::{Alert, AlertVariant};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn tones() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(Alert::info("tone-info", "Exports now include hidden columns.").title("New"))
        .child(Alert::success("tone-ok", "All forty invoices were sent.").title("Sent"))
        .child(Alert::warning("tone-warn", "Your storage is almost full.").title("Running low"))
        .child(Alert::error("tone-err", "The file could not be read.").title("Import stopped"))
}

fn tone_from_state(failed: bool) -> impl IntoElement {
    let variant = if failed {
        AlertVariant::Error
    } else {
        AlertVariant::Success
    };
    Alert::new("job-result", "The nightly job has finished.").with_variant(variant)
}
```

### Sizes

The alert takes the kit's shared sizes through the `Sizable` trait.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::alert::Alert;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            Alert::info("size-xs", "Tiny print.")
                .xsmall()
                .title("Extra small"),
        )
        .child(
            Alert::info("size-sm", "Compact print.")
                .small()
                .title("Small"),
        )
        .child(Alert::info("size-md", "Regular print.").title("Medium"))
        .child(
            Alert::info("size-lg", "Roomy print.")
                .large()
                .title("Large"),
        )
}
```

### Closable alerts

Giving the alert an `on_close` handler shows a close button in its corner.
The handler runs when the button is pressed; hiding the alert is up to you.

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn dismissible() -> impl IntoElement {
    Alert::info(
        "tip-shortcuts",
        "Press the slash key to search from anywhere.",
    )
    .title("Tip")
    .on_close(|_event, _window, _cx| {
        println!("tip dismissed");
    })
}
```

### Banner mode

`banner` turns the alert into a full-width strip. Banners leave out the
title and show only the message.

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn banners() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(Alert::info("strip-info", "A new release is rolling out today.").banner())
        .child(Alert::success("strip-ok", "Your account is verified.").banner())
        .child(Alert::warning("strip-warn", "Read-only mode starts at noon.").banner())
        .child(Alert::error("strip-err", "Payments are offline right now.").banner())
}
```

### Custom icons

`icon` replaces the icon that comes with the tone. Any `IconName` works.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn with_icon() -> impl IntoElement {
    Alert::new("standup", "The design review moved to Thursday morning.")
        .title("Schedule change")
        .icon(IconName::Calendar)
}
```

### With Markdown content

The message can be rich text: pass the result of `markdown` to render
lists, emphasis and links inside the alert.

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

fn rich_message() -> impl IntoElement {
    Alert::warning(
        "quota",
        markdown(
            "You have used **92%** of this month's quota.\n\
             - Archive old projects\n\
             - Remove unused uploads",
        ),
    )
    .title("Quota nearly reached")
}
```

### Conditional visibility

`visible(false)` renders nothing, so the alert can stay in your layout code
while a flag decides whether it shows.

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn offline_notice(offline: bool) -> impl IntoElement {
    Alert::warning("offline", "Changes will upload when you reconnect.")
        .title("You are offline")
        .visible(offline)
}
```

## API Reference

- [`Alert`]: the callout, with its tone, icon, title, message and close
  handler.
- [`AlertVariant`]: the tone: `Default`, `Info`, `Success`, `Warning` or
  `Error`.

[`Alert`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/alert.rs
[`AlertVariant`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/alert.rs

## Examples

### Form validation errors

Line breaks in a plain message are kept, which is enough for a short list
of problems.

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn signup_errors() -> impl IntoElement {
    Alert::error(
        "signup-errors",
        "Fix these fields to continue:\n\
         - Choose a display name\n\
         - Use a work email address",
    )
    .title("Check the form")
}
```

### Success notification

```rust
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn saved() -> impl IntoElement {
    Alert::success(
        "prefs-saved",
        "Your notification preferences are up to date.",
    )
    .title("Saved")
    .on_close(|_, _, _| {})
}
```

### System status banner

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

fn outage_banner() -> impl IntoElement {
    Alert::warning(
        "outage",
        "Search may be slow while we move the index to new servers this evening.",
    )
    .banner()
    .large()
}
```

### Closing from a view

Inside a view, keep the visibility in a field and flip it from the close
handler with `cx.listener`.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::alert::Alert;
use isonomic_ui::*;

struct UpdateNotice {
    shown: bool,
}

impl Render for UpdateNotice {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Alert::info("new-build", "Version 4.2 is ready to install.")
            .title("Update ready")
            .icon(IconName::ArrowDown)
            .visible(self.shown)
            .on_close(cx.listener(|this, _event, _window, cx| {
                this.shown = false;
                cx.notify();
            }))
    }
}
```

### Multi-line content with formatting

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::alert::Alert;
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

fn sign_in_alert() -> impl IntoElement {
    Alert::error(
        "new-sign-in",
        markdown(
            "**A new device signed in** to your account.\n\n\
             - Device: a tablet\n\
             - When: twenty minutes ago\n\n\
             Not you? [Reset your password](https://example.com/reset) now.",
        ),
    )
    .title("Sign-in check")
    .icon(IconName::TriangleAlert)
}
```
