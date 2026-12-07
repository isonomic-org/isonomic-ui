# Formatted value

Plain functions that write numbers, sizes, durations and times the way
people read them, and an element that shows a short value while screen
readers hear the full one.

## Usage

```rust
use isonomic_ui::component::formatted_value::{FormattedValue, format_compact};
use isonomic_ui::*;

fn followers() -> impl IntoElement {
    FormattedValue::new("followers", format_compact(12_345.)).full_text("12,345 followers")
}
```

The functions return a `String`, so the same text works in labels, cells and
tooltips:

```rust
use isonomic_ui::component::formatted_value::*;
use std::time::Duration;

fn texts() -> [String; 4] {
    [
        format_number(1_234_567.891, 2),
        format_bytes(1536),
        format_percent(0.4251, 1),
        format_duration(Duration::from_secs(3_840)),
    ]
}
```

## Options

| Method | What it does |
|---|---|
| `format_number` | Thousands separators and a fixed number of places: "1,234,567.89". |
| `format_compact` | Large numbers short: 950, 1.2K, 3.4M. |
| `format_bytes` | A byte count in binary units: "1.5 KB". |
| `format_percent` | A fraction as a percentage: "42.5%". |
| `format_duration` | A duration in its two largest units: "1h 04m". |
| `format_relative_time` | How long ago a time was, seen from another: "5 min ago". |
| `FormattedValue::new` | An element showing the given text. |
| `full_text` | What screen readers hear in place of the short text. |

## Accessibility

A short value such as "12K" can be unclear when read aloud. `full_text`
gives screen readers the whole phrase.
