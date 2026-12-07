# Evaluation case grid

The results of one evaluation run as a grid of small squares, one per test
case, each marked pass, fail, regressed or improved against the baseline.
Picking a square opens the case below the grid with what went in, what was
expected and what actually came out.

## Installation

Add the kit and its extra components to your application. The grid lives in
the `isonomic-ui-extra` crate.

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

Build an `EvaluationCase` per case from your run, in run order, and hand them
to [`EvaluationCaseGrid`] with the suite name. A baseline pass rate adds the
change beside the headline rate. `compare` switches to the compare view:
baseline against candidate bars per metric, above the regressed cases.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::evaluation_case_grid::{
    CaseStatus, EvaluationCase, EvaluationCaseGrid, EvaluationMetric,
};

fn cases() -> Vec<EvaluationCase> {
    vec![
        EvaluationCase::new("date-iso", CaseStatus::Pass).score(1.0),
        EvaluationCase::new("date-relative", CaseStatus::Regressed)
            .score(0.2)
            .input("Convert 'next Tuesday' from 2026-03-04")
            .expected("2026-03-10")
            .actual("2026-03-03")
            .reason("Counted backwards instead of forwards."),
        EvaluationCase::new("timezone-shift", CaseStatus::Improved).score(0.9),
        EvaluationCase::new("leap-year", CaseStatus::Running),
        EvaluationCase::new("week-number", CaseStatus::Pending),
    ]
}

fn run_grid() -> impl IntoElement {
    EvaluationCaseGrid::new("dates", "date-parsing", cases())
        .label("parser v3 against v2")
        .baseline_pass_rate(0.8)
        .on_select(|ix, case, _window, _cx| println!("case {ix}: {}", case.name()))
}

fn run_compare() -> impl IntoElement {
    EvaluationCaseGrid::new("dates-compare", "date-parsing", cases())
        .label("parser v3 against v2")
        .baseline_pass_rate(0.8)
        .compare(vec![
            EvaluationMetric::new("Exact match", 0.8, 0.84),
            EvaluationMetric::new("Median time", 410., 365.)
                .lower_is_better()
                .format(|ms| format!("{ms:.0} ms")),
        ])
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `EvaluationCaseGrid::new` | `(id, suite, Vec<EvaluationCase>)` | required | The suite and its cases in run order. |
| `label` | `impl Into<SharedString>` | none | What is compared, shown beside the suite name. |
| `baseline_pass_rate` | `f64` | none | The baseline's pass rate, 0 to 1, for the change beside the headline rate. |
| `compare` | `Vec<EvaluationMetric>` | grid view | Switches to the compare view, with a pair of bars for each measure above the cases that slipped. |
| `filter` | `CaseFilter` | `CaseFilter::All` | The filter the grid starts on. Cases that do not match dim rather than vanish, so the grid keeps its shape. |
| `on_filter` | `Fn(CaseFilter, &mut Window, &mut App)` | none | Runs when another filter is picked. |
| `on_select` | `Fn(usize, &EvaluationCase, &mut Window, &mut App)` | none | Runs when a case is clicked or opened with Enter. Arrow keys move between cells, twelve to a row. |

The grid also takes `Styled` methods for its outer box. A case and a metric
are built like this:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `EvaluationCase::new` | `(name, CaseStatus)` | required | `Pending`, `Running`, `Pass`, `Fail`, `Regressed` or `Improved`. |
| `EvaluationCase::score` | `f64` | none | The grader's score, 0 to 1. |
| `EvaluationCase::input` / `expected` / `actual` | `impl Into<SharedString>` | none | The texts shown when the case is opened. |
| `EvaluationCase::reason` | `impl Into<SharedString>` | none | Why the grader scored it this way. |
| `EvaluationMetric::new` | `(label, baseline: f64, candidate: f64)` | higher is better | One measure compared between the two runs. |
| `EvaluationMetric::lower_is_better` | none | off | For time, cost and other measures where less wins. |
| `EvaluationMetric::format` | `Fn(f64) -> String` | plain number | How a value is written, such as with a unit. |

Starting on the failures and reacting when the reader changes filter:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::evaluation_case_grid::{CaseFilter, EvaluationCase, EvaluationCaseGrid};

fn failures_first(cases: Vec<EvaluationCase>) -> impl IntoElement {
    EvaluationCaseGrid::new("nightly", "unit-conversion", cases)
        .label("nightly")
        .filter(CaseFilter::Failed)
        .on_filter(|filter, _window, _cx| println!("now showing {}", filter.words()))
}
```

[`EvaluationCaseGrid`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/evaluation_case_grid.rs
