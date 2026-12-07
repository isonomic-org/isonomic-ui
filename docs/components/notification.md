# Notification

Short messages that slide into a corner of the window to report what just
happened, then leave on their own after a few seconds. A notification can
carry a type (info, success, warning, error), a title, an action button or
content of your own, and the same notification can be sent to the system's
notification center as well.

## Import

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::notification::{
    Notification, NotificationDelivery, NotificationSettings, NotificationType,
};
```

## Usage

### Where notifications render

The window's `Root` draws the notification layer for you. Open windows with
`isonomic_ui::open_window`, or wrap your top view in `Root::new`; your own
views never draw the layer, they only push notifications to the window.

```rust
use isonomic_ui::component::Root;
use isonomic_ui::*;

struct Editor;

impl Render for Editor {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child("Untitled document")
    }
}

fn open_editor(cx: &mut App) {
    isonomic_ui::init(cx);
    let opened = cx.open_window(WindowOptions::default(), |window, cx| {
        let editor = cx.new(|_| Editor);
        cx.new(|cx| Root::new(editor, window, cx))
    });
    opened.expect("the editor window opens");
}
```

### Basic notification

`push_notification` comes from the `WindowExt` trait. It takes a plain
string, or a `Notification` built with its methods.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::notification::Notification;
use isonomic_ui::*;

fn copied(window: &mut Window, cx: &mut App) {
    window.push_notification("Link copied to the clipboard.", cx);
}

fn exported(window: &mut Window, cx: &mut App) {
    window.push_notification(Notification::new().message("Report exported as CSV."), cx);
}
```

### Notification types

The type picks the icon and its color. Pass a `(NotificationType, text)`
pair, or use the `info`, `success`, `warning` and `error` constructors.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::notification::{Notification, NotificationType};
use isonomic_ui::*;

fn announce(window: &mut Window, cx: &mut App) {
    window.push_notification(
        (NotificationType::Info, "Two people are viewing this file."),
        cx,
    );
    window.push_notification(Notification::success("Invoice sent to the client."), cx);
    window.push_notification(Notification::warning("Your trial ends in three days."), cx);
    window.push_notification(Notification::error("The upload was interrupted."), cx);
}
```

### Notification with a title

A title sits above the message in a stronger weight. `with_type` sets the
type on a notification built with `new`.

```rust
use isonomic_ui::component::notification::{Notification, NotificationType};

fn backup_done() -> Notification {
    Notification::new()
        .title("Backup complete")
        .message("All 1,204 photos are stored safely.")
        .with_type(NotificationType::Success)
}
```

### Auto-hide

Notifications hide after five seconds by default. `autohide(false)` keeps
one on screen until it is closed.

```rust
use isonomic_ui::component::notification::Notification;

fn sticky() -> Notification {
    Notification::new()
        .message("This stays until you close it.")
        .autohide(false)
}

fn fleeting() -> Notification {
    Notification::new()
        .message("This goes away by itself.")
        .autohide(true)
}
```

Hovering the stack, or tabbing into it, holds the countdown; it carries
on once the pointer and focus are gone. It keeps running while the
window is in the background, so for a message that must not be missed turn
auto-hide off or send it to the system as well.

### Placement

Notifications appear at the top right unless you say otherwise. Change the
default for every notification in the theme, or place one notification on
its own. Each placement keeps its own stack.

```rust
use isonomic_ui::component::Theme;
use isonomic_ui::component::notification::Notification;
use isonomic_ui::*;

fn use_bottom_right(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.notification.placement = Anchor::BottomRight
    });
}

