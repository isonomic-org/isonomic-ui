# Findings feed

Several workers checking the same thing at once, shown calmly: each worker
gets a single row with its current step and how many of its checks are
done, and whatever they turn up lands in a short feed underneath, newest
first, with its severity, the worker that found it and where.

## When to use

- A group of agents or jobs audits, reviews or verifies something side by
  side, and people want to keep an eye on it without reading every log.
- Security passes, code reviews, test suites, data quality checks: any
  work that produces findings while it is still running.

## When not to use

- When the point is who started which worker: show the run as a tree.
- When the order in time is the point: lay the work out on lanes or a
  waterfall instead.

## Installation

The feed lives in the `isonomic-ui-extra` crate, which builds on
`isonomic-ui`. Add both to your application.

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

`FindingsFeed` is a plain element: build it in `render` from your current
state, adding one `worker` per row and one `finding` per result. A worker
counts as finished once its done count reaches its total.

```rust
use std::time::{Duration, Instant};

use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::findings_feed::{Finding, FindingWorker, FindingsFeed, Severity};

fn release_review() -> impl IntoElement {
    let now = Instant::now();
    let minutes_ago = |m: u64| now.checked_sub(Duration::from_secs(m * 60)).unwrap_or(now);
    FindingsFeed::new("release-review")
        .title("Release review")
        .worker(
            FindingWorker::new("deps", "Dependencies", 14, 14)
                .icon(IconName::Folder)
                .step("Reading the lock file"),
        )
        .worker(
            FindingWorker::new("secrets", "Secrets", 31, 52)
                .icon(IconName::Eye)
                .step("Scanning configuration"),
        )
        .finding(
            Finding::new(
                "s-1",
                "Token committed in a test fixture",
                Severity::Critical,
                "secrets",
                minutes_ago(2),
            )
            .location("tests/fixtures/env.toml:4"),
        )
        .finding(Finding::new(
            "d-1",
            "Two versions of the same parser",
            Severity::Note,
            "deps",
            minutes_ago(9),
        ))
}
```

## API reference

### FindingsFeed

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FindingsFeed::new` | `impl Into<ElementId>` | none | Creates an empty feed; the id keys the worker filter and the clock. |
| `title` | `impl Into<SharedString>` | `"Checks"` | The heading in the top bar. |
| `worker` | `FindingWorker` | none | Adds a worker row: id, name, checks done and total, plus an optional `step` and `icon`. |
| `finding` | `Finding` | none | Adds a result; the feed lists the newest first. |
| `rows` | `usize` | `4` | The most findings the feed shows at a time; it grows to that height as they arrive. |
| `on_open` | `Fn(&Finding, &mut Window, &mut App)` | none | Runs when a finding is clicked; without it the rows are not buttons. |

The feed also takes `Styled` methods for its outer box, such as `w` or
`max_w`.

### Finding

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Finding::new` | id, title, `Severity`, worker id, `Instant` | none | A result, tied to the worker that found it and the moment it was found. |
| `location` | `impl Into<SharedString>` | none | Where it was found, such as a file and line. |
| `Severity` | `Critical`, `Warning`, `Note` | none | How much it matters, shown as a coloured square. |

The times next to each finding ("now", "40s", "3m") refresh on their own
every few seconds.

[`FindingsFeed`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/findings_feed.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the worker rows, then through the findings when they can be opened. |
| `Enter` / `Space` | On a worker, shows only that worker's findings, and pressing again shows all; on a finding, opens it. |

## Accessibility

- Every worker row is a button whose label gives its name, its progress and
  what it found; it reports itself as selected while its filter is on.
- Every finding carries a label with its severity in words, its title, the
  worker, the place and how long ago, so colour is never the only signal.
- Findings are buttons when `on_open` is set and list items otherwise.

## Responsive behavior

- Names, steps and locations are cut short with an ellipsis, so every row
  stays on one line in a narrow pane.
- Colours come from the active theme, so the feed follows light and dark
  mode without extra work.

## Guides

- Keep worker names short and stable: they are what people scan for and
  what the filter is keyed on.
- Rebuild the feed from your state on each change and call `cx.notify()`;
  the feed itself only remembers which worker is picked.
- Use `on_open` to jump to the file or record behind a finding, so the feed
  stays a summary.

Here a view keeps the workers and results, adds to them as reports come in,
and opens a finding when it is clicked:

```rust
use std::time::Instant;

use isonomic_ui::*;
use isonomic_ui_extra::findings_feed::{Finding, FindingWorker, FindingsFeed, Severity};

struct Audit {
    checked: usize,
    findings: Vec<Finding>,
    opened: Option<SharedString>,
}

impl Audit {
    fn report(&mut self, title: &str, severity: Severity, cx: &mut Context<Self>) {
        self.checked += 1;
        let id = format!("ledger-{}", self.findings.len());
        let found = Finding::new(id, title.to_string(), severity, "ledger", Instant::now());
        self.findings.push(found);
        cx.notify();
    }
}

impl Render for Audit {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let worker = FindingWorker::new("ledger", "Ledger", self.checked, 40).step("Matching rows");
        let feed = self
            .findings
            .iter()
            .cloned()
            .fold(
                FindingsFeed::new("audit").rows(6).worker(worker),
                |feed, f| feed.finding(f),
            )
            .on_open(move |finding, _, cx| {
                let title = finding.title().clone();
                view.update(cx, |audit, cx| {
                    audit.opened = Some(title);
                    cx.notify();
                })
                .ok();
            });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(feed)
            .children(self.opened.clone())
    }
}
```
