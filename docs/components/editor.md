# Editor

`Editor` is the kit's styled control for source code, with syntax
highlighting, line numbers, folding, search and decorations. For a single
line of text use `Input`; for ordinary prose over several lines use
`Textarea`.

## Import

```rust
use isonomic_ui::component::input::{Editor, EditorState, TabSize};
```

## Language editing rules

A `LanguageConfig` says how a language pairs its brackets and which pairs
close themselves as you type. Automatic closing and smart indentation are
separate preferences on each editor, `auto_close(bool)` and
`smart_indent(bool)`, and switching language or replacing its rules leaves
both as they were. Typing an opening delimiter, stepping over a closing one
and deleting a pair with Backspace all read `auto_closing_pairs`. Pressing
Enter reads the bracket list and the indentation rules instead, which is
why a pair still opens onto separate lines with automatic closing off.

```rust
use isonomic_ui::component::input::language_config::LanguageConfig;
use isonomic_ui::component::input::{
    AutoClosingPair, BracketPair, EditorState, SyntaxContext, set_language_config,
};
use isonomic_ui::*;

fn toml_rules(window: &mut Window, cx: &mut App) -> Entity<EditorState> {
    let outside_text = [SyntaxContext::String, SyntaxContext::Comment];
    let closing = [
        AutoClosingPair::new("[", "]").not_in(outside_text),
        AutoClosingPair::new("\"", "\"").not_in(outside_text),
    ];
    let structure = [BracketPair::new("{", "}"), BracketPair::new("[", "]")];
    let rules = LanguageConfig::default()
        .auto_close_before(",]}")
        .auto_closing_pairs(closing)
        .brackets(structure);
    set_language_config("toml", rules, cx);

    cx.new(|cx| {
        EditorState::new(window, cx)
            .language("toml")
            .auto_close(true)
            .smart_indent(false)
    })
}
```

`set_language_config` replaces the rules for a language across the
application; editors already open pick them up on their next edit. A
language with no rules of its own uses `LanguageConfig::default()`, which
pairs round, square and curly brackets and both kinds of quote.

Delimiters are strings, so a pair may be several characters long. Leaving
`auto_closing_pairs` unset falls back to the structural `brackets`; an
empty list turns automatic pairs off. A closing delimiter is inserted
before whitespace, at the end of the document, or before one of the
characters in `auto_close_before`. `not_in` needs to know where strings
and comments are, which the editor learns from the language's grammar
when its grammar feature is on.

`IndentationRules::new(increase, decrease)` takes two compiled regular
expressions, tested on Enter against the text before and after the caret.

## Basic usage

Create the state once, keep it in your view, and render an `Editor` for it.

```rust
use isonomic_ui::component::input::{Editor, EditorState, TabSize};
use isonomic_ui::*;

struct ScriptView {
    script: Entity<EditorState>,
}

impl ScriptView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let script = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("python")
                .tab_size(TabSize {
                    hard_tabs: false,
                    tab_size: 4,
                })
                .folding(true)
                .line_number(true)
                .default_value("def greet(name):\n    return f\"Hi, {name}\"\n")
        });
        Self { script }
    }
}

impl Render for ScriptView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Editor::new(&self.script).h(px(280.))
    }
}
```

The language picks the highlighting. Highlighting comes from one of two
engines, each a Cargo feature of `isonomic-ui`, and neither is on by
default:

- `tree-sitter` parses the code into a tree that folding and
  language-aware editing rely on too. Every language is its own feature, such as
  `tree-sitter-rust`; `tree-sitter-languages` turns on all of them, at a
  cost of tens of megabytes.
- `syntect` covers about two hundred languages using pattern matching
  and weighs a few megabytes. Without a tree, folding goes by braces and
  editing cannot tell code from strings or comments.

```toml
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit", features = ["syntect"] }
```

With both features on, `tree-sitter` wins.

## Editor options

```rust
use isonomic_ui::component::input::EditorState;
use isonomic_ui::*;

fn settings_file(source: SharedString, window: &mut Window, cx: &mut App) -> Entity<EditorState> {
    cx.new(|cx| {
        EditorState::new(window, cx)
            .language("json")
            .line_number(true)
            .folding(true)
            .indent_guides(true)
            .show_whitespaces(true)
            .soft_wrap(false)
            .scroll_bounce(true)
            .default_value(source)
    })
}
```

