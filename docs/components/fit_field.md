# Fit field

A round field that places candidates around a centre by how well they fit.
The disc is cut into one sector per category, each candidate sits in its own
category's sector, and the higher the overall score the closer to the middle
it lands, so the strongest fits gather at the centre. Dashed rings mark the
score thresholds, and picking a candidate on the field, in the ranked list
beside it or with the arrow keys shows how each criterion adds up to the
score.

## Installation

Add the kit and its extra components to your application. The fit field
lives in the `isonomic-ui-extra` crate.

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

Hand the field your categories, the criteria you score on with their
weights, and one `Candidate` per entry with a score from 0 to 100 for each
criterion. The overall score is the weighted mean, and `on_select` reports
the id of whichever candidate the reader picks.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::fit_field::{Candidate, Criterion, FitField};

struct Vendor {
    id: &'static str,
    name: &'static str,
    region: usize,
    price: f64,
    support: f64,
    security: f64,
}

fn vendor_shortlist(vendors: &[Vendor]) -> impl IntoElement {
    let candidates = vendors
        .iter()
        .map(|vendor| {
            Candidate::new(
                vendor.id,
                vendor.name,
                vendor.region,
                [vendor.price, vendor.support, vendor.security],
            )
        })
        .collect();
    FitField::new(
        "vendors",
        "Hosting vendors",
        vec!["Europe".into(), "Americas".into(), "Asia Pacific".into()],
        vec![
            Criterion::new("Price", 2.),
            Criterion::new("Support", 1.),
            Criterion::new("Security", 3.),
        ],
        candidates,
    )
    .subtitle(format!(
        "{} vendors, ranked by weighted score",
        vendors.len()
    ))
    .on_select(|id, _window, _cx| {
        println!("open the profile of {id}");
    })
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FitField::new` | `(id, title, Vec<SharedString>, Vec<Criterion>, Vec<Candidate>)` | none | The element id, the header title, the categories clockwise from the top, the criteria and the candidates. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `thresholds` | `Vec<Threshold>` | strong fit at 80, possible fit at 60 | The dashed rings, each with the least score inside it and a name; sorted highest first. |
| `on_select` | `Fn(&SharedString, &mut Window, &mut App)` | none | Called with the candidate's id when it is picked on the field, in the list or with the arrow keys. |
| `Styled` methods | `StyleRefinement` | none | Width, margins and other layout set on the outer card. |

Each candidate and criterion is a small value type, and the helper
`overall` gives the same weighted score the field draws:

```rust
use isonomic_ui_extra::fit_field::{Candidate, Criterion, Threshold, overall};

fn scoring() -> (Vec<Criterion>, Candidate, Threshold, f64) {
    let criteria = vec![Criterion::new("Reach", 1.), Criterion::new("Cost", 1.)];
    // Category 0, one score from 0 to 100 per criterion.
    let candidate = Candidate::new("north", "North depot", 0, [72., 64.]);
    let strong = Threshold::new(75., "Strong fit");
    let total = overall(&candidate.scores, &criteria);
    (criteria, candidate, strong, total)
}
```

The source of the field is in
[`fit_field.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/fit_field.rs).
