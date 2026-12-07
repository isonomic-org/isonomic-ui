# Version score timeline

Every version you shipped, placed on a time axis at the evaluation score it
shipped with. A step line holds each score until the next release, drops
past a tolerance stand out as regressions, rollbacks draw an arc back to
the version they restored, and a dashed target line shows the bar to clear.

## Overview

One chart with a header, a step line over a score axis, a dot per version
and a readout underneath. Regressions take the danger colour, rollbacks are
hollow rings, and pointing at a version or stepping to it with the arrow
keys reads its score, its change from the version before and its note.
With nothing picked, the readout shows the latest version.

## Installation

The version score timeline lives in the `isonomic-ui-extra` crate, next to
the kit itself.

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

Build the versions from your release history, oldest first, and handle
`on_select` to open the version the reader picks.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::version_score_timeline::{ShippedVersion, VersionScoreTimeline};

struct Release {
    tag: SharedString,
    day: f64,
    date: SharedString,
    eval: f64,
    change: SharedString,
    reverts: Option<SharedString>,
}

fn release_history(releases: &[Release]) -> impl IntoElement {
    let versions = releases
        .iter()
        .map(|release| {
            let version = ShippedVersion::new(
                release.tag.clone(),
                release.day,
                release.date.clone(),
                release.eval,
            )
            .note(release.change.clone());
            match &release.reverts {
                Some(earlier) => version.restores(earlier.clone()),
                None => version,
            }
        })
        .collect();
    VersionScoreTimeline::new("support-bot", "Answer quality", versions)
        .subtitle("Support assistant, prompt releases this quarter")
        .target(0.9, "Release bar")
        .tolerance(0.01)
        .format(|score| format!("{:.0}%", score * 100.))
        .on_select(|version, _window, _cx| println!("open {}", version.name))
}
```

For a score where less is better, such as an error rate, add
`lower_is_better()` so that a rise counts as the regression:

```rust
use isonomic_ui_extra::version_score_timeline::{ShippedVersion, VersionScoreTimeline};

fn error_rate() -> VersionScoreTimeline {
    let versions = vec![
        ShippedVersion::new("r40", 0., "1 Jun", 2.4),
        ShippedVersion::new("r41", 3., "4 Jun", 1.9).note("Retries on time-outs"),
        ShippedVersion::new("r42", 8., "9 Jun", 3.1).note("New parser"),
    ];
    VersionScoreTimeline::new("errors", "Failed requests (%)", versions)
        .lower_is_better()
        .tolerance(0.2)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `VersionScoreTimeline::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<ShippedVersion>)` | none | An id, the title, and the versions oldest first. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `target` | `(f64, impl Into<SharedString>)` | none | A score to hold, drawn as a dashed line with its label. |
| `tolerance` | `f64` | `0.0` | How far a score may slip before it counts as a regression; with 0 any drop does. |
| `lower_is_better` | none | higher is better | Treats a rise as the worse direction. |
| `format` | `Fn(f64) -> String` | one decimal | How scores are written in the readout and on the axis. |
| `on_select` | `Fn(&ShippedVersion, &mut Window, &mut App)` | none | Called with the version the reader points at or steps to. |

The timeline also implements `Styled`, so width and margins work as on any
element.

`ShippedVersion` describes one release:

```rust
use isonomic_ui_extra::version_score_timeline::ShippedVersion;

fn rollback() -> ShippedVersion {
    // `at` is any steady scale, such as days since the first release:
    // only the spacing between versions matters.
    ShippedVersion::new("v3.1", 21., "12 Sep", 0.91)
        .restores("v3.1")
        .note("Back to v3.1 after the summariser change")
}
```

- A rollback is marked as such even when its score also dropped
- The module exports the rules it draws with: `deltas` gives each
  version's change from the one before, `mark` returns a `VersionMark` of
  `Release`, `Regression` or `Rollback`, and `signed` writes a change with
  its sign
- The chart is announced as a group with the number of versions,
  regressions and rollbacks, and the readout as a status that speaks the
  picked version
- When the reader moves between versions, the guide line glides to the
  new one

Source: [`version_score_timeline.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/version_score_timeline.rs)
