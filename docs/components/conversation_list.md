# Conversation list

A column of past chats for the side of an assistant window. A search field
narrows it by title, pinned chats stay on top and the rest fall under
Today, Yesterday, Previous 7 days and Older. Every row opens its chat and
has a menu to pin, rename in place, archive or delete it, and a removal
can be undone for a few seconds before it is reported. Two variants ship:
the full sidebar and a compact list of titles.

## Installation

The list lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

The list is an entity: create it with `cx.new`, give it your chats and the
present moment in seconds since the epoch, and subscribe to its
`ConversationListEvent`s. Apply each change to your own records and hand
the new list back with `set_conversations`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::conversation_list::{
    Conversation, ConversationList, ConversationListEvent,
};

const NOON: i64 = 1_780_000_000;

struct Sidebar {
    chats: Vec<Conversation>,
    list: Entity<ConversationList>,
    _events: Subscription,
}

impl Sidebar {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let chats = vec![
            Conversation::new("trip", "Packing list for the coast", NOON - 600).pinned(true),
            Conversation::new("taxes", "Questions about the tax form", NOON - 7_200)
                .running(true),
            Conversation::new("garden", "Tomatoes splitting in July", NOON - 200_000),
        ];
        let list = cx.new(|cx| {
            ConversationList::new("history", chats.clone(), NOON, window, cx)
                .active("taxes")
                .utc_offset(-300)
        });
        let events = cx.subscribe(&list, Self::handle);
        Self {
            chats,
            list,
            _events: events,
        }
    }

    fn handle(
        &mut self,
        list: Entity<ConversationList>,
        event: &ConversationListEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            ConversationListEvent::Select(id) => {
                let id = Some(id.clone());
                list.update(cx, |list, cx| list.set_active(id, cx));
            }
            ConversationListEvent::Rename { id, title } => {
                if let Some(chat) = self.chats.iter_mut().find(|c| &c.id == id) {
                    chat.title = title.clone();
                }
            }
            ConversationListEvent::Pin { id, pinned } => {
                if let Some(chat) = self.chats.iter_mut().find(|c| &c.id == id) {
                    chat.pinned = *pinned;
                }
            }
            ConversationListEvent::Archive(id) | ConversationListEvent::Delete(id) => {
                self.chats.retain(|c| &c.id != id);
            }
            ConversationListEvent::New => {
                let fresh = Conversation::new("draft", "New chat", NOON);
                self.chats.insert(0, fresh);
            }
        }
        let chats = self.chats.clone();
        list.update(cx, |list, cx| list.set_conversations(chats, cx));
    }
}

impl Render for Sidebar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.list.clone()
    }
}
```

### Compact

`ListVariant::Compact` drops the search field and the group headings and
shows only titles in a narrower column. Hide the header's new-chat button
with `new_button(false)` when the page offers one elsewhere.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::conversation_list::{Conversation, ConversationList, ListVariant};

fn recent_titles(window: &mut Window, cx: &mut App) -> Entity<ConversationList> {
    let now = 1_780_000_000;
    let chats = vec![
        Conversation::new("a", "Weekly menu", now - 3_000),
        Conversation::new("b", "Bike gears slipping", now - 90_000),
    ];
    cx.new(|cx| {
        ConversationList::new("recent", chats, now, window, cx)
            .variant(ListVariant::Compact)
            .new_button(false)
    })
}
```

### Undo window and clock

Archiving or deleting hides the row at once and shows an undo line; the
event arrives only when the time runs out. `undo_window` changes that
time, and `set_now` moves the present so chats slide into older headings
as the day goes on.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::conversation_list::ConversationList;

fn slower_undo(list: ConversationList) -> ConversationList {
    list.undo_window(Duration::from_secs(10))
}

fn tick(list: &Entity<ConversationList>, now: i64, cx: &mut App) {
    list.update(cx, |list, cx| list.set_now(now, cx));
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ConversationList::new` | `(impl Into<ElementId>, Vec<Conversation>, i64, &mut Window, &mut Context<Self>)` | none | The id, the chats and the present moment in seconds since the epoch (UTC). |
| `active` | `impl Into<SharedString>` | none | The chat that is open; its row is marked as current. |
| `variant` | `ListVariant` | `Sidebar` | `Compact` shows titles only, without search or headings. |
| `utc_offset` | `i32` (minutes) | `0` | The reader's distance from UTC, so headings follow their own midnight. |
| `undo_window` | `Duration` | 5 seconds | How long an archive or delete can be taken back. |
| `new_button` | `bool` | `true` | Whether the header offers a new chat. |
| `set_conversations` | `Vec<Conversation>` | none | Replaces the chats; rows new to the list open with movement. |
| `set_active` | `Option<SharedString>` | none | Moves the current marker. |
| `set_now` | `i64` | none | Moves the present moment. |
| `start_rename` | `&SharedString` | none | Opens a chat's title for editing in its row. |
| `remove` / `undo` | `(&SharedString, Removal)` / none | none | Hides a chat and starts its undo time, or brings it back. |
| `pending_removal` | `Option<(&Conversation, Removal)>` | none | The chat waiting out its undo time. |

### Events

| Event | Description |
| --- | --- |
| `Select(id)` | A row was clicked or opened with Enter; Up, Down, Home and End move between rows. |
| `New` | The new-chat button was pressed. |
| `Rename { id, title }` | A title was edited in place: Enter or leaving the field saves, Escape cancels. |
| `Pin { id, pinned }` | A chat was pinned or unpinned from its menu. |
| `Archive(id)` / `Delete(id)` | The undo time for a removal is up. |

### Conversation

```rust
use isonomic_ui_extra::conversation_list::Conversation;

fn chat() -> Conversation {
    // id, title, last change in seconds since the epoch (UTC)
    Conversation::new("plans", "Weekend plans", 1_780_000_000)
        .pinned(false)
        // a spinner shows while a reply is being written
        .running(true)
}
```

The module also exposes `grouped`, `group_of`, `title_matches`,
`removal_text` and `step_row`, the pieces the list is built from. See the
[`ConversationList`] source.

[`ConversationList`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/conversation_list.rs