`scroll_bounce(true)` lets content taller than the editor overscroll past
its ends and spring back under precise trackpad scrolling. The line
numbers move with the code while the frame and scrollbar stay where they
are. Line-by-line mouse wheels never bounce.

## Manual completions

The `ShowCompletions` action asks the completion provider for suggestions
without typing anything. It has no default shortcut, so pick one that
suits your platform and does not clash with input-method keys.

```rust
use isonomic_ui::component::input::{EditorState, ShowCompletions};
use isonomic_ui::*;

fn suggest_in_focused_editor(window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(ShowCompletions), cx);
}

fn suggest_in(editor: &Entity<EditorState>, window: &mut Window, cx: &mut App) {
    editor.update(cx, |state, cx| state.show_completions(window, cx));
}
```

A disabled or read-only editor, or one with no provider, sends no request.

## Hover from the keyboard

Give the editor a `HoverProvider` through `lsp_mut().hover_provider` and
resting the pointer on a word opens a popover with what the provider says
about it. The popover goes away on Escape, on an edit, when the
caret moves or when focus leaves.

## Keyboard shortcuts and column selection

These bindings apply while the editor has focus. On macOS, Option is Alt.

| What it does | Windows | macOS | Linux |
| --- | --- | --- | --- |
| New caret on the line above or below | `ctrl-alt-up`, `ctrl-alt-down` | `cmd-alt-up`, `cmd-alt-down` | `shift-alt-up`, `shift-alt-down` |
| Extend all selections one character | `shift-left`, `shift-right` | the same | the same |
| Extend all selections one word | `ctrl-shift-left`, `ctrl-shift-right` | `alt-shift-left`, `alt-shift-right` | either pair |
| New caret where you click | Alt and click | Option and click | Alt and click |

Escape drops the extra carets and keeps the main one.

Windows also extends by a character with `shift-alt-left` and
`shift-alt-right`. Typing or deleting edits
at every cursor at once. Ctrl+Alt+Up / Down is left unbound on Linux
because many desktops switch workspaces with it.

## Search

The editor has its own search panel. With the editor focused, `Ctrl-F`
(or `Cmd-F` on macOS) opens it; Enter moves forward through the matches,
Shift+Enter moves back, and Escape closes the panel.

```rust
use isonomic_ui::component::input::EditorState;
use isonomic_ui::*;

fn open_find(editor: &Entity<EditorState>, cx: &mut App) {
    editor.update(cx, |state, cx| state.open_search(false, cx));
}

fn open_find_and_replace(editor: &Entity<EditorState>, cx: &mut App) {
    editor.update(cx, |state, cx| state.open_search(true, cx));
}

fn no_search(editor: &Entity<EditorState>, cx: &mut App) {
    editor.update(cx, |state, cx| state.set_searchable(false, cx));
}
```

Search is on by default. In a read-only editor you can still find text,
but the panel offers no replace row.

### Custom search UI

You can drive the matching yourself and draw your own search bar.
`set_search_query` starts a search, and matches stay highlighted until
you call `close_search`. An editor built with `searchable(false)` never opens
its own panel and lets `Ctrl-F` / `Cmd-F` reach its ancestors, so your view
can bind the shortcut to its own field.

```rust
use isonomic_ui::component::input::EditorState;
use isonomic_ui::*;

fn find_all(editor: &Entity<EditorState>, word: &str, cx: &mut App) -> String {
    editor.update(cx, |state, cx| {
        state.set_search_query(word, true, cx);
        state.next_search_match(cx);
    });
    let matcher = &editor.read(cx).search_session().matcher;
    format!("{} found, label {}", matcher.len(), matcher.label())
}

fn rename_everywhere(
    editor: &Entity<EditorState>,
    to: &str,
    window: &mut Window,
    cx: &mut App,
) -> usize {
    editor.update(cx, |state, cx| {
        let count = state.replace_all_search_matches(to, window, cx);
        state.close_search(cx);
        count
    })
}
```

`previous_search_match` steps back, and `replace_current_search_match`
replaces one match and moves on. The `Search` action is what the shortcut
dispatches; handle it on the view that owns your search field.

## Decorations

A decorations collection styles ranges of text. Keep the handle it returns
to change or clear that set later; the ranges follow edits.

