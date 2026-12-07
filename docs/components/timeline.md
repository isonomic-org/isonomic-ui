# Timeline

Events in order, each with a marker on a line that joins them. Use it for a
history such as an order, a document or an account.

## Usage

```rust
use isonomic_ui::component::timeline::{Timeline, TimelineItem, TimelineTone};
use isonomic_ui::*;

fn order_history() -> impl IntoElement {
    Timeline::new("order")
        .accessibility_label("Order history")
        .item(
            TimelineItem::new("Out for delivery")
                .time("Today, 09:14")
                .description("Expected by 18:00")
                .tone(TimelineTone::Current),
        )
        .item(
            TimelineItem::new("Payment received")
                .time("Yesterday, 16:02")
                .tone(TimelineTone::Success),
        )
        .item(TimelineItem::new("Order placed").time("Yesterday, 15:31"))
}
```

Items are shown in the order they are added. The tones are `Neutral`,
`Current`, `Success`, `Warning` and `Danger`.

## Options

| Method | What it does |
|---|---|
| `Timeline::item` | Adds an event. |
| `Timeline::items` | Adds several events. |
| `Timeline::accessibility_label` | Names the timeline for screen readers. |
| `Timeline::len` | How many events it holds. |
| `Timeline::is_empty` | Whether it has no events. |
| `TimelineItem::time` | When it happened, as a reader should see it. |
| `TimelineItem::description` | A line of detail under the title. |
| `TimelineItem::icon` | An icon in the marker instead of a dot. |
| `TimelineItem::tone` | What the event marks. |
| `TimelineItem::content` | Any element under the description. |

## Accessibility

Give the timeline an `accessibility_label` so screen readers can announce
what the list is.
