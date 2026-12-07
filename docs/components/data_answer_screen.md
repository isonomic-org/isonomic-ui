# Data answer screen

A question about the numbers, answered on one screen: headline figures as
cards, a chart of the trend, a table to sort and select from, and follow-up
questions to dig deeper, with a composer for the next question underneath.

The screen is not one type. It is a layout you build in your own view from
`ChatThread`, `StatGrid`, `ChartCard`, `SortableTable`, `PromptSuggestions`
and `PromptComposer`, all from the `isonomic-ui-extra` crate.

## Installation

Add the kit and its extra components to your application.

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

Keep the composer as an entity in your view and listen to its events: a
submitted question goes to your runtime, and Stop ends the running answer.
Everything else is rebuilt from your state on every render. An assistant
turn's `content` holds any element, so the figures, the chart and the
table go straight into the answer. A side column lists the data sources and
saved questions; show or hide it with a flag of your own.

```rust
use isonomic_ui::component::{
    ActiveTheme as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
};
use isonomic_ui::*;
use isonomic_ui_extra::chart_card::{ChartCard, ChartKind, ChartSeries};
use isonomic_ui_extra::chat_thread::{ChatThread, Speaker, ThreadMessage};
use isonomic_ui_extra::prompt_composer::{PromptComposer, PromptComposerEvent};
use isonomic_ui_extra::prompt_suggestions::{PromptSuggestions, Suggestion};
use isonomic_ui_extra::sortable_table::{SortableTable, TableColumn, TableRow};
use isonomic_ui_extra::stat_grid::{Stat, StatGrid};

const NOW: i64 = 1_800_000_000;

struct SalesAnswer {
    composer: Entity<PromptComposer>,
    streaming: bool,
    side_open: bool,
    sort: Option<(usize, bool)>,
    _events: Subscription,
}

impl SalesAnswer {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer = cx.new(|cx| PromptComposer::new("Ask about your sales", window, cx));
        let events = cx.subscribe(&composer, |this, composer, event, cx| match event {
            PromptComposerEvent::Submit { text, .. } => {
                println!("ask the analyst: {text}");
                this.streaming = true;
                composer.update(cx, |composer, cx| composer.set_busy(true, cx));
                cx.notify();
            }
            PromptComposerEvent::Stop => {
                this.streaming = false;
                composer.update(cx, |composer, cx| composer.set_busy(false, cx));
                cx.notify();
            }
            _ => {}
        });
        Self {
            composer,
            streaming: false,
            side_open: true,
            sort: None,
            _events: events,
        }
    }

    fn findings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let sort = cx.entity();
        let stats = StatGrid::new(
            "week-stats",
            vec![
                Stat::new("revenue", "Revenue", "84.1k")
                    .delta(6.2)
                    .trend([71., 75., 79., 84.]),
                Stat::new("refunds", "Refunds", "312")
                    .delta(-18.)
                    .lower_is_better(),
            ],
        );
        let chart = ChartCard::new("week-chart", "Orders a week", ["W1", "W2", "W3", "W4"])
            .kind(ChartKind::Line)
            .series(ChartSeries::new("Web", vec![410., 455., 470., 520.]))
            .series(ChartSeries::new("Stores", vec![300., 290., 305., 298.]))
            .height(px(160.));
        let table = SortableTable::new(
            "top-products",
            vec![
                TableColumn::text("Product"),
                TableColumn::number("Units").totalled(),
            ],
            vec![
                TableRow::new("kettle", vec!["Kettle", "1,204"]),
                TableRow::new("grinder", vec!["Grinder", "877"]),
            ],
        )
        .sort(self.sort)
        .on_sort(move |column, _, cx| {
            sort.update(cx, |this, cx| {
                let ascending = !matches!(this.sort, Some((c, true)) if c == column);
                this.sort = Some((column, ascending));
                cx.notify();
            })
        });
        v_flex()
            .gap_3()
            .child("Web orders grew every week while stores held level.")
            .child(stats)
            .child(chart)
            .child(table)
    }

    fn side(&self, cx: &App) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        v_flex()
            .w(px(240.))
            .gap_2()
            .p_4()
            .border_r_1()
            .border_color(cx.theme().border)
            .child(div().font_medium().child("Sources"))
            .child(div().child("Orders warehouse"))
            .child(
                div()
                    .text_xs()
                    .text_color(quiet)
                    .child("Synced 4 minutes ago"),
            )
            .child(div().pt_3().font_medium().child("Saved questions"))
            .child(div().child("Weekly revenue by channel"))
    }
}

impl Render for SalesAnswer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (toggle, follow_up) = (cx.entity(), self.composer.clone());
        let turns = vec![
            ThreadMessage::new(
                "q1",
                Speaker::Person,
                "How did sales go this month?",
                NOW - 90,
            ),
            ThreadMessage::new("a1", Speaker::Assistant, "", NOW - 60)
                .streaming(self.streaming)
                .content(self.findings(cx)),
        ];
        let follow_ups = (!self.streaming).then(|| {
            PromptSuggestions::new(
                "next-questions",
                vec![
                    Suggestion::new("stores", "Why are stores flat?"),
                    Suggestion::new("forecast", "Forecast next month"),
                ],
            )
            .chips()
            .heading("Follow up")
            .on_select(move |_, text, window, cx| {
                follow_up.update(cx, |composer, cx| {
                    composer.set_text(text.clone(), window, cx)
                });
            })
        });
        let header = h_flex()
            .gap_2()
            .px_4()
            .py_2()
            .child(
                Button::new("toggle-side")
                    .ghost()
                    .label(if self.side_open {
                        "Hide sources"
                    } else {
                        "Sources"
                    })
                    .on_click(move |_, _, cx| {
                        toggle.update(cx, |this, cx| {
                            this.side_open = !this.side_open;
                            cx.notify();
                        })
                    }),
            )
            .child(div().font_medium().child("Monthly sales"));
        let main = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(ChatThread::new("sales-thread", turns).bare().now(NOW, 0)),
            )
            .child(
                v_flex()
                    .gap_2()
                    .px_4()
                    .pb_4()
                    .children(follow_ups)
                    .child(self.composer.clone()),
            );
        h_flex()
            .size_full()
            .children(self.side_open.then(|| self.side(cx)))
            .child(main)
    }
}
```

