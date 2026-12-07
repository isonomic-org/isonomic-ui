# Model router

How a gateway divides its requests between models. Light travels from the
gateway into one line per model, each line as wide as that model's share,
and a strategy switch on top changes the split and the blended price at
once.

## When to use

- Showing how a gateway spreads its traffic over several models, and letting
  someone choose the strategy behind it
- Pricing out a thriftier or a more capable mix next to the current policy
  before anyone rolls it out
- Choosing which model picks up the load if a given model goes down

## When not to use

- Reporting past usage per model across days or weeks: a usage chart such
  as the isometric stacked bars fits better
- Choosing a single model for one conversation: use a dropdown or the
  described dropdown
- Sending requests to agents rather than to models: use the agent router

## Installation

The model router lives in the `isonomic-ui-extra` crate, next to the kit
itself.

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

The router is an entity. Give it the models, the strategies on its switch and
the policy that is live now.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::model_router::{
    ModelRouter, RouterFallback, RouterModel, RouterPolicy, RouterStrategy,
};

fn gateway(window: &mut Window, cx: &mut App) -> Entity<ModelRouter> {
    let models = vec![
        RouterModel::new("atlas", "Atlas Pro", 1.9, 0.011).provider("Meridian AI"),
        RouterModel::new("comet", "Comet", 0.9, 0.003).provider("Orbit Labs"),
        RouterModel::new("spark", "Spark Lite", 0.4, 0.0005).provider("Meridian AI"),
    ];
    let strategies = vec![
        RouterStrategy::new(
            "cheap",
            "Cost",
            &[("atlas", 5.), ("comet", 35.), ("spark", 60.)],
        ),
        RouterStrategy::new(
            "mix",
            "Balanced",
            &[("atlas", 25.), ("comet", 50.), ("spark", 25.)],
        ),
        RouterStrategy::new(
            "best",
            "Quality",
            &[("atlas", 60.), ("comet", 35.), ("spark", 5.)],
        ),
    ];
    let live = RouterPolicy {
        strategy: "mix".into(),
        fallback: RouterFallback {
            enabled: true,
            from: "atlas".into(),
            to: "comet".into(),
        },
    };
    cx.new(|cx| {
        ModelRouter::new("search-gateway", "Search answers", window, cx)
            .environment("search-prod")
            .models(models)
            .strategies(strategies)
            .live(live)
            .version(9)
    })
}
```

## Examples

### Deploy

Deploy asks you to save the policy through `ModelRouterEvent::Deploy`. The
footer reads Deploying until you call `deployed`, which makes the policy live
and moves the version up by one, or `deploy_failed`, which keeps the changes
on screen for another try.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::model_router::{ModelRouter, ModelRouterEvent, RouterPolicy};

fn save(policy: &RouterPolicy) -> bool {
    !policy.strategy.is_empty()
}

struct Gateway {
    router: Entity<ModelRouter>,
    _events: Subscription,
}

impl Gateway {
    fn new(router: Entity<ModelRouter>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let events = cx.subscribe_in(&router, window, |_: &mut Self, router, event, _, cx| {
            if let ModelRouterEvent::Deploy(policy) = event {
                let saved = save(policy);
                router.update(cx, |router, cx| {
                    if saved {
                        router.deployed(cx);
                    } else {
                        router.deploy_failed(cx);
                    }
                });
            }
        });
        Self {
            router,
            _events: events,
        }
    }
}

impl Render for Gateway {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.router.clone()
    }
}
```

### Follow every change

`ModelRouterEvent::Change` fires whenever the strategy or the fallback rule
is edited, a revert included. You can also drive the router from code with
`set_strategy`, `set_fallback` and `revert`, and read it back with `policy`
and `is_dirty`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::model_router::{ModelRouter, RouterFallback};

fn try_cheaper(router: &Entity<ModelRouter>, cx: &mut App) -> bool {
    router.update(cx, |router, cx| {
        router.set_strategy("cheap", cx);
        router.set_fallback(
            RouterFallback {
                enabled: false,
                ..router.policy().fallback.clone()
            },
            cx,
        );
        router.is_dirty()
    })
}
```

### Your own colours

Each model takes the next chart colour of the theme. Pass `color` to give a
model a colour of its own in the flow and the table.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::model_router::RouterModel;

fn branded(cx: &App) -> Vec<RouterModel> {
    let theme = cx.theme();
    vec![
        RouterModel::new("atlas", "Atlas Pro", 1.9, 0.011).color(theme.chart_2),
        RouterModel::new("spark", "Spark Lite", 0.4, 0.0005).color(theme.chart_4),
    ]
}
```

