# Terminal output

`TerminalOutput` shows one shell command and everything it printed, both
while it is still running and after it ends. The header carries the command,
the folder it ran in and a pill with its state and elapsed time; the footer
counts the lines and offers copy and stop.

## Installation

Add both crates to your application. The panel lives in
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

Your view keeps the run: push a `TerminalLine` for each chunk the process
writes, keep the elapsed time yourself, and render the panel again. Error
lines come from `TerminalLine::error`, quieter notes from
`TerminalLine::info`. While the reader stays at the bottom the output
follows new lines; once they scroll up it holds still and a "Jump to
latest" button appears when more lines arrive.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::terminal_output::{RunStatus, TerminalLine, TerminalOutput};

struct BuildRun {
    lines: Vec<TerminalLine>,
    status: RunStatus,
    exit_code: Option<i32>,
    elapsed: Duration,
}

impl BuildRun {
    fn print(&mut self, chunk: &str, is_error: bool, cx: &mut Context<Self>) {
        self.lines.push(if is_error {
            TerminalLine::error(chunk.to_string())
        } else {
            TerminalLine::new(chunk.to_string())
        });
        cx.notify();
    }

    fn finish(&mut self, code: i32, cx: &mut Context<Self>) {
        self.status = if code == 0 {
            RunStatus::Succeeded
        } else {
            RunStatus::Failed
        };
        self.exit_code = Some(code);
        cx.notify();
    }
}

impl Render for BuildRun {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let run = cx.entity();
        let mut panel = TerminalOutput::new("build-run", "cargo build --release")
            .cwd("~/projects/ledger")
            .lines(self.lines.clone())
            .status(self.status)
            .time(self.elapsed)
            .on_stop(move |_window, cx| {
                run.update(cx, |this, cx| this.finish(130, cx));
            })
            .on_copy(|text, _window, _cx| {
                println!("copied {} bytes of output", text.len());
            });
        if let Some(code) = self.exit_code {
            panel = panel.exit_code(code);
        }
        panel
    }
}
```

A finished run needs no callbacks. Without an exit code, success reads as
"Exit 0" and failure as "Exit 1".

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::terminal_output::{RunStatus, TerminalLine, TerminalOutput};

fn failed_migration() -> impl IntoElement {
    TerminalOutput::new("migrate", "sqlx migrate run")
        .lines(vec![
            TerminalLine::info("Applying 3 pending migrations"),
            TerminalLine::new("20261201_accounts.sql ok"),
            TerminalLine::error("20261203_invoices.sql: column \"total\" already exists"),
        ])
        .status(RunStatus::Failed)
        .exit_code(2)
        .time(Duration::from_millis(1840))
        .max_height(px(160.))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>)` | none | The panel's id and the command it shows. Starts as running. |
| `cwd` | `impl Into<SharedString>` | none | The folder the command ran in, under the command. |
| `lines` | `Vec<TerminalLine>` | empty | The lines printed so far. Error lines are tinted and marked. |
| `status` | `RunStatus` | `Running` | `Running`, `Succeeded` or `Failed`; sets the pill and its icon. |
| `exit_code` | `i32` | none | The code shown once the run ends; without it 0 or 1 is shown. |
| `time` | `Duration` | zero | Elapsed or final time. Your view keeps it and renders again to count up. |
| `max_height` | `impl Into<Pixels>` | `280px` | Height after which the output scrolls. |
| `on_stop` | `Fn(&mut Window, &mut App)` | none | Adds a Stop button for as long as the run lasts. End the process here. |
| `on_copy` | `Fn(&str, &mut Window, &mut App)` | none | Receives every printed line, joined, once copying to the clipboard succeeds. |

The panel also implements `Styled`, so width and margins can be set on it.
The module exports helpers that produce the text the panel itself shows:

```rust
use std::time::Duration;

use isonomic_ui_extra::terminal_output::{
    RunStatus, TerminalLine, format_duration, plain_text, status_text,
};

fn summary(lines: &[TerminalLine], status: RunStatus, elapsed: Duration) -> String {
    format!(
        "{} after {}: {} lines\n{}",
        status_text(status, None),
        format_duration(elapsed),
        lines.len(),
        plain_text(lines)
    )
}
```

[`TerminalOutput`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/terminal_output.rs
