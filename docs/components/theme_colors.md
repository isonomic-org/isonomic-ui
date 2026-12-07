# Theme Colors

Every component in the kit takes its colours, fonts and corner radii from
one shared theme, in a light or a dark mode. The `ActiveTheme` trait reads
the current theme from any `App` (and so from a `Context` or a `Window`
callback), which lets your own views use the same colours as the kit:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;

fn panel(cx: &App) -> impl IntoElement {
    div()
        .p_4()
        .rounded(cx.theme().radius)
        .bg(cx.theme().background)
        .border_1()
        .border_color(cx.theme().border)
        .text_color(cx.theme().foreground)
        .child(div().text_color(cx.theme().primary).child("Synced"))
}
```

Reading the theme needs the app, so build themed elements where an `App`
or a `Context` is at hand: in `render`, or in a function that takes
`cx: &App` as above.

Source: [`theme`](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/theme)

## Gradient Backgrounds

A colour in a theme file is still written as a plain string such as
`"#0F766E"`. Background colours can instead hold a two-stop linear
gradient, written the way a style sheet writes one, for example
`"linear-gradient(90deg, #0F766E, #22D3EE)"` or
`"linear-gradient(to right, teal-600 20%, cyan-400 80%)"`.

The plain fields of the theme, such as `cx.theme().button_primary`, stay a
solid `Hsla`, so existing code keeps working. When you need the full value,
read the token: `cx.theme().tokens.button_primary` has a `color` field with
the solid stand-in colour and a `background` field with the configured
`Background`, gradient included.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;

fn primary_swatch(cx: &App) -> impl IntoElement {
    let token = cx.theme().tokens.button_primary;
    div()
        .size_10()
        .rounded(cx.theme().radius)
        // Paints the gradient when the theme sets one, else the solid colour.
        .bg(token.background)
        .border_1()
        .border_color(token.color)
}
```

## Theme Registry

The kit ships a default light and a default dark theme. More themes come
from theme files, each a set with a name and a list of themes, that the
`ThemeRegistry` loads. A theme is looked up by the `name` it has inside the
file's list.

`watch_dir` loads every theme file in a folder, reloads them when they
change, and calls you back after each load. Apply the theme you want from
there with `Theme::update` and `apply_config`, which also switches to the
theme's mode.

```rust
use std::path::PathBuf;

use isonomic_ui::component::{Theme, ThemeRegistry};
use isonomic_ui::*;

fn use_theme_folder(cx: &mut App) {
    let wanted = SharedString::from("Harbour Dark");
    let watched = ThemeRegistry::watch_dir(PathBuf::from("assets/themes"), cx, move |cx| {
        let found = ThemeRegistry::global(cx).themes().get(&wanted).cloned();
        if let Some(config) = found {
            Theme::update(cx, |theme| theme.apply_config(&config));
        }
    });
    if let Err(err) = watched {
        eprintln!("theme folder not watched: {err}");
    }
}
```

A theme set can also be loaded from a string, such as a file built into
the app, with `load_themes_from_str`. A theme file only lists the colours
it changes; every other colour comes from the default theme of its mode.

```rust
use isonomic_ui::component::{Theme, ThemeMode, ThemeRegistry};
use isonomic_ui::*;

const HARBOUR: &str = r##"{
    "name": "Harbour",
    "themes": [
        {
            "name": "Harbour Dark",
            "mode": "dark",
            "colors": {
                "primary.background": "linear-gradient(90deg, #0F766E, #22D3EE)"
            }
        }
    ]
}"##;

fn load_builtin(cx: &mut App) {
    if let Err(err) = ThemeRegistry::global_mut(cx).load_themes_from_str(HARBOUR) {
        eprintln!("built-in theme not loaded: {err}");
    }
    let config = ThemeRegistry::global(cx)
        .themes()
        .get("Harbour Dark")
        .cloned();
    if let Some(config) = config {
        Theme::update(cx, |theme| theme.apply_config(&config));
    }
}

fn follow_mode(dark: bool, window: &mut Window, cx: &mut App) {
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, Some(window), cx);
}
```

`Theme::change` switches between the light and dark theme of the current
pair; `ThemeRegistry::global(cx).sorted_themes()` lists every loaded theme
by name, for a theme menu.