```rust
use isonomic_ui::component::input::{EditorState, TextDecoration, TextDecorationCollection};
use isonomic_ui::*;

fn underline_todo(editor: &Entity<EditorState>, cx: &mut App) -> TextDecorationCollection {
    let text = editor.read(cx).value();
    let start = text.find("TODO").unwrap_or(0);
    let style = HighlightStyle {
        font_weight: Some(FontWeight::BOLD),
        ..Default::default()
    };
    editor.update(cx, |state, cx| {
        state.create_decorations_collection(vec![TextDecoration::new(start..start + 4, style)], cx)
    })
}
```

### Geometric range decorations

A `RangeDecorationCollection` fills a range or draws a thin frame around
it. These marks only paint: they take no space, catch no pointer events
and never take focus.

```rust
use isonomic_ui::component::input::{
    EditorState, RangeDecoration, RangeDecorationCollection, RangeDecorationStyle,
};
use isonomic_ui::*;

fn review_marks(editor: &Entity<EditorState>, cx: &mut App) -> RangeDecorationCollection {
    let marks = editor.update(cx, |state, cx| {
        state.create_range_decorations_collection(
            vec![
                RangeDecoration::new(0..12).with_style(RangeDecorationStyle::Fill),
                RangeDecoration::new(30..41),
            ],
            cx,
        )
    });
    marks.append(vec![RangeDecoration::new(50..58)], cx);
    marks
}
```

A collection holds just the entries given to it, so two features never
clobber one another. `set` replaces them, `append` adds more, `clear`
empties the collection for reuse and `dispose` removes it for good;
dropping the handle leaves it in place. Ranges are byte offsets into the
UTF-8 text. Text inserted at either edge stays outside a range, text
inserted inside grows it, and deleting the whole range removes it. Undo
does not bring back a decoration an edit removed. Without `with_color`,
frames use the editor's text colour and fills the same colour faintly.

### Gutter and overview ruler decorations

Use these to flag entire lines beside the code, for example the lines a
diff added or removed. A `GutterDecorationCollection` paints a thin band
along the far side of the line numbers; an
`OverviewRulerDecorationCollection` paints onto the track of the vertical
scrollbar.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::input::{
    EditorState, GutterDecoration, GutterDecorationCollection, OverviewRulerDecoration,
    OverviewRulerDecorationCollection, OverviewRulerLane,
};
use isonomic_ui::*;

fn diff_marks(
    editor: &Entity<EditorState>,
    cx: &mut App,
) -> (
    GutterDecorationCollection,
    OverviewRulerDecorationCollection,
) {
    let (added, removed) = (cx.theme().success, cx.theme().danger);
    editor.update(cx, |state, cx| {
        let strip = state.create_gutter_decorations_collection(
            vec![
                GutterDecoration::new(20..64).with_color(added),
                GutterDecoration::new(90..90).with_color(removed),
            ],
            cx,
        );
        let track = state.create_overview_ruler_decorations_collection(
            vec![
                OverviewRulerDecoration::new(20..64)
                    .with_lane(OverviewRulerLane::Left)
                    .with_color(added.opacity(0.6)),
            ],
            cx,
        );
        (strip, track)
    })
}
```

- A non-empty range marks every line it touches. An empty range marks a
  boundary between lines, such as where lines were deleted: above the line
  when it sits at a line start, below it otherwise.
- The strip keeps its width while any gutter collection exists, so the
  text never shifts as marks come and go. It is 3 px wide unless you set
  `gutter_decorations_width`.
- The track is split into lanes: `Left`, `Center` (used when none is
  given) and `Right` cover a third each, while `Full` spans the track.
- Without `with_color`, both use the editor's text colour.

### Line decorations

A `LineDecorationProvider` paints whole rows: a band behind the row, a
colour mark in its gutter, or both. The editor asks it about the visible
rows each time it paints, so the provider owns its rows and they do not
move with edits.

```rust
use std::ops::Range;

use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::input::{EditorState, LineDecoration, LineDecorationsId};
use isonomic_ui::*;

fn flag_rows(editor: &Entity<EditorState>, rows: Vec<usize>, cx: &mut App) -> LineDecorationsId {
    editor.update(cx, |state, cx| {
        state.add_line_decorations(
            move |shown: Range<usize>, cx: &App| {
                rows.iter()
                    .filter(|row| shown.contains(row))
                    .map(|&row| {
                        LineDecoration::new(row)
                            .with_background(cx.theme().warning.opacity(0.14))
                            .with_gutter(cx.theme().warning)
                    })
                    .collect()
            },
            cx,
        )
    })
}
```

Remove a provider again with `remove_line_decorations(id, cx)`. Take
colours from `cx` inside the provider and a theme switch is picked up on
the next paint.

`display_map()` returns the editor's read-only projection of buffer lines
onto display rows. Use it for minimaps, views that scroll together or
conversions between buffer and display positions; its `version()` changes
on edits, rewrapping and folding, never on scrolling.

## Value and events

```rust
use isonomic_ui::component::input::{EditorState, InputEvent};
use isonomic_ui::*;

