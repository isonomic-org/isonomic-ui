# MessageScroller

A virtual list of rows of any height, with the scrolling behaviour a
conversation needs: it follows the newest row as rows arrive, holds the
reader's place when older history is inserted above, scrolls to any row on
request, and tells the surrounding view when the reader has left the end.

Your application keeps the messages, their ids, what counts as unread, how a
row looks, the composer and the empty or error screens. The scroller keeps
only the virtual list's bookkeeping and an optional "jump to latest" button.
Each scroller has one state entity.

## Import

```rust
use std::time::Duration;

use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::component::{ActiveTheme as _, Sizable as _, button::ButtonVariants as _};
use isonomic_ui::{ListOffset, StyleRefinement};
```

## Create state and choose the starting position

Create the state next to the vector of messages it describes. The
constructor takes the entity's own context, because the list's scroll
handler notifies the entity once the list has finished with it. Observe the
state so the view redraws when the reader scrolls:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

struct Thread {
    posts: Vec<SharedString>,
    scroller: Entity<MessageScrollerState>,
}

impl Thread {
    fn new(posts: Vec<SharedString>, cx: &mut Context<Self>) -> Self {
        let scroller = cx.new(|cx| MessageScrollerState::new(posts.len(), cx));
        cx.observe(&scroller, |_, _, cx| cx.notify()).detach();
        Self { posts, scroller }
    }
}
```

A new state follows the tail, which is right for a live conversation. To
open a saved thread or a link at a particular message, find its index once
the data is in place and scroll there:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn open_at(ids: &[u64], wanted: u64, scroller: &Entity<MessageScrollerState>, cx: &mut App) {
    let row = ids
        .iter()
        .position(|id| *id == wanted)
        .unwrap_or(ids.len().saturating_sub(1));
    scroller.update(cx, |state, cx| {
        state.reset(ids.len(), cx);
        state.scroll_to_item(row, cx);
    });
}
```

The state saves no scroll offset of its own. Keep the message id or index in
your application and turn it back into an index after loading. `reset` sets
the row count and goes back to following the tail; call `scroll_to_item`
after it to start somewhere else.

`scroll_to_item` lines the row's top edge up with the viewport's top edge.
To return a reader to the exact pixel, keep what `logical_scroll_top`
returned when they left and hand it to `scroll_to_offset`:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn leave(scroller: &Entity<MessageScrollerState>, cx: &App) -> ListOffset {
    scroller.read(cx).logical_scroll_top()
}

fn come_back(
    scroller: &Entity<MessageScrollerState>,
    rows: usize,
    place: ListOffset,
    cx: &mut App,
) {
    scroller.update(cx, |state, cx| {
        state.reset(rows, cx);
        state.scroll_to_offset(place, cx);
    });
}
```

When rows were inserted or removed before `place.item_ix` in the meantime,
shift the index by that many first.

## Short transcripts

A transcript shorter than the viewport sits at the top, and the empty space
is below it. A longer transcript scrolls, and keeps up with new rows at the
bottom, as usual.

## Render rows and an empty state

`MessageScroller::new` takes an id, the state and a renderer called with a
row index. Only the rows in and near the viewport are rendered, so the
closure runs for those alone.

```rust
use std::rc::Rc;

use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::*;

struct Post {
    id: u64,
    text: SharedString,
}

fn transcript(posts: Rc<Vec<Post>>, scroller: &Entity<MessageScrollerState>) -> impl IntoElement {
    MessageScroller::new(
        "support-thread",
        scroller.clone(),
        move |row, _window, _cx| match posts.get(row) {
            Some(post) => div()
                .id(("post", post.id))
                .min_w_0()
                .child(post.text.clone())
                .into_any_element(),
            None => div().into_any_element(),
        },
    )
    .w_full()
    .h(px(420.))
}
```

The row id above is your own. The scroller keeps no map from index to id;
the id only lets a row keep its own element state when the data changes.

A state with no rows is allowed, but the scroller draws nothing in its
place. Show the empty, loading or error screen from the view around it and
mount the scroller once there is something to scroll:

```rust
use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::*;

