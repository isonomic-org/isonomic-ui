# Tour

A short sequence of cards, each pointing at a part of the interface, with
Back, Next and Skip. Use it to walk someone through a screen the first time
they see it.

## Usage

Mark the parts to point at with `TourTarget`, keep a `TourState` holding the
steps, and put one `Tour` in the view that holds the targets. Each step names
its target.

```rust
use isonomic_ui::component::button::Button;
use isonomic_ui::component::tour::{Tour, TourState, TourStep, TourTarget};
use isonomic_ui::*;

struct Home {
    tour: Entity<TourState>,
}

impl Home {
    fn new(cx: &mut Context<Self>) -> Self {
        let tour = cx.new(|cx| {
            TourState::new(
                vec![
                    TourStep::new("search", "Search everything", "Find chats, files and people."),
                    TourStep::new("new", "Start a new chat", "Each chat keeps its own history."),
                ],
                cx,
            )
        });
        Self { tour }
    }
}

impl Render for Home {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(TourTarget::new(&self.tour, "search").child(Button::new("search").label("Search")))
            .child(TourTarget::new(&self.tour, "new").child(Button::new("new").label("New chat")))
            .child(Tour::new(&self.tour))
    }
}
```

Start it from a button with `tour.update(cx, |tour, cx| tour.start(window, cx))`.
Subscribe to the state to hear a `TourEvent`: `Step` as it moves, `Finished`
after the last card, and `Skipped` when it is left early.

## Options

| Method | What it does |
|---|---|
| `TourStep::new` | A card: the target's name, a title and a body. |
| `TourState::new` | A tour of these steps, not started. |
| `start` | Shows the first step and moves focus to its card. |
| `go_to` | Shows the step at an index. |
| `next` | Shows the next step, or finishes after the last. |
| `back` | Shows the step before. |
| `skip` | Ends the tour early. |
| `current` | The index of the step showing, if it is running. |
| `len`, `is_empty` | How many steps there are. |
| `TourTarget::new` | Marks a part of the interface; a ring is drawn around it while its step shows. |
| `Tour::new` | The card for the step showing, placed under its target. |

## Accessibility

The card is a dialog named by its title and step number, and described by its
body. The arrow keys move between steps and Escape skips.
