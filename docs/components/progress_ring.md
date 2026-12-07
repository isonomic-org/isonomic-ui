# Progress ring

A circular indicator that fills as work completes, or circles while the
amount of work is not known. Use it beside a task, or in a tight row where a
bar would not fit.

## Usage

```rust
use isonomic_ui::*;
use isonomic_ui_extra::progress_ring::{ProgressRing, RingSize};

fn upload() -> impl IntoElement {
    ProgressRing::new("upload")
        .share(0.4)
        .size(RingSize::Large)
        .label("Uploading receipts, 10 of 24")
}
```

Give it a share from 0 to 1 and the ring fills clockwise from the top. The
large size prints the percent in the middle, and a finished ring turns to the
success colour. Leave the share out and a short arc circles instead, which
holds still when the system asks for less motion:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::progress_ring::ProgressRing;

fn syncing() -> impl IntoElement {
    ProgressRing::new("sync").label("Syncing the bank feed")
}
```

## Options

| Method | What it does |
|---|---|
| `ProgressRing::new` | A ring that circles until a share is set. |
| `share` | Fills the ring to this share, from 0 to 1. |
| `size` | `RingSize::Small` (16 px), `Medium` (28 px, the default) or `Large` (64 px). |
| `label` | Says what is happening, beside the ring. |

## Accessibility

The ring is exposed as a progress indicator, with its percent as the value
and its label, followed by the percent, as the name read out. Always give it
a `label` so it says what is in progress; without one a ring of unknown length
is read as "Working".
