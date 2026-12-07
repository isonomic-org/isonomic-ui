# Pricing plans

A pricing section with a switch between monthly and yearly billing, a card
per plan and details on each card that fold away.

## When to use

- A pricing page, or a pricing block inside a larger page, with a handful of
  plans and a choice of billing period
- Plans set apart by a few headline limits, with a fuller feature list
  underneath

## When not to use

- Single purchases with no billing period: a plain card with a button reads
  better
- Many plans side by side: a comparison table scales further

## Installation

Pricing plans live in the `isonomic-ui-extra` crate, next to the kit itself.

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

The section is an entity. Build the plans, hand them over, and subscribe to
hear which plan was started and with which billing.

```rust
use isonomic_ui::assets::IconName as AssetIcon;
use isonomic_ui::*;
use isonomic_ui_extra::pricing_plans::{
    Billing, PlanFeature, PlanLimit, PlanTool, PricingEvent, PricingPlan, PricingPlans,
};

fn plans() -> Vec<PricingPlan> {
    vec![
        PricingPlan::new("solo", "Solo", Some(12.), Some(10.))
            .limits(vec![PlanLimit::new(
                AssetIcon::UserMultiple,
                "Members",
                "1",
            )])
            .features(vec![
                PlanFeature::new("Unlimited notes", true),
                PlanFeature::new("Shared spaces", false),
            ]),
        PricingPlan::new("studio", "Studio", Some(30.), Some(24.))
            .badge("Popular")
            .action("Try Studio")
            .limits(vec![
                PlanLimit::new(AssetIcon::UserMultiple, "Members", "10"),
                PlanLimit::new(AssetIcon::Folder, "Spaces", "25"),
            ])
            .sync("Syncs every 5 minutes", "Live", "Connect any 3 tools")
            .tools(vec![
                PlanTool::new("Calendar", None),
                PlanTool::new("Mail", None),
            ])
            .features(vec![
                PlanFeature::new("Unlimited notes", true),
                PlanFeature::new("Shared spaces", true),
            ]),
        PricingPlan::new("company", "Company", None, None).action("Talk to sales"),
    ]
}

struct Pricing {
    section: Entity<PricingPlans>,
    _events: Subscription,
}

impl Pricing {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let section = cx.new(|cx| {
            PricingPlans::new("pricing", window, cx)
                .title("Pick a plan")
                .subtitle("Every plan starts with a two week trial.")
                .currency("EUR")
                .billing(Billing::Monthly)
                .plans(plans())
        });
        let events = cx.subscribe(&section, |_: &mut Self, _, event, _cx| match event {
            PricingEvent::Select(plan, billing) => println!("start {plan} billed {billing:?}"),
            PricingEvent::Billing(billing) => println!("now showing {billing:?}"),
        });
        Self {
            section,
            _events: events,
        }
    }
}

impl Render for Pricing {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.section.clone()
    }
}
```

## API reference

### PricingPlans

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PricingPlans::new` | `(id, &mut Window, &mut Context<Self>)` | none | An empty section. |
| `plans` | `Vec<PricingPlan>` | empty | The plans in order. Up to three share a row and four go two by two; with none the section shows a short note. |
| `title` | `impl Into<SharedString>` | `"Choose your plan"` | The heading. |
| `subtitle` | `impl Into<SharedString>` | none | The line under the heading. |
| `billing` | `Billing` | `Billing::Yearly` | The period shown first. |
| `currency` | `impl Into<SharedString>` | `"$"` | A symbol, or a three-letter code such as `"EUR"`; cents appear only when a price has them. |
| `details_closed` | none | open | Start with every card's details folded; call it after `plans`. |
| `set_billing` / `current_billing` | `Billing` | none | Switch or read the period from code. |
| `toggle_details` / `details_open` | `&str` | none | Fold, unfold or read one plan's details. |
| `PricingPlan::new` | `(id, name, Option<f64>, Option<f64>)` | none | The price per month when billed monthly and when billed yearly; `None` reads "Custom". |
| `PricingPlan::badge` | `impl Into<SharedString>` | none | A badge by the name; that plan gets the filled button and an accent ring. |
| `PricingPlan::action` | `impl Into<SharedString>` | `"Start free trial"` | The button's label. |
| `PricingPlan::limits` | `Vec<PlanLimit>` | empty | Limits under the button, each with an icon, a label and a value. |
| `PricingPlan::sync` | `(every, chip, choose)` | none | How often it syncs, the chip beside the tools and the line on how many tools it takes. |
| `PricingPlan::tools` | `Vec<PlanTool>` | empty | Tools it connects, shown as lettered tiles, filled when given a colour. |
| `PricingPlan::features` | `Vec<PlanFeature>` | empty | Features, ticked when included and dashed when not. |

### Events

| Event | Payload | Description |
| --- | --- | --- |
| `PricingEvent::Select` | `(SharedString, Billing)` | A plan's button was pressed, with the billing chosen. |
| `PricingEvent::Billing` | `Billing` | The billing period was switched. |

Source: [`pricing_plans.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/pricing_plans.rs)

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the billing switch, the plan buttons and the detail toggles |
| `Enter` / `Space` | Picks a period, starts a plan, or folds and unfolds details |

## Accessibility

- The billing switch is a radio group whose label names the period on show
- Each card is a group read as its name, its badge and its price per month
- The details of each plan form a group of their own
- Features the plan leaves out are announced as not included

## Motion

- Prices roll digit by digit after the billing changes
- Details fold open and closed; with reduced motion on, they change at once

## Responsive behavior

- Up to three cards share a row, and four go two by two, from 860 pixels;
  narrower than that the cards stack
- Yearly carries the largest saving any plan gets, such as "-20%", and loses
  it when yearly is not cheaper for any plan
- The plan with a badge gets the single filled button and an accent ring;
  the others get outlined buttons
- Colours come from the theme, so light and dark themes work without extra
  setup