## API reference

### ModelRouter

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ModelRouter::new` | `(id, title, &mut Window, &mut Context<Self>)` | none | The title doubles as the heading and as the label screen readers announce. |
| `models` | `Vec<RouterModel>` | empty | The models, top to bottom: one line in the flow and one row in the table each. |
| `strategies` | `Vec<RouterStrategy>` | empty | The switch on top, in order. |
| `live` | `RouterPolicy` | default | The live policy; the screen starts from it and compares its blended cost against it. |
| `version` | `u32` | `1` | The live policy's version, shown as "Policy v9". |
| `environment` | `impl Into<SharedString>` | none | Where the policy runs, shown in the header and the footer. |
| `set_strategy` / `set_fallback` / `revert` | `&mut Context<Self>` | none | Change the policy on screen from code. |
| `deploy` / `deployed` / `deploy_failed` | `&mut Context<Self>` | none | Start a deploy, then report how it went. |
| `policy` / `is_dirty` / `is_deploying` / `current_version` | getters | none | Read the state on screen. |
| `RouterModel::new` | `(id, name, p95: f32, cost: f32)` | none | The p95 latency in seconds and the price per 1K tokens. |
| `RouterModel::provider` | `impl Into<SharedString>` | none | Who serves the model, shown on hover. |
| `RouterModel::color` | `Hsla` | chart palette | The model's colour. |
| `RouterStrategy::new` | `(id, label, &[(&str, f32)])` | none | Shares keyed by model id; they are scaled so that together they make the whole. |
| `RouterPolicy` | `{ strategy, fallback }` | default | A strategy id and a `RouterFallback { enabled, from, to }`. |

### Events

| Event | Payload | Description |
| --- | --- | --- |
| `ModelRouterEvent::Change` | `RouterPolicy` | The strategy or the fallback on screen changed. |
| `ModelRouterEvent::Deploy` | `RouterPolicy` | Save this policy, then call `deployed` or `deploy_failed`. |

Source: [`model_router.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/model_router.rs)

## Accessibility

- The strategy switch is a segmented control; each choice is announced by its
  label and whether it is on
- The fallback rule has an on and off switch, and each of its two model pickers
  opens a menu that the keyboard can walk
- The routes are a table whose rows read each model's name, share, latency
  and price
- The footer states Live, Unsaved changes or Deploying in words, as a status
  line that screen readers pick up when it changes; Deploy stays disabled
  until something has changed
- The blended cost is a status line too
- The flow is decoration: every number it draws is also in the table

## Motion

- Streaks of light run along each line from the gateway to the model, more
  often the larger its share
- Changing the strategy eases each band, share bar and the blended price to
  the new values
- Hovering a line or a table row highlights that model and dims the others
- With reduced motion on, the streaks stop and values change at once

## Responsive behavior

- The router fills the width it is given: the lines stretch while the model
  names stay at the right
- Long names and labels end in an ellipsis
- With a single model the fallback rule is hidden; with none, the router
  shows a short empty message instead
- When the fallback names an unknown model, the router uses the first models
  in the list instead, and never pairs a model with itself
- A strategy with no shares splits the traffic evenly; shares that do not add
  up to the whole are scaled
- Colours come from the theme, so light and dark themes work without extra
  setup

## Notes

- Give each model a stable id and use those ids in every strategy's shares
- Prices are per 1K tokens and latency is in seconds; the blended price is
  each share times its model's price
- Three strategies or fewer, named for what they favour, keep the switch easy
  to read
- Store the policy when the Deploy event arrives, then call `deployed` so the
  router shows it as live

## Related

- Agent router: requests sorted to the agents that handle them
- Cost breakdown waterfall: where a run's money goes, step by step
- Fallback route view: what happens when a route fails over
- Described dropdown: a single choice with a line of detail for each option
