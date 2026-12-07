# Native menu

A menu drawn by the operating system. Unlike a popup menu, it is not clipped
to the window, so it suits small windows and context menus near an edge.

## Usage

Build the menu from items that each carry an action, then show it at a
position in the window. The action is dispatched when the item is chosen.

```rust
use isonomic_ui::component::native_menu::NativeMenu;
use isonomic_ui::*;

actions!(editor, [CopyItem, PasteItem, ToggleWrap, DeleteItem]);

fn show_edit_menu(position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    NativeMenu::new()
        .menu("Copy", Box::new(CopyItem))
        .menu("Paste", Box::new(PasteItem))
        .separator()
        .menu_with_check("Word wrap", true, Box::new(ToggleWrap))
        .menu_with_disabled("Delete", true, Box::new(DeleteItem))
        .show(position, window, cx);
}
```

An existing menu definition from the application menu bar can be reused with
`NativeMenu::from`. Selecting an item does not block the caller; the menu runs
alongside the app and the action arrives as it would from a key binding, so
focus the view that handles it before showing the menu.

## Options

| Method | What it does |
|---|---|
| `NativeMenu::new` | An empty menu. |
| `menu` | An item that dispatches an action when chosen. |
| `menu_with_disabled` | An item that can be greyed out. |
| `menu_with_check` | An item that can show a check mark. |
| `menu_with_icon` | An item with an icon beside its label. |
| `menu_with_icon_disabled` | An item with an icon that can be greyed out. |
| `separator` | A dividing line. |
| `submenu` | An item that opens another `NativeMenu`. |
| `is_empty` | Whether the menu has no items. |
| `show` | Pops the menu up at a window position. |
