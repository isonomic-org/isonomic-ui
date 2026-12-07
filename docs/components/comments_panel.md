# Comments panel

A sidebar feed of comments on one piece of work. Tabs narrow the feed to
questions or to edits, a menu sorts it and shows or hides resolved
comments, and a composer at the bottom posts new ones. A comment that
starts with `/edit` is a request an assistant can carry out, so it gets a
Run edit button that shows the edit running and then applied.

## When to use

- A comments sidebar beside a document, a design or a record
- Working with an assistant that applies the changes people ask for with
  `/edit`

## When not to use

- One conversation where people answer each other in nested replies:
  the comment thread fits it better

## Installation

The panel lives in the `isonomic-ui-extra` crate, next to the kit.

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

The panel is a view. Create it with the person who writes new comments,
add the comments you already have, and subscribe to `CommentsPanelEvent`.
When Run edit is pressed, carry out the edit and call `finish_edit`.

```rust
use std::time::{Duration, Instant};

use isonomic_ui::*;
use isonomic_ui_extra::comments_panel::{
    CommentAuthor, CommentsPanel, CommentsPanelEvent, PanelComment,
};

struct SpecReview {
    panel: Entity<CommentsPanel>,
    _events: Subscription,
}

impl SpecReview {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let an_hour_ago = Instant::now() - Duration::from_secs(3600);
        let lena = CommentAuthor::new("Lena Okafor").tint(hsla(0.08, 0.7, 0.55, 1.0));
        let panel = cx.new(|cx| {
            CommentsPanel::new(CommentAuthor::new("Sam Reyes"), window, cx)
                .title("Spec comments")
                .closable(true)
                .comment(PanelComment::new(
                    "c1",
                    lena.clone(),
                    an_hour_ago,
                    "Should the export run nightly or on demand?",
                ))
                .comment(PanelComment::new(
                    "c2",
                    lena,
                    Instant::now(),
                    "/edit shorten the summary to two sentences",
                ))
        });
        let events = cx.subscribe(
            &panel,
            |_this, panel, event: &CommentsPanelEvent, cx| match event {
                CommentsPanelEvent::RunEdit(comment) => {
                    let id = comment.id().clone();
                    panel.update(cx, |panel, cx| panel.finish_edit(&id, cx));
                }
                CommentsPanelEvent::Added(comment) => println!("posted {}", comment.text()),
                CommentsPanelEvent::Resolved(id, done) => println!("{id} resolved: {done}"),
                CommentsPanelEvent::Close => println!("panel closed"),
            },
        );
        Self {
            panel,
            _events: events,
        }
    }
}

impl Render for SpecReview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.)).h_full().child(self.panel.clone())
    }
}
```

## API reference

### CommentsPanel

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `CommentsPanel::new` | `(CommentAuthor, &mut Window, &mut Context<Self>)` | none | An empty panel; new comments are written by this author. |
| `title` | `impl Into<SharedString>` | `"Comments"` | The heading at the top. |
| `comment` | `PanelComment` | none | Starts the feed with a comment; call once per comment. |
| `closable` | `bool` | `false` | Shows a close button in the heading. |
| `push` | `(PanelComment, &mut Context<Self>)` | | Adds a comment later, such as one from someone else. |
| `finish_edit` | `(&str, &mut Context<Self>)` | | Marks a running edit as applied. |
| `comments` | `fn(&self) -> &[PanelComment]` | | The comments as they stand. |

### PanelComment and CommentAuthor

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PanelComment::new` | `(id, CommentAuthor, Instant, text)` | none | A comment; text that starts with `/edit` becomes a runnable edit. |
| `PanelComment::resolved` | `bool` | `false` | Starts the comment resolved. |
| `PanelComment::edit_request` | `fn(&self) -> Option<&str>` | | The edit asked for, without the prefix. |
| `CommentAuthor::new` | `impl Into<SharedString>` | none | An author; their initials stand in for a picture. |
| `CommentAuthor::tint` | `impl Into<Hsla>` | theme | The colour of their initials circle. |

### CommentsPanelEvent

| Variant | When |
| --- | --- |
| `Added(PanelComment)` | A comment was posted from the composer. |
| `RunEdit(PanelComment)` | Run edit was pressed; call `finish_edit` when it is done. |
| `Resolved(SharedString, bool)` | A comment was resolved, or opened again. |
| `Close` | The close button was pressed. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the tabs, the sort menu, the comments' buttons and the composer. |
| `Enter` | Posts the comment written in the composer. |

## Accessibility

- The filters are tabs and the edits tab counts the edits still open
- Sorting and showing resolved comments are checked items in a menu
- Resolve is a button named "Resolve" or "Open again", so its state is
  read out in words

## Motion

- Run edit swaps to a running state and then to applied; resolved comments
  fade back so open ones stand out
- Times such as "5min ago" refresh on their own while the panel is open

## Responsive behavior

- The panel fills the width and height you give it, so it fits any
  sidebar
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Comment thread](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/comment_thread.rs):
  one comment with its replies
- [Recommendation card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/recommendation_card.rs):
  a suggestion to accept, with alternatives
