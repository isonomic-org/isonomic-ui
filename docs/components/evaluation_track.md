# Evaluation track

`EvaluationTrack` shows several evaluation runs racing round an oval. Each
run has a lane and a marker that laps the track as the run works through
its passes over the test set, carrying its place so the race reads at a
glance. The infield names the leader, or the run you picked, and a
standings table beside the track lists every run with its lap, its score
and its gap to the leader.

## Installation

Add both crates to your application. The track lives in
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

Build the track on every render from the progress your evaluation harness
reports. A run's progress is counted in laps: 1.75 means one full pass and
three quarters of the next. Runs are ranked by progress, and a run that
reaches the number of laps has finished.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::evaluation_track::{EvaluationTrack, TrackRun};

struct Candidate {
    name: SharedString,
    cases_done: u32,
    pass_rate: f32,
}

struct SuiteRace {
    candidates: Vec<Candidate>,
    cases_per_lap: u32,
    picked: Option<usize>,
}

impl Render for SuiteRace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let per_lap = self.cases_per_lap.max(1) as f32;
        let subtitle = format!("{} candidates, 4 passes", self.candidates.len());
        EvaluationTrack::new("suite-race", "Regression suite", 4)
            .subtitle(subtitle)
            .score_label("Pass rate")
            .runs(self.candidates.iter().map(|candidate| {
                TrackRun::new(
                    candidate.name.clone(),
                    candidate.cases_done as f32 / per_lap,
                )
                .score(format!("{:.1}%", candidate.pass_rate * 100.))
            }))
            .on_select(move |run, _window, cx| {
                view.update(cx, |this, cx| {
                    this.picked = run;
                    cx.notify();
                })
            })
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `EvaluationTrack::new` | `(id, title, laps: usize)` | none | A track for a race of this many laps, at least one. The title heads the card. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `run` | `TrackRun` | none | Adds one run; its position in the list breaks exact ties. |
| `runs` | `impl IntoIterator<Item = TrackRun>` | none | Adds several runs at once. |
| `score_label` | `impl Into<SharedString>` | `"Score"` | The heading of the standings' score column. |
| `on_select` | `Fn(Option<usize>, &mut Window, &mut App)` | none | Runs with the index of the run picked on the track, in the table or with the arrow keys, or `None` when it is let go. |
| `TrackRun::new` | `(name, progress: f32)` | none | A run that has covered `progress` laps. |
| `TrackRun::score` | `impl Into<SharedString>` | none | The run's score so far, written as you want it shown. |
| `TrackRun::color` | `impl Into<Hsla>` | the chart colours in turn | The colour of its marker and lane. |
| `Styled` methods | `StyleRefinement` | none | Size and place the card like any other element. |

The standings are worked out by a public function, so you can show the same
order elsewhere:

```rust
use isonomic_ui_extra::evaluation_track::{Standing, gap_label, lap_label, standings};

fn leader_line(progress: &[f32], laps: usize) -> Option<String> {
    let table: Vec<Standing> = standings(progress);
    let first = table.first()?;
    let lap = lap_label(progress[first.run], laps);
    let next = table
        .get(1)
        .map(|line| gap_label(line.gap))
        .unwrap_or_default();
    Some(format!(
        "Run {} leads, {lap}; next is {next}",
        first.run + 1
    ))
}
```

Runs level on progress share a place. Gaps read "Leader", "+0.42 laps" or
"+1.00 lap". Up to six lanes are drawn; further runs share the outer lane.
Focus the track and use the arrow keys to step through the standings,
`Home` and `End` to jump, and `Escape` to let go. Markers glide to their new
place when progress changes, and simply jump there when reduced motion is
turned on.
