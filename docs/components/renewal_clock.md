# Renewal clock

`RenewalClock` lays the coming twelve months out as a dial, with one ring
for each contract. The dial starts at the top with the current month and
runs clockwise; on every ring an arc spans the contract's term, a
highlighted stretch marks the notice window before it renews, a dot marks
the renewal date, and a needle points at today.

## Installation

Add both crates to your application. The clock lives in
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

Map your own contract records to `Contract` values and pass them with
today's date. Rings are drawn from the outside in, in the order you give,
so sort them first if the soonest renewal should sit outermost. When a
contract is picked, on the dial, in the list beside it or with the arrow
keys, `on_select` receives its id; use it to follow up, for example by
asking the assistant to draft a notice.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::renewal_clock::{CalendarDate, Contract, RenewalClock};

struct Agreement {
    key: &'static str,
    vendor: &'static str,
    began: CalendarDate,
    ends: CalendarDate,
    notice: i64,
    yearly_cost: u32,
}

struct Renewals {
    agreements: Vec<Agreement>,
    today: CalendarDate,
    focused: Option<SharedString>,
}

impl Render for Renewals {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let mut sorted: Vec<&Agreement> = self.agreements.iter().collect();
        sorted.sort_by_key(|agreement| agreement.ends);
        let contracts = sorted
            .into_iter()
            .map(|agreement| {
                Contract::new(
                    agreement.key,
                    agreement.vendor,
                    agreement.began,
                    agreement.ends,
                )
                .notice_days(agreement.notice)
                .note(format!("${} a year", agreement.yearly_cost))
            })
            .collect();
        RenewalClock::new("vendor-renewals", "Renewals", self.today, contracts)
            .subtitle("Next twelve months")
            .on_select(move |id, _window, cx| {
                view.update(cx, |this, cx| {
                    this.focused = Some(id.clone());
                    cx.notify();
                });
            })
    }
}
```

The module also exports the date and status helpers the clock uses, so the
rest of your screen can speak about a contract the same way:

```rust
use isonomic_ui_extra::renewal_clock::{
    CalendarDate, Contract, RenewalStatus, day_count, spoken, status,
};

fn reminder(contract: &Contract, today: CalendarDate) -> Option<String> {
    match status(contract, today) {
        RenewalStatus::Soon(days) => Some(format!(
            "{} needs notice within {}",
            contract.name,
            day_count(days)
        )),
        RenewalStatus::Open(_) | RenewalStatus::Locked(_) | RenewalStatus::Renewed => None,
    }
}

fn read_aloud(contract: &Contract, today: CalendarDate) -> String {
    spoken(contract, today)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>, CalendarDate, Vec<Contract>)` | none | The id, the title, today's date, and the contracts, outermost ring first. The dial covers twelve months from the start of today's month. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `on_select` | `Fn(&SharedString, &mut Window, &mut App)` | none | Called with a contract's id when it is picked by click or keyboard. |
| `Styled` methods | `w`, `max_w`, ... | none | Size of the panel; the dial scales to its width. |

`Contract` describes one agreement:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Contract::new` | `(id, name, start: CalendarDate, renews: CalendarDate)` | none | The id reported back, the name shown, and the current term. |
| `Contract::notice_days` | `i64` | `30` | Days of notice needed before renewal; the window drawn before the renewal dot. |
| `Contract::note` | `impl Into<SharedString>` | none | A short extra line in the details, such as the price. |
| `Contract::deadline` | `-> CalendarDate` | none | The last day to give notice. |

`CalendarDate::new(year, month, day)` builds a date; `add_days`, `label`
("14 Mar 2027") and `short` ("14 Mar") help with arithmetic and display. A
notice deadline within `SOON_DAYS` (30) reads as a warning.

[`RenewalClock`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/renewal_clock.rs
