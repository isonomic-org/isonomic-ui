# Comment thread

`CommentThread` is a single comment and its replies. People answer in a
field at the bottom; an assistant's replies can carry a status line that
folds open to list what it did, and while an answer is being prepared the
thread shows a working row.

## When to use

- One conversation pinned to a selection, a table cell or a line of text
- Reporting back what an assistant changed after someone asked it to

## When not to use

- A stream of many separate comments: use the comments panel

## Installation

Add both crates to your application. The thread lives in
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

The thread is an entity that emits `CommentThreadEvent::Reply` for every
reply. You decide whether the assistant answers: show the working row with
`set_working`, then add the answer with `push`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::comment_thread::{
    CommentThread, CommentThreadEvent, ThreadAuthor, ThreadMessage,
};

struct CellComments {
    thread: Entity<CommentThread>,
    _events: Subscription,
}

impl CellComments {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let me = ThreadAuthor::new("Priya");
        let helper = ThreadAuthor::assistant("Scout");
        let opening = ThreadMessage::new(
            "c1",
            me.clone(),
            "Can these totals use thousands separators?",
        );
        let thread = cx.new(|cx| {
            let mut thread = CommentThread::new(me, window, cx)
                .title("Cell B12")
                .messages([opening]);
            thread.set_assistant(helper.clone(), window, cx);
            thread
        });
        let events = cx.subscribe(&thread, move |_this: &mut Self, thread, event, cx| {
            if let CommentThreadEvent::Reply(text) = event
                && text.contains("@Scout")
            {
                let answer = ThreadMessage::new("a1", helper.clone(), "Done for the whole column.")
                    .status("Formatting changed")
                    .details(["Column B, rows 2 to 40", "Format: 1,234.00"]);
                thread.update(cx, |thread, cx| thread.push(answer, cx));
            }
        });
        Self {
            thread,
            _events: events,
        }
    }
}

impl Render for CellComments {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.)).child(self.thread.clone())
    }
}
```

## API Reference

### CommentThread

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `CommentThread::new` | `(ThreadAuthor, &mut Window, &mut Context<Self>)` | none | A thread in which the given author writes new replies. |
| `messages` | `impl IntoIterator<Item = ThreadMessage>` | empty | The messages the thread starts with. |
| `title` | `impl Into<SharedString>` | `"Comment"` | The heading at the top. |
| `closable` | `bool` | `false` | Shows a close button that emits `CommentThreadEvent::Close`. |
| `set_assistant` | `(ThreadAuthor, window, cx)` | none | The assistant that can answer; it is named in the working row and invited in the field's placeholder. |
| `push` | `(ThreadMessage, cx)` | none | Adds a message, such as the assistant's answer, and scrolls to it. |
| `set_working` | `(bool, cx)` | `false` | Shows the working row; replies cannot be sent meanwhile. |
| `CommentThreadEvent::Reply` | `SharedString` | none | A reply was posted, with its text. |
| `ThreadAuthor::new` / `assistant` | `impl Into<SharedString>` | none | A person, or an assistant. |
| `ThreadMessage::new` | `(id, ThreadAuthor, text)` | none | A message written now. |
| `ThreadMessage::created_at` | `SystemTime` | now | When it was written. |
| `ThreadMessage::status` | `impl Into<SharedString>` | none | A short line on what was done, such as "Edit finished". |
| `ThreadMessage::details` | `impl IntoIterator<Item = impl Into<SharedString>>` | empty | Lines revealed when the status line is opened. |

## More props

Answering takes a few steps, because the thread never calls your assistant
itself:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| subscribe | `cx.subscribe(&thread, ...)` | none | Hear every `Reply` and decide whether it needs an answer. |
| `set_working(true, cx)` | `bool` | `false` | Shows that an answer is on its way. |
| `push(answer, cx)` then `set_working(false, cx)` | `ThreadMessage` | none | Shows the answer and frees the reply field. |

[`CommentThread`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/comment_thread.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` | Posts the reply |
| `Tab` | Reaches the status lines, which open and close their details |

## Accessibility

- A status line with details reports whether it is expanded

## Motion

- The working row's text shimmers while the assistant prepares its answer,
  and a status line's details fold open under it

## Responsive behavior

- Colors come from the active theme, so light and dark themes work without
  extra setup

## Related

- [Comments panel](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/comments_panel.rs):
  a feed of comments with filters and resolve
- [Prompt composer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  a full message composer with modes, context and attachments
