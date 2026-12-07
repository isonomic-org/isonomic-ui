# Sender triage scatter

`SenderTriageScatter` is an assistant's answer to "which mail can I stop
getting?". Every sender is a dot: further right sends more, higher up is
opened more often. A zone over the plot picks the senders to act on, the
count under the plot says how many and how much mail they send, and a row
of buttons acts on all of them at once. The zone can be dragged, resized
from a corner, or drawn afresh on empty space.

## Installation

Add both crates to your application. The scatter lives in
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

Build a `Sender` from each mailing list your tool found, with its emails a
month and the share of them opened. Pass your own actions, or keep the
default Archive all and Unsubscribe, and run the matching tool from
`on_action`, which receives the action's id and the selected senders' ids.

```rust
use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::*;
use isonomic_ui_extra::sender_triage_scatter::{Sender, SenderTriageScatter, TriageAction, Zone};

struct MailingList {
    id: SharedString,
    from: SharedString,
    per_month: f64,
    opened: u32,
    received: u32,
}

fn cleanup_answer(lists: &[MailingList]) -> impl IntoElement {
    let senders = lists
        .iter()
        .map(|list| {
            let rate = f64::from(list.opened) / f64::from(list.received.max(1));
            Sender::new(list.id.clone(), list.from.clone(), list.per_month, rate)
        })
        .collect();
    SenderTriageScatter::new("mail-cleanup", "Newsletters to drop", senders)
        .subtitle("Last 90 days")
        .zone(Zone {
            left: 0.4,
            right: 1.,
            bottom: 0.,
            top: 0.15,
        })
        .actions(vec![
            TriageAction::new("digest", "Weekly digest", CatalogIcon::Calendar),
            TriageAction::new("unsubscribe", "Unsubscribe", CatalogIcon::Email).danger(),
        ])
        .on_zone_change(|zone, _window, _cx| println!("zone now {zone:?}"))
        .on_action(|action, ids, _window, _cx| {
            println!("run {action} for {} senders", ids.len());
        })
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SenderTriageScatter::new` | `(id, title, Vec<Sender>)` | none | Every sender, in any order; the title heads the card. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title, such as the period covered. |
| `zone` | `Zone` | right half, opened under 25% | Where the zone starts, as shares of the plot. Used the first time the scatter draws; after that the reader's zone is kept. |
| `actions` | `Vec<TriageAction>` | Archive all, Unsubscribe | The buttons that act on the selection. |
| `on_zone_change` | `Fn(&Zone, &mut Window, &mut App)` | none | Runs once a drag or a key press that moves or resizes the zone ends. |
| `on_action` | `Fn(&SharedString, &[SharedString], &mut Window, &mut App)` | none | Runs with the action's id and the ids of the senders in the zone. |
| `Styled` methods | `StyleRefinement` | none | Size and place the card like any other element. |

The values it takes and the helpers behind it:

```rust
use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui_extra::sender_triage_scatter::{
    Sender, TriageAction, Zone, nice_ceiling, selected, selection_words, zone_words,
};

// A sender: a stable id, a name, emails a month and the share opened (0 to 1).
fn alerts() -> Sender {
    Sender::new("price-alerts", "Price Alerts", 120., 0.04)
}

// An action: an id reported back, a label, an icon; `danger` for one that
// cannot be undone.
fn mute() -> TriageAction {
    TriageAction::new("mute", "Mute", CatalogIcon::Archive)
}

// The zone in shares of the plot: left and right along volume, bottom and
// top up the open rate. `spanning` builds one from two corners.
fn busy_and_unread() -> Zone {
    Zone::spanning((0.5, 0.), (1., 0.1))
}

// What the card writes under the plot, worked out from the same data.
fn caption(senders: &[Sender], zone: &Zone) -> String {
    let top = senders.iter().map(|s| s.volume).fold(0., f64::max);
    let x_max = nice_ceiling(top);
    let picked = selected(senders, zone, x_max);
    let mail: f64 = picked.iter().map(|ix| senders[*ix].volume).sum();
    format!(
        "{}: {}",
        zone_words(zone, x_max),
        selection_words(picked.len(), mail)
    )
}
```

Volume runs along a linear axis that ends on a round number above the
busiest sender, and the open rate runs from 0% to 100%. From the keyboard,
the arrow keys move the zone, `Shift` with an arrow key resizes it, and
`Escape` puts it back where it was.