fn placed_alone() -> Notification {
    Notification::info("Sync finished.").placement(Anchor::BottomLeft)
}
```

The placements are `Anchor::TopLeft`, `TopCenter`, `TopRight`,
`LeftCenter`, `RightCenter`, `BottomLeft`, `BottomCenter` and
`BottomRight`.

### With an action button

`action` builds a button at the end of the notification. A notification
with an action does not hide by itself. Inside the button's handler,
`dismiss` closes the notification.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::notification::Notification;

fn offline() -> Notification {
    Notification::error("The server did not answer.")
        .title("You are offline")
        .action(|_, _, cx| {
            Button::new("reconnect")
                .primary()
                .label("Reconnect")
                .on_click(cx.listener(|notification, _, window, cx| {
                    println!("reconnecting");
                    notification.dismiss(window, cx);
                }))
        })
}
```

### Clickable notifications

`on_click` makes the whole notification pressable. Pressing it closes the
notification and runs the callback.

```rust
use isonomic_ui::component::notification::Notification;

fn new_comment() -> Notification {
    Notification::new()
        .title("New comment")
        .message("Ana replied to your note on page 4.")
        .on_click(|_event, _window, _cx| {
            println!("open the comment");
        })
}
```

### Custom content

`content` renders any element of your own below the title and message,
for example formatted text.

```rust
use isonomic_ui::component::notification::Notification;
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

const RELEASE_NOTES: &str = "**Version 4.1**\n\n- Faster search\n- Dark charts";

fn whats_new() -> Notification {
    Notification::new()
        .title("Updated")
        .content(|_, _, _| markdown(RELEASE_NOTES).into_any_element())
}
```

### Unique notifications

Give a notification an id when you need to replace it or take it away
later, such as for a long task or a lasting warning. `id::<T>()` uses a
local type as the id; `id1::<T>(key)` adds a key so one type can stand for
several notifications. Pushing again with the same id replaces the one on
screen, and `remove_notification` or `remove_notification1` closes it.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::notification::Notification;
use isonomic_ui::*;

struct Maintenance;
struct ImportJob;

fn warn_maintenance(window: &mut Window, cx: &mut App) {
    window.push_notification(
        Notification::warning("Editing pauses at 22:00 for ten minutes.")
            .id::<Maintenance>()
            .autohide(false),
        cx,
    );
}

fn report_import(job: &'static str, window: &mut Window, cx: &mut App) {
    window.push_notification(
        Notification::error("Some rows could not be read.")
            .id1::<ImportJob>(job)
            .title("Import failed"),
        cx,
    );
}

fn maintenance_over(window: &mut Window, cx: &mut App) {
    window.remove_notification::<Maintenance>(cx);
    window.remove_notification1::<ImportJob>("march-ledger", cx);
}
```

### System notification

A notification can also go to the operating system's notification center.
`NotificationDelivery` picks where it goes: `InApp` (the default),
`System`, or `InAppAndSystem`. The `system()` and `in_app_and_system()`
methods set it in one call, and the theme holds the default for all.

```rust
use isonomic_ui::component::Theme;
use isonomic_ui::component::notification::{Notification, NotificationDelivery};
use isonomic_ui::*;

fn render_done() -> Notification {
    Notification::success("Your video is ready to share.")
        .title("Render finished")
        .system()
}

fn deliver_everywhere(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.notification.delivery = NotificationDelivery::InAppAndSystem
    });
}
```

The operating system shows the title as its heading and the message as
its text; with neither, nothing is posted there. A second push under one
id swaps the posted copy, and `remove_notification` or
`clear_notifications` takes it back. When the in-app copy hides by itself,
the system copy stays in the notification center.

A click on the copy in the center brings the window forward, closes the
in-app copy if there is one, and runs `on_click`. With `System` delivery
there is no in-app copy, so `on_close` never runs.

`isonomic_ui::init` registers the app-wide handler for system notification
responses; do not register another one after it, as only one is kept.
Notifications your application posts directly are left alone.

| Platform | Requirement | Taking back |
| --- | --- | --- |
| macOS | Ship as an `.app` bundle installed somewhere like `/Applications`; nothing shows under plain `cargo run`. The first post asks the user for permission, and a refusal is remembered | Yes |
| Windows | Set an identity with `cx.set_app_identity` while the app starts | Yes |
| Linux | A desktop notification daemon must be running | No; notices age out |

## Examples

### Form validation error

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::notification::Notification;

fn signup_errors() -> Notification {
    Notification::error("Three fields need your attention.")
        .title("Cannot create the account")
        .action(|_, _, cx| {
            Button::new("show-fields")
                .outline()
                .label("Show fields")
                .on_click(cx.listener(|notification, _, window, cx| {
                    notification.dismiss(window, cx);
                }))
        })
}
```