fn body(
    posts: Vec<SharedString>,
    scroller: &Entity<MessageScrollerState>,
    nothing_yet: impl IntoElement,
) -> AnyElement {
    if posts.is_empty() {
        return nothing_yet.into_any_element();
    }
    MessageScroller::new("thread", scroller.clone(), move |row, _, _| {
        posts.get(row).cloned().unwrap_or_default()
    })
    .into_any_element()
}
```

Keeping the empty screen apart from the scroll region lets it offer a real
next step, such as a button to start a conversation.

## Append, streaming, and follow-tail behavior

Change your data and the row count in the same step. Appending while the
reader is at the end keeps the newest row in view; appending after they
scrolled up leaves them where they are and brings up the jump button.

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn receive(
    posts: &mut Vec<SharedString>,
    text: SharedString,
    scroller: &Entity<MessageScrollerState>,
    cx: &mut App,
) {
    posts.push(text);
    scroller.update(cx, |state, cx| {
        state.append(1, cx);
    });
}
```

A streamed reply grows a row without adding one. Extend the text, then ask
for that row to be measured again:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn stream_into(
    replies: &mut [String],
    row: usize,
    chunk: &str,
    scroller: &Entity<MessageScrollerState>,
    cx: &mut App,
) {
    replies[row].push_str(chunk);
    scroller.update(cx, |state, cx| {
        state.remeasure_items(row..row + 1, cx);
    });
}
```

`remeasure_items` keeps the row the reader is anchored to while it measures
the rows in the range. After a change that can move many heights at once, a
new width, font or theme, call `remeasure`. When a stream starts a new
message instead of growing one, `append(1, cx)` it first, and remeasure it
later if its height changes.

Two readers tell the surrounding view where the reader is:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn new_below_badge(scroller: &Entity<MessageScrollerState>, cx: &App) -> Option<&'static str> {
    let state = scroller.read(cx);
    (!state.is_following_tail() && state.is_scrolled_up()).then_some("New replies below")
}
```

`is_following_tail` is `true` while appended rows are followed.
`is_scrolled_up` is `true` once the reader has moved off the last rows and
there is content left below. Whether that becomes a badge, a count or a
toast is up to you.

To return to the newest row and follow again:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn back_to_latest(scroller: &Entity<MessageScrollerState>, cx: &mut App) {
    scroller.update(cx, |state, cx| state.scroll_to_end(cx));
}
```

Scrolling down to the end by hand also resumes following.

## Prepend earlier history

Put older records at the front of your vector and tell the state how many
arrived. `prepend` keeps the row the reader is looking at in place:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn load_older(
    posts: &mut Vec<SharedString>,
    older: Vec<SharedString>,
    scroller: &Entity<MessageScrollerState>,
    cx: &mut App,
) {
    let added = older.len();
    posts.splice(0..0, older);
    scroller.update(cx, |state, cx| {
        state.prepend(added, cx);
    });
}
```

For edits elsewhere in the list, `splice(range, count, cx)` replaces a
half-open range with `count` new rows. A range outside the current rows
returns `false` and changes nothing.

For a "Load earlier" button, keep the loading flag in your view, fetch the
rows, splice them in and then call `prepend`. Avoid `reset` for paging
through history: it jumps back to following the tail and drops the anchor.

## Unread and arbitrary navigation

Unread is your application's idea. Find the index of the first unread
message and scroll to it:

```rust
use isonomic_ui::component::message_scroller::MessageScrollerState;
use isonomic_ui::*;

fn first_unread(read: &[bool], scroller: &Entity<MessageScrollerState>, cx: &mut App) -> bool {
    let Some(row) = read.iter().position(|seen| !seen) else {
        return false;
    };
    scroller.update(cx, |state, cx| state.scroll_to_item(row, cx))
}
```

`scroll_to_item` returns `false` for an index past the end. It is the one
way to move: an unread marker, a search hit, a pinned message or a reply
target all become an index in your code first.

The state has no notion of turns, previews, visible ids or navigation by id.
Map your ids to indices yourself, with a lookup table if the list is long.

## Dynamic row heights and structural updates

Rows can hold wrapped text, attachments or streamed content, so their
heights differ. The list measures each row as it renders. Keep whatever
changes a row's height in the owning view and tell the state after each
change:

| Change | State operation |
| --- | --- |
| Rows added at the end | `append(count, cx)` |
| Rows added at the start | `prepend(count, cx)` |
| A range replaced or removed | `splice(range, count, cx)` |
| Known rows grew while streaming | `remeasure_items(range, cx)` |
| Width, font or theme changed | `remeasure(cx)` |
| A different conversation | `reset(item_count, cx)` |

Never change the length of your vector without the matching call. The
renderer gets only an index, so the data and the row count must agree on
every frame.

## Jump-to-latest controls

The jump button is on by default and shows once `is_scrolled_up` is true.
It is a round secondary icon button with a down arrow and a tooltip, and
pressing it calls `scroll_to_end`. Change its tooltip and how long it takes
to appear:

```rust
use std::time::Duration;

use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::*;

fn with_tooltip(scroller: &Entity<MessageScrollerState>) -> impl IntoElement {
    MessageScroller::new("log", scroller.clone(), |row, _, _| format!("Entry {row}"))
        .with_jump_button_label("Newest entries")
        .with_jump_button_transition(Duration::from_millis(320))
}
```

`Duration::ZERO` turns the fade off. With reduced motion turned on in the
system settings the button appears and disappears at once, whatever the duration.

`with_jump_button_style` is laid over the button's own style:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::*;

fn accent_jump(scroller: &Entity<MessageScrollerState>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    MessageScroller::new("log", scroller.clone(), |row, _, _| format!("Entry {row}"))
        .with_jump_button_style(
            StyleRefinement::default()
                .bg(theme.accent)
                .border_color(theme.accent)
                .text_color(theme.accent_foreground),
        )
}
```

For a different variant, size, icon or label, use
`with_jump_button_renderer`. It receives the configured `Button` and returns
one; the scroll action stays attached.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::button::ButtonVariants as _;
use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::*;

fn labelled_jump(scroller: &Entity<MessageScrollerState>) -> impl IntoElement {
    MessageScroller::new("log", scroller.clone(), |row, _, _| format!("Entry {row}"))
        .with_jump_button_renderer(|button| button.primary().xsmall().label("Latest"))
}
```

While it fades out, the button is disabled; a renderer should leave it that
way. Screen readers name the button from its `label`, while
`with_jump_button_label` sets only the tooltip, so give it a label in the
renderer when it needs a spoken name.

When your view has its own control, turn the built-in one off and build
yours with the two calls `is_scrolled_up` and `scroll_to_end`:

```rust
use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::*;

fn no_jump(scroller: &Entity<MessageScrollerState>) -> impl IntoElement {
    MessageScroller::new("log", scroller.clone(), |row, _, _| format!("Entry {row}"))
        .jump_button(false)
}
```

## Scrollbar and style slots

The root is `Styled`, and each region inside it takes a style of its own:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::message_scroller::{MessageScroller, MessageScrollerState};
use isonomic_ui::*;

