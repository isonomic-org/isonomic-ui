# Run window

Shows when an agent is allowed to run, as a bar along a ruler of hours, with the
agent's avatar inside it and a thin line for the current time. Drag the block
to move the window, or drag its grips to change when it starts and ends.

## When to use

- Setting when an agent may work, such as a nightly reindex, a sync slot or
  a calm period with no outreach, so people can shift it themselves
- A dashboard card beside other agent cards, with the time line moving
  along as the day goes on

## When not to use

- A list of the runs coming up: use a schedule or a timeline
- How far along one run is: use a progress bar or a run timeline

## Installation

The run window lives in the `isonomic-ui-extra` crate, next to the kit it is
built on.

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

All times are minutes from midnight. Give the card a ruler range and the
window's start and end; keep the window in your view and update it from
`on_change`, which also makes the window movable.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_window::RunWindow;

struct SyncSlot {
    start: u32,
    end: u32,
}

impl Render for SyncSlot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        RunWindow::new("crm-sync", (6 * 60, 12 * 60), self.start, self.end)
            .title("CRM sync")
            .agent("sync-agent", "Record keeper")
            .label("Sync")
            .now(7 * 60 + 25)
            .on_change(move |start, end, _, cx| {
                view.update(cx, |this, cx| {
                    this.start = start;
                    this.end = end;
                    cx.notify();
                });
            })
            .on_action("Details", |_window, _cx| println!("open the sync settings"))
    }
}
```

The window is kept inside the ruler, snapped to the step and at least two
steps long, whatever you pass in.

## Examples

### Read-only

Leave out `on_change` and the window cannot be moved; its grips and arrow
keys do nothing, so the card only reports the slot.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_window::RunWindow;

fn report_slot(now: u32) -> impl IntoElement {
    RunWindow::new("report-slot", (13 * 60, 18 * 60), 15 * 60, 16 * 60 + 30)
        .title("Weekly report")
        .agent("report-agent", "Analyst")
        .label("Report")
        .now(now)
}
```

### Quarter-hour steps

`step` sets what the window snaps to, here 15 minutes. A ruler may run past
midnight: its labels wrap round the clock, so 22:00 to 06:00 is
`(22 * 60, 30 * 60)`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_window::RunWindow;

fn overnight(start: u32, end: u32) -> impl IntoElement {
    RunWindow::new("reindex", (22 * 60, 30 * 60), start, end)
        .title("Search reindex")
        .agent("indexer", "Indexer")
        .label("Reindex")
        .step(15)
        .on_change(|start, end, _, _| println!("reindex from {start} to {end}"))
}
```

## API reference

### RunWindow

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, (u32, u32), u32, u32)` | none | The ruler range and the window's start and end, in minutes from midnight. |
| `now` | `u32` | none | The current time, drawn as a thin line on the ruler. |
| `on_change` | `Fn(u32, u32, &mut Window, &mut App)` | none | Makes the window movable and reports its new start and end. |
| `step` | `u32` | `5` | Snapping interval, in minutes. |
| `agent` | `(impl Into<SharedString>, impl Into<SharedString>)` | none | The agent's id and name; its avatar and name sit in the window. |
| `label` | `impl Into<SharedString>` | `"Run"` | Name of the job, written below the ruler next to the window's length. |
| `title` | `impl Into<SharedString>` | `"Run window"` | The heading of the card, after a calendar icon. |
| `on_action` | `(impl Into<SharedString>, Fn(&mut Window, &mut App))` | none | A button at the top right with this label. |
| `Styled` methods | GPUI styles | none | Width, margin and other styles of the card. |

The time helpers are public too: `clock(510)` gives `"08:30"`, `span(90)`
gives `"1h 30m"`, `status` writes the line under the ruler, and `settle`
and `nudge` apply the same snapping and limits as the card.

## Keyboard interactions

| Key | What it does |
| --- | --- |
| `Tab` | Focus steps through the bar, the start grip, the end grip, then the action button. |
| `Left` or `Right` | With the bar focused: shifts it one step. With a grip focused: shifts only that edge. Holding `Shift` makes each press 30 minutes. |

## Accessibility

- The window and both grips are sliders named by their times, such as
  "Run window, 09:00 to 10:00", "Start, 09:00" and "End, 10:00"
- Below the ruler, one plain line of text gives the length and the timing:
  "starts in 40m", "running, 20m left" or "ended"

## Motion

- The window glides to each new place, and the time line moves along the
  ruler as `now` changes
- While the window is running, a light sweeps over the part behind the time
  line and the agent's avatar gently pulses

## Responsive behavior

- The card grows to at most 420 px wide
- Ticks follow the length of the ruler: every 15 minutes up to four hours,
  every hour up to twelve, and every three hours beyond
- Colours come from the active theme, so light and dark themes need no extra
  work

## Implementation notes

- A short window shows its start and end as one label, such as
  "23:50–00:00"; times near the ends of the ruler lean inwards so they stay
  inside the card
- The ruler always spans at least ten minutes
- The window's colour runs from the theme's red to its yellow

## Related

- [Agent time split](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_time_split.rs):
  where an agent's time went
- [Source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/run_window.rs)
  of the run window