### File upload progress

Push a sticky notification when the upload starts, then push again with
the same id to turn it into the result.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::notification::Notification;
use isonomic_ui::*;

struct Upload;

fn upload_started(window: &mut Window, cx: &mut App) {
    window.push_notification(
        Notification::info("Sending site-plan.pdf…")
            .id::<Upload>()
            .title("Uploading")
            .autohide(false),
        cx,
    );
}

fn upload_finished(window: &mut Window, cx: &mut App) {
    window.push_notification(
        Notification::success("site-plan.pdf is in the shared folder.")
            .id::<Upload>()
            .title("Uploaded"),
        cx,
    );
}
```

### System status updates

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::notification::Notification;

fn degraded_service() -> Notification {
    Notification::warning("Card payments may be slow for the next hour.")
        .title("Payment provider issues")
        .action(|_, _, cx| {
            Button::new("status-page")
                .link()
                .label("Status")
                .on_click(cx.listener(|notification, _, window, cx| {
                    println!("open the status page");
                    notification.dismiss(window, cx);
                }))
        })
}
```

### Batch operation results

```rust
use isonomic_ui::component::notification::Notification;
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

const SUMMARY: &str = "**Renamed:** 88 files\n\n**Skipped:** 4 files (read only)";

fn rename_summary() -> Notification {
    Notification::success("The rename finished with a few skips.")
        .title("Bulk rename")
        .content(|_, _, _| markdown(SUMMARY).into_any_element())
        .autohide(false)
}
```

### Interactive confirmation

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::notification::Notification;

struct DraftReminder;

fn keep_draft() -> Notification {
    Notification::new()
        .id::<DraftReminder>()
        .title("Draft not sent")
        .message("Your reply to the supplier is still a draft.")
        .action(|_, _, cx| {
            Button::new("send-draft")
                .primary()
                .label("Send")
                .on_click(cx.listener(|notification, _, window, cx| {
                    println!("sending the draft");
                    notification.dismiss(window, cx);
                }))
        })
        .on_click(|_, _, _| println!("open the draft"))
}
```

## Overview

Notifications are pushed from anywhere you have a window, stack in a
corner, fold behind each other and fan out while the pointer is over them.

## When to use

- A quick confirmation after an action: saved, copied, sent, archived
- Background work the person started and wants to hear back about, such as
  an export, a sync or an upload
- Problems that do not block the screen, such as a sync that failed and can
  be tried again later

## When not to use

- Form errors: show them beside the field
- Anything that must be read or decided: use a dialog or an inline alert
- Long progress with detail: a progress panel or tracker suits it better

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

Push notifications from your view's event handlers, not while rendering.
Here a save handler reports its result, keyed by document so two saves do
not pile up.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::notification::Notification;
use isonomic_ui::*;

struct SaveResult;

struct Document {
    name: SharedString,
}

impl Document {
    fn saved(&mut self, outcome: Result<(), String>, window: &mut Window, cx: &mut Context<Self>) {
        let notification = match outcome {
            Ok(()) => Notification::success(format!("{} is saved.", self.name)),
            Err(reason) => Notification::error(reason).title("Saving failed"),
        };
        window.push_notification(notification.id1::<SaveResult>(self.name.clone()), cx);
    }
}
```

## More examples

### Updating a notification by id

Push with an id you already used and the notification on screen is
replaced in place, with its timer started again.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::notification::Notification;
use isonomic_ui::*;

struct Sync;