## Props

The screen's pieces and the calls that wire them:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ChatThread::new` | `(id, Vec<ThreadMessage>)` | none | The conversation, turn by turn. |
| `ThreadMessage::content` | `impl IntoElement` | the text | Any element in place of the plain text: figures, a chart, a table. |
| `ThreadMessage::streaming` | `bool` | `false` | Marks the turn that is still being written. |
| `ChatThread::now` | `(i64, i32)` | none | The present moment and the reader's UTC offset in minutes, for message times. |
| `StatGrid::new` | `(id, Vec<Stat>)` | none | Headline figure cards; each `Stat` takes `delta`, `trend`, `goal` and `hint`. |
| `ChartCard::new` | `(id, title, categories)` | none | A chart card; add `series`, pick a `kind` and a `height`. |
| `SortableTable::new` | `(id, Vec<TableColumn>, Vec<TableRow>)` | none | A table with `sort`, `on_sort`, `selected` and `on_select`. |
| `PromptSuggestions::new` | `(id, Vec<Suggestion>)` | none | Follow-up questions; `chips` lays them out in a row. |
| `PromptSuggestions::on_select` | `Fn(&SharedString, &SharedString, &mut Window, &mut App)` | none | Called with the suggestion's id and the text to send. |
| `PromptComposer::new` | `(placeholder, &mut Window, &mut Context)` | none | The question field under the thread. |
| `PromptComposerEvent::Submit` / `Stop` | `{ text, attachments }` / none | | A question to send, or Stop while an answer runs. |
| `PromptComposer::set_busy` | `bool` | `false` | Turns Send into Stop while an answer runs. |
| `PromptComposer::set_queue_while_busy` | `bool` | `false` | Lets the field take and hold the next question while busy. |

While an answer is being written, hide the follow-ups and keep the
composer busy. The data behind a screen like this usually takes a shape
such as:

```rust
use isonomic_ui::*;

#[derive(Clone, Copy)]
enum SourceStatus {
    Synced,
    Syncing,
    Stale,
}

struct DataSource {
    id: SharedString,
    name: SharedString,
    detail: Option<SharedString>,
    status: SourceStatus,
}

struct SavedQuestion {
    id: SharedString,
    title: SharedString,
    prompt: Option<SharedString>,
}

struct AnswerData {
    title: SharedString,
    model: SharedString,
    sources: Vec<DataSource>,
    saved: Vec<SavedQuestion>,
    person: SharedString,
}
```

The screen fills whatever box you give it, so give its parent a height. The
side column has a fixed width; drop it from your layout when the window is
narrow.

Sources: [`chat_thread.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/chat_thread.rs),
[`stat_grid.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/stat_grid.rs),
[`chart_card.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/chart_card.rs),
[`sortable_table.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sortable_table.rs),
[`prompt_suggestions.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_suggestions.rs),
[`prompt_composer.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs)