fn styled_log(scroller: &Entity<MessageScrollerState>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    MessageScroller::new("log", scroller.clone(), |row, _, _| format!("Entry {row}"))
        .p_1()
        .bg(theme.secondary)
        .with_content_style(StyleRefinement::default().bg(theme.background))
        .with_list_style(StyleRefinement::default().px_6().py_3())
        .with_row_style(StyleRefinement::default().pb_4())
        .with_bottom_fade(theme.background)
        .scrollbar(false)
}
```

What each one reaches:

- `Styled` methods style the outer element that holds the viewport.
- `with_content_style` styles the viewport, which holds the list and the
  scrollbar.
- `with_list_style` styles the list itself. Its padding, `px_3` and `py_2`
  by default, is moved onto the rows: the side padding onto every row, the
  top onto the first and the bottom onto the last, so the scroll range
  always reaches the end.
- `with_row_style` styles the wrapper of every row. By default each row but
  the last has `pb_8` below it as the gap between rows.
- `scrollbar(false)` hides the scrollbar; the list still scrolls with the
  wheel and keyboard.
- `with_bottom_fade(color)` fades the bottom edge into a colour, so a half
  visible row blends into the surface instead of being cut through. It appears
  only once the reader has moved off the last rows. Pass the colour of the surface
  behind the scroller; there is no fade by default.

Take custom colours from the theme, such as `background`, `secondary`,
`border` and `foreground`. Padding that belongs to the screen around the
transcript, next to a header or composer, belongs in that screen; list and
row styles are for what every row shares.

## Virtualization, accessibility, and application boundaries

The scroller hands layout, height measurement, anchoring and overdraw to the
GPUI list. Only rows near the viewport are rendered, so keep the renderer
quick and free of side effects: no network calls and no edits to your data
while it runs.

For keyboard and screen reader users:

- Place the scroller in a parent that has a definite height and
  `min_h_0()`, so it has a region to scroll and can take wheel and keyboard
  input.
- The viewport has the log role, so assistive technology treats new rows as
  additions to a running record.
- Give rows readable text and your own stable ids; an index is not a label.
- Give the jump button a visible label when it must be announced by name;
  its tooltip is extra help, not a name.
- Put "Load earlier", retry, the composer and unread controls outside the
  list as real buttons or links.
- Keep empty, loading and error screens understandable without animation or
  the scrollbar.

The scroller deliberately has no separate provider, viewport, content or
item pieces: the GPUI list already gives those layers, and the renderer is
the item boundary. Turns, previews, visible ranges and ids differ from
product to product and live in your model around it.

## API reference

### `MessageScrollerState`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(usize, &mut Context<Self>)` | follows the tail | Creates the state for the current row count. |
| `item_count` | returns `usize` | current count | The number of rows the list knows. |
| `is_scrolled_up` | returns `bool` | `false` | Whether the reader has moved off the last rows, with more below. |
| `is_following_tail` | returns `bool` | `true` | Whether appended rows are followed. |
| `logical_scroll_top` | returns `ListOffset` | first row | The first visible row and the offset into it. |
| `reset` | `(usize, cx)` | follows the tail again | Replaces the row count and starts over. |
| `splice` | `(Range<usize>, usize, cx) -> bool` | none | Replaces a range of rows; `false` when the range is invalid. |
| `append` | `(usize, cx) -> bool` | none | Adds rows at the end. |
| `prepend` | `(usize, cx) -> bool` | none | Adds rows at the start and keeps the anchor. |
| `remeasure` | `(cx)` | none | Measures every row again. |
| `remeasure_items` | `(Range<usize>, cx) -> bool` | none | Measures some rows again; `false` when the range is invalid. |
| `scroll_to_item` | `(usize, cx) -> bool` | none | Scrolls to a row; `false` past the end. |
| `scroll_to_offset` | `(ListOffset, cx) -> bool` | none | Restores a saved position to the pixel. |
| `scroll_to_end` | `(cx)` | none | Goes to the newest row and follows again. |

### `MessageScroller`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id, Entity<MessageScrollerState>, FnMut(usize, &mut Window, &mut App) -> impl IntoElement)` | scrollbar and jump button on | Creates the scroller. |
| `scrollbar` | `bool` | `true` | Shows or hides the scrollbar. |
| `jump_button` | `bool` | `true` | Shows or hides the jump button. |
| `with_jump_button_label` | `impl Into<SharedString>` | `"Jump to latest"` | The jump button's tooltip. |
| `with_content_style` | `StyleRefinement` | empty | Styles the viewport and scrollbar. |
| `with_list_style` | `StyleRefinement` | `px_3`, `py_2` | Styles the list; its padding moves onto the rows. |
| `with_row_style` | `StyleRefinement` | `pb_8` between rows | Styles every row wrapper. |
| `with_jump_button_style` | `StyleRefinement` | themed secondary button | Laid over the jump button's style. |
| `with_jump_button_renderer` | `FnOnce(Button) -> Button` | none | Adjusts the jump button; pressing it still scrolls to the end. |
| `with_jump_button_transition` | `Duration` | 200 ms | The jump button's fade in and out. |
| `with_bottom_fade` | `impl Into<Hsla>` | off | Fades the bottom edge into the given colour. |
| `Styled` methods | GPUI styles | full size, clipped | Styles the outer element. |
