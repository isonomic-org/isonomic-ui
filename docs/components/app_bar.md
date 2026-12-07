# App bar

The header of a window or page: a navigation control, a title, optional
content such as a search field, and commands. Commands that do not fit move
into a "More actions" menu.

## Usage

```rust
use isonomic_ui::component::{
    IconName,
    app_bar::{AppBar, AppBarAction},
};
use isonomic_ui::*;

fn projects_bar() -> impl IntoElement {
    AppBar::new("projects-bar")
        .title("Projects")
        .subtitle("12 open")
        .action(AppBarAction::new("search", "Search").icon(IconName::Search))
        .action(AppBarAction::new("new", "New project").on_click(|_, _window, _cx| {
            println!("new project");
        }))
        .max_visible_actions(1)
}
```

An action with an icon shows as an icon button named by its label; one
without shows its label. Anything added with `child` fills the space between
the title and the commands.

## Options

| Method | What it does |
|---|---|
| `AppBar::new` | An empty bar. Give each bar in a window its own id. |
| `navigation` | The control before the title, such as a menu or back button. |
| `title` | The heading; it truncates before the commands are squeezed. |
| `subtitle` | A second line under the title. |
| `action` | Adds one command, an `AppBarAction`. |
| `actions` | Adds several commands. |
| `max_visible_actions` | How many commands show as buttons; the rest go into the menu. |
| `trailing` | Content at the very end, such as an account avatar. |
| `bordered` | Whether a border is drawn under the bar; on by default. |
| `with_size` | The bar's size (from `Sizable`). |

`AppBarAction` has `new`, `icon`, `disabled` and `on_click`.

## Accessibility

The bar is exposed as the window's banner and the title as a heading. The
commands sit in a toolbar, so the arrow keys move between them. Give an
icon-only navigation button an accessible name.
