# Isonomic mark

The Isonomic mark: four people, each an arm and a head, a quarter turn
apart. `IsonomicMark` draws it still at any size, in the theme's foreground,
so it follows the light and dark appearances. `IsonomicMarkIntro` plays its
intro once and ends on the still mark.

The intro, "Converge", runs 90 frames at 60 a second, a second and a half.
The four swing in one after another, lock together, then the whole mark
pulls in tight and settles. Under reduced motion the intro shows the still
mark at once.

## Import

```rust
use isonomic_ui_extra::isonomic_mark::{IsonomicMark, IsonomicMarkIntro};
```

## Usage

### The still mark

```rust
use isonomic_ui::*;
use isonomic_ui_extra::isonomic_mark::IsonomicMark;

fn corner_mark() -> impl IntoElement {
    IsonomicMark::new().size(px(20.))
}
```

### The intro, playing once

It plays once each time it is mounted. Give it a new id to play it again
while it stays on screen.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::isonomic_mark::IsonomicMarkIntro;

fn welcome_mark() -> impl IntoElement {
    IsonomicMarkIntro::new("welcome-mark").size(px(120.))
}
```

### Timing the intro yourself

To hold a first screen until the intro ends, or to let someone skip it,
draw an `IsonomicMark` at a frame and drive the frame from the time since
the intro began:

- `intro_duration` is how long the intro runs.
- `frame_at` turns the time so far into a frame.
- `progress` takes a share from 0 to 1.

The last frame is the still mark, so skipping is showing the mark at
`LAST_FRAME`.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::isonomic_mark::{IsonomicMark, LAST_FRAME, frame_at, intro_duration};

fn mark_since(started: Duration, skipped: bool) -> impl IntoElement {
    let frame = if skipped { LAST_FRAME } else { frame_at(started) };
    IsonomicMark::new().size(px(120.)).frame(frame)
}

fn first_screen_done(started: Duration) -> bool {
    started >= intro_duration()
}
```

### Another ink

```rust
use isonomic_ui::*;
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui_extra::isonomic_mark::IsonomicMark;

fn quiet_mark(cx: &App) -> impl IntoElement {
    IsonomicMark::new().color(cx.theme().muted_foreground)
}
```

## Notes

- `rotation` turns the whole mark, for instance while it moves from the
  middle of a first screen into a corner.
- The mark fills a square `size` across, or the smaller side of a box a
  caller's style reshapes. While the people swing in during the intro,
  they reach outside that square; leave room around it.
- The keyframes are the mark's own. The swing and the pull use the kit's
  cubic easing, `base::animation::cubic_bezier`.
