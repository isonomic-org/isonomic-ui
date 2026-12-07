# Meter

A bar that shows where a measured value sits in a known range, such as disk
use or a score. It turns to a warning or danger colour as the value passes
thresholds you set. For work moving towards done, use a progress bar instead.

## Usage

```rust
use isonomic_ui::component::meter::Meter;
use isonomic_ui::*;

fn storage() -> impl IntoElement {
    Meter::new("storage", 72.)
        .label("Storage")
        .max(100.)
        .value_text("72 GB of 100 GB")
        .warning_at(80.)
        .critical_at(95.)
}
```

By default higher values are worse, as for disk use. For something like a
battery, where low is the problem, read the thresholds downwards:

```rust
use isonomic_ui::component::meter::Meter;
use isonomic_ui::*;

fn battery() -> impl IntoElement {
    Meter::new("battery", 18.)
        .label("Battery")
        .higher_is_better(true)
        .warning_at(20.)
        .critical_at(10.)
}
```

## Options

| Method | What it does |
|---|---|
| `min` | The lowest value; 0 by default. |
| `max` | The highest value; 100 by default. |
| `warning_at` | The value at which the bar turns to the warning colour. |
| `critical_at` | The value at which the bar turns to the danger colour. |
| `higher_is_better` | Warns as the value falls below the thresholds, not as it rises past them. |
| `label` | The name shown above the bar. |
| `value_text` | The value as people read it, such as "72 GB of 100 GB"; a percentage of the range without it. |
| `show_value` | Whether the value is shown beside the label; on by default. |
| `small`, `large` | A smaller or larger bar; bring `Sizable` into scope to use them. |

## Accessibility

A meter is named by its label and reports its value, its range and the text
it shows, so "Storage, 72 GB of 100 GB" is read as one meter. Keep a `label`
even when `show_value` is off.
