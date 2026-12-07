# Negotiation range card

Shows where an offer stands against the market and against your own three
numbers. Comparable offers are stacked as columns of dots, one dot each,
with lines marking your walk-away, your target and your ask, a bold line
for the offer on the table, and a sentence that says how good the offer
is.

## Installation

The negotiation range card lives in the `isonomic-ui-extra` crate, next to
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

Pass the comparable market values and the offer on the table, then your
walk-away, target and ask with `marks`. The card draws the spread, the
three lines and the offer, a bar under the plot naming each stretch, and a
readout such as "Workable, short of target" with how far the offer is from
each mark and how much of the market it beats.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::negotiation_range_card::{NegotiationRangeCard, compact};

struct RentReview {
    picked: SharedString,
}

fn nearby_rents() -> Vec<f64> {
    vec![
        1_850., 1_900., 1_950., 1_950., 2_000., 2_050., 2_050., 2_100., 2_100., 2_150., 2_200.,
        2_250., 2_300., 2_400., 2_600.,
    ]
}

impl Render for RentReview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let review = cx.entity();
        let euros = |amount: f64| format!("\u{20ac}{}", compact(amount));
        div()
            .child(
                NegotiationRangeCard::new("rent", "Flat on Kastanienallee", nearby_rents(), 2_080.)
                    .subtitle("Asking rents within a kilometre")
                    .marks(1_950., 2_150., 2_300.)
                    .band(100.)
                    .unit("listings")
                    .format(euros)
                    .on_select(move |from, to, count, _, cx| {
                        review.update(cx, |this, cx| {
                            this.picked =
                                format!("{} to {}: {count} listings", euros(from), euros(to))
                                    .into();
                            cx.notify();
                        })
                    }),
            )
            .child(self.picked.clone())
    }
}
```

When you are the one paying, lower is better. `side(Side::Buying)` flips
the reading, so the walk-away is the highest number and the ask the
lowest:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::negotiation_range_card::{NegotiationRangeCard, Side};

fn van_quote(quotes: Vec<f64>) -> impl IntoElement {
    NegotiationRangeCard::new("van", "Removal van quote", quotes, 640.)
        .subtitle("You are paying: lower is better")
        .side(Side::Buying)
        .marks(720., 600., 540.)
        .unit("quotes")
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, title, Vec<f64>, offer: f64)` | none | The card's id, its title, the comparable market values and the offer on the table. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `marks` | `(walk_away: f64, target: f64, ask: f64)` | the market's 25th, 60th and 85th percentiles | Your three numbers. The ask is the anchor you open with. |
| `side` | `Side` | `Side::Selling` | `Selling` when higher is better for you, `Buying` when lower is. |
| `band` | `f64` | about a sixteenth of the range | How wide one column of the market is. |
| `unit` | `impl Into<SharedString>` | `"offers"` | What one market value is called, in the plural, for the band readout. |
| `format` | `Fn(f64) -> String` | `compact` | How an amount is written, such as with a currency sign. |
| `on_select` | `Fn(f64, f64, usize, &mut Window, &mut App)` | none | Runs with a band's start, end and count when it is pointed at or stepped to with the arrow keys. |
| `Styled` methods | `StyleRefinement` | none | Width, margins and the like on the card. |

The reading the card shows is available as plain functions, so you can
reuse it elsewhere, such as in an assistant's reply:

```rust
use isonomic_ui_extra::negotiation_range_card::{Side, Standing, share_beaten, standing};

fn verdict(market: &[f64], offer: f64) -> String {
    let where_it_lands: Standing = standing(offer, 1_950., 2_150., 2_300., Side::Selling);
    let beaten = share_beaten(market, offer, Side::Selling);
    format!(
        "{}: beats {:.0}% of the market",
        where_it_lands.headline(),
        beaten * 100.
    )
}
```

- `standing(offer, walk_away, target, ask, side)` returns a `Standing`:
  `PastWalkAway`, `ShortOfTarget`, `AtTarget` or `AtAsk`, each with a
  `headline()` for the readout and a `spoken()` phrase for screen readers.
- `share_beaten(values, offer, side)` is the share of the market the offer
  does better than, from 0 to 1.
- `band_edges`, `band_counts`, `compact` and `gap_words` are the helpers
  the card uses to cut the market into columns and to write amounts and
  distances.

Source: [`negotiation_range_card.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/negotiation_range_card.rs)
