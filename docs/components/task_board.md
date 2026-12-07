# Task board

A board of tasks with one column per status, where cards move by dragging.
The bar on top names where the board lives, counts what is shown, and holds
a search field, a filter menu for labels, priority and assignee, and a
switch that folds every card down to its title. Each column can add a new
task at its foot, and pressing a card slides in a panel where it is edited
in place or deleted.

## When to use

- Sprint or project boards inside a product, where tasks move through a
  handful of statuses
- Internal tools where people sort and hand off work by dragging it between
  columns

## When not to use

- Thousands of tasks at once: page and filter them on your server and hand
  the board only what is relevant
- Touch-first apps where dragging is awkward: the detail panel's status
  choice and the keyboard moves work without it, but a list may fit better

## Installation

The board lives in the `isonomic-ui-extra` crate, next to the kit.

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

The board is an entity that keeps the tasks and applies every change
itself. Give it its columns, labels, people and tasks, and listen for
`TaskBoardEvent` to save what changed.

```rust
use isonomic_ui::assets::IconName;
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::task_board::{
    BoardLabel, BoardPerson, BoardStatus, BoardTask, DueTone, TaskBoard, TaskBoardEvent,
    TaskPriority,
};

struct Sprint {
    board: Entity<TaskBoard>,
    _changes: Subscription,
}

impl Sprint {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let board = cx.new(|cx| {
            let theme = cx.theme();
            let labels = vec![
                BoardLabel::new("api", "API", theme.info),
                BoardLabel::new("bug", "Bug", theme.danger),
            ];
            TaskBoard::new("sprint-12", window, cx)
                .path(&["Acme", "Mobile", "Sprint 12"])
                .prefix("MOB")
                .statuses(vec![
                    BoardStatus::new("open", "Open", IconName::Checkbox),
                    BoardStatus::new("active", "Active", IconName::Time),
                    BoardStatus::new("shipped", "Shipped", IconName::CheckboxChecked),
                ])
                .labels(labels)
                .people(vec![BoardPerson::new("lea", "Lea Hoffmann")])
                .tasks(vec![
                    BoardTask::new("a", "MOB-31", "Crash when the camera is denied", "open")
                        .priority(TaskPriority::Urgent)
                        .labels(&["bug"])
                        .due("Today", DueTone::Late)
                        .assignee("lea"),
                    BoardTask::new("b", "MOB-28", "Paginate the order history", "active")
                        .priority(TaskPriority::Medium)
                        .labels(&["api"])
                        .estimate("M")
                        .subtasks(1, 3)
                        .change("#77"),
                ])
        });
        let _changes = cx.subscribe(&board, |_this, board, event: &TaskBoardEvent, cx| {
            let total = board.read(cx).all_tasks().len();
            println!("{event:?}, {total} tasks now");
        });
        Self { board, _changes }
    }
}

impl Render for Sprint {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.board.clone()
    }
}
```

## API reference

### TaskBoard

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `TaskBoard::new` | `(impl Into<SharedString>, &mut Window, &mut Context<Self>)` | empty | An empty board; the id keeps its parts apart from another board's. |
| `path` | `&[&str]` | none | Where the board lives, outermost first; the last part is its name. |
| `starred` | `bool` | `false` | Whether the board's star is on. |
| `prefix` | `impl Into<SharedString>` | none | Key prefix for new tasks, such as "MOB". |
| `statuses` | `Vec<BoardStatus>` | none | The columns, in order. |
| `labels` | `Vec<BoardLabel>` | none | Labels tasks can carry, for cards, the filter and the panel. |
| `people` | `Vec<BoardPerson>` | none | Who tasks can be given to, drawn as avatars with initials. |
| `tasks` / `set_tasks` | `Vec<BoardTask>` | none | The tasks, in column order. |
| `compact` / `set_compact` | `bool` | `false` | Folds every card to its title. |
| `set_filter` | `BoardFilter` | empty | Shows only tasks with any of the chosen labels, priorities or people. |
| `open_task` | `(Option<SharedString>, &mut Window, &mut Context<Self>)` | none | Opens a task in the panel, or closes it with `None`. |
| `all_tasks` / `opened` / `filter` / `shown_count` | readers | none | The tasks as they stand, the open task, the filter, and how many pass. |

### BoardTask

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `BoardTask::new` | `(id, key, title, status)` | none | The task id, its short key, title and status id. |
| `priority` | `TaskPriority` | `None` | `None`, `Low`, `Medium`, `High` or `Urgent`. |
| `labels` | `&[&str]` | none | Label ids. |
| `assignee` | `impl Into<SharedString>` | none | Person id. |
| `estimate` / `created` | `impl Into<SharedString>` | none | Its size and when it was made, as written. |
| `due` | `(impl Into<SharedString>, DueTone)` | none | When it is due and how pressing that is: `Later`, `Soon` or `Late`. |
| `subtasks` | `(u32, u32)` | none | Subtasks done out of all of them. |
| `change` | `impl Into<SharedString>` | none | A linked change, such as "#412". |

`BoardStatus::new(id, name, icon)`, `BoardLabel::new(id, name, color)` and
`BoardPerson::new(id, name)` describe the columns, labels and people.

### TaskBoardEvent

The board has already made the change when it reports it.

| Variant | Carries | Description |
| --- | --- | --- |
| `Moved` | `task`, `status` | A task moved to another column. |
| `Edited` | `SharedString` | A task's title, priority, labels or assignee changed. |
| `Added` | `SharedString` | An untitled task was added at the foot of a column. |
| `Deleted` | `SharedString` | A task was deleted. |

Source: [`TaskBoard`].

[`TaskBoard`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/task_board.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the bar, the column buttons and the cards; every card is a stop. |
| `Enter` | Opens the focused card in the detail panel. |
| `Alt+Left` / `Alt+Right` | Moves the focused card to the column before or after, without dragging. |
| `Escape` | Closes the detail panel. |

## Accessibility

- Every card can be focused, and its accessible name states everything the
  card draws: key, title, priority, labels, due date and who has it
- The detail panel edits title, status, priority, labels and assignee with
  ordinary controls, so nothing needs dragging
- Due dates that are near or past are tinted and also written out, so they
  never depend on colour alone

## Motion

- A dragged card follows the pointer and drops into the column under it
- The detail panel slides in from the right

## Responsive behavior

- Columns share the board's width and keep a minimum width of their own
- Long titles, keys and labels end in an ellipsis; the full title shows in
  the panel
- The compact switch folds every card to its title for a denser board
- Colours come from the active theme, so light and dark follow the
  application
