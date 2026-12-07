# Typography

Three font families come with the library: a sans for the interface and
wordmarks, a mono for code and figures, and a serif for long-form reading.
There is no single component; the theme holds the family names and you set
them on the text you want.

## Usage

```rust
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

fn type_samples(cx: &App) -> impl IntoElement {
    v_flex()
        .gap_3()
        .child(
            div()
                .font_family(cx.theme().font_family.clone())
                .font_weight(FontWeight::MEDIUM)
                .child("Interface text"),
        )
        .child(
            div()
                .font_family(cx.theme().mono_font_family.clone())
                .child("1,204.50"),
        )
        .child(
            div()
                .font_family(cx.theme().serif_font_family.clone())
                .line_height(relative(1.6))
                .child("A ledger is a record kept so that someone else can check it."),
        )
}
```

The bundled family names are also available as `isonomic_ui::assets::SANS`,
`MONO` and `SERIF`.

## Options

| Name | What it is for |
|---|---|
| `font_family` | The theme's sans, for the interface. Light weight is for the product word of a wordmark. |
| `mono_font_family` | The theme's mono, for code and figures. |
| `serif_font_family` | The theme's serif, for an article in a read mode. It comes in regular and medium weights, with no italic. |
| `assets::SANS`, `assets::MONO`, `assets::SERIF` | The names of the bundled families. |

Keep the serif away from headings, greetings, wordmarks and interface text.