fn sync_progress(done: usize, total: usize, window: &mut Window, cx: &mut App) {
    let note = if done < total {
        Notification::info(format!("{done} of {total} folders synced.")).autohide(false)
    } else {
        Notification::success("Everything is up to date.")
    };
    window.push_notification(note.id::<Sync>().title("Sync"), cx);
}
```

## API Reference

### NotificationSettings

The defaults for every notification live in `cx.theme().notification`.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `placement` | `Anchor` | `TopRight` | Where the stack sits; a notification can override it. |
| `margins` | `Edges<Pixels>` | 16 px, below the title bar | Distance of the stack from the window edges. |
| `max_items` | `usize` | `10` | How many notifications show at once. |
| `width` | `Pixels` | 356 px | Width of every notification. |
| `delivery` | `NotificationDelivery` | `InApp` | Where notifications go unless one says otherwise. |

### Notification

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` / `info` / `success` / `warning` / `error` | `impl Into<SharedString>` | none | Creates a notification, with a type for the typed constructors. |
| `message` | `impl Into<SharedString>` | none | The body text. |
| `title` | `impl Into<SharedString>` | none | A stronger line above the message. |
| `with_type` | `NotificationType` | none | `Info`, `Success`, `Warning` or `Error`; sets the icon. |
| `icon` | `impl Into<Icon>` | none | An icon of your own for an untyped notification. |
| `id::<T>` / `id1::<T>` | type, `impl Into<ElementId>` | random | Identity used to replace or remove it. |
| `placement` | `Anchor` | theme | Overrides the stack it joins. |
| `delivery` / `system` / `in_app_and_system` | `NotificationDelivery` | theme | Where it is delivered. |
| `autohide` | `bool` | `true` | Hides after five seconds. |
| `action` | `Fn(&mut Notification, &mut Window, &mut Context<Notification>) -> Button` | none | A button at the end; turns auto-hide off. |
| `content` | `Fn(&mut Notification, &mut Window, &mut Context<Notification>) -> AnyElement` | none | Your own element below the text. |
| `on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Makes the notification pressable; pressing closes it. |
| `on_close` | `Fn(&mut Window, &mut App)` | none | Runs however it closes: the close button, a middle click, auto-hide, a press or your code. |
| `dismiss` | method | none | Closes it from inside an action. |

`WindowExt` adds `push_notification`, `remove_notification::<T>`,
`remove_notification1::<T>(key)`, `clear_notifications` and
`notifications` to the window.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves into the stack, which fans it out and pauses the timers, then through the action and close buttons |
| `Enter` or `Space` | Presses the focused action or close button |

## Accessibility

- Every notification has the alert role, so assistive technology reads it
  out when it appears
- The close button is named "Close"
- With the pointer resting on the stack, or focus inside it, the countdown
  holds, so nothing vanishes mid-read

## More accessibility

- The icon only repeats the type; the title and message say what happened
- A middle click closes a notification as well as the close button

## Motion

- New notifications slide in from the edge they are anchored to and fade
  in; earlier ones step behind, slightly smaller, with just an edge showing
- Pointing at the stack or focusing it spreads the cards into a column,
  each gliding to its own spot
- Closing fades a notification and slides it back toward its edge while
  the rest of the stack closes the gap

## Responsive behavior

- Notifications are 356 px wide by default; set `width` in the theme to
  change it
- The stack stays inside the window and leaves room for the title bar
- Colors and shadows follow the active theme, light or dark

## Implementation notes

- Every window opened through `Root` can show notifications; push them from
  event handlers, never while rendering
- Use one id and push again to move a notification from "working" to
  "done" instead of stacking two
- A title should be short; the message carries the specifics

## Related

- [Toast queue](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/toast_queue.rs):
  short notices with an Undo action, drawn wherever you place them
- [Notice stack](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/notice_stack.rs):
  announcements stacked behind each other, read one at a time
- [Alert](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/alert.rs):
  a message that stays in the page