struct Draft {
    editor: Entity<EditorState>,
    saved: SharedString,
    _watch: Subscription,
}

impl Draft {
    fn new(editor: Entity<EditorState>, cx: &mut Context<Self>) -> Self {
        let watch = cx.subscribe(&editor, |this, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.saved = state.read(cx).value();
                cx.notify();
            }
        });
        Self {
            editor,
            saved: SharedString::default(),
            _watch: watch,
        }
    }

    fn load(&mut self, text: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.editor
            .update(cx, |state, cx| state.set_value(text, window, cx));
    }
}
```

`set_value` is silent: it emits no event and clears the undo history. For
step-by-step syncing, subscribe to `InputEditsEvent`, which carries each
edit in order. To keep a selection's direction, save `selected_range()`
with `is_selection_reversed()` and restore both with
`set_selected_range_with_direction`.

## Sizing to content

`display_map().wrap_row_count()` tells how many rows wrapped text takes,
which lets you make a read-only editor exactly as tall as its content. The
count is ready after the first layout; to have it earlier, call `prewrap` after setting the value
with the font, font size and width of the text area.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::input::EditorState;
use isonomic_ui::*;

fn snippet_rows(text: SharedString, width: Pixels, window: &mut Window, cx: &mut App) -> usize {
    let size = cx.theme().mono_font_size;
    let code_font = Font {
        family: cx.theme().mono_font_family.clone(),
        ..window.text_style().font()
    };
    let editor = cx.new(|cx| {
        let mut state = EditorState::new(window, cx)
            .default_value(text)
            .line_number(false);
        state.prewrap(code_font, size, width, cx);
        state
    });
    editor.read(cx).display_map().wrap_row_count()
}
```

Pass the width of the text area alone: the editor minus its padding, and
minus the gutter if line numbers are on. The font must match what the editor really draws with.

## Font

By default code uses the theme's monospace family and size (the
`mono_font_family` and `mono_font_size` fields), and each row is one and a
half times the size. Text styles you set on the `Editor` override that, and the row height follows the size.

```rust
use isonomic_ui::component::input::{Editor, EditorState};
use isonomic_ui::*;

fn small_code(state: &Entity<EditorState>) -> impl IntoElement {
    Editor::new(state).text_sm()
}

fn chosen_font(state: &Entity<EditorState>) -> impl IntoElement {
    Editor::new(state).font_family("Iosevka").text_size(px(14.))
}
```

### Line-number style

`gutter_style` changes how the line numbers look on one `Editor`. Set
only what should differ; the rest follows the editor.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::input::{Editor, EditorState, GutterStyle};
use isonomic_ui::*;

fn quiet_numbers(state: &Entity<EditorState>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    Editor::new(state).gutter_style(
        GutterStyle::new()
            .gap(px(10.))
            .line_number_color(theme.muted_foreground.opacity(0.7))
            .active_line_number_color(theme.foreground)
            .font_size(px(12.)),
    )
}
```

## Sizes

When an editor sits in a form with inputs and text areas, give it the same
`Sizable` size so the padding matches. The size changes only the padding,
never the code font.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::input::{Editor, EditorState};
use isonomic_ui::*;

fn sized(state: &Entity<EditorState>) -> impl IntoElement {
    div()
        .child(Editor::new(state).large())
        .child(Editor::new(state).xsmall())
}
```

## Appearance

```rust
use isonomic_ui::component::input::{Editor, EditorState};
use isonomic_ui::*;

fn framed(state: &Entity<EditorState>) -> impl IntoElement {
    Editor::new(state)
        .h(px(420.))
        .bordered(true)
        .disabled(false)
        .readonly(false)
        .accessibility_label("Build script")
}

fn preview(state: &Entity<EditorState>) -> impl IntoElement {
    Editor::new(state).readonly(true)
}
```

A read-only editor keeps its usual look, and you can still focus it,
select, copy and search; what it refuses is changes from the person typing, while calls
such as `set_value` keep working. A disabled editor is dimmed and ignores
input altogether.

Source: [`editor.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/input/editor.rs)
