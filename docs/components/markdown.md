# Markdown

`TextView` draws formatted text: Markdown, or a small subset of HTML. It
handles headings, lists, quotes, tables, code blocks, links and images,
lets the reader select and copy, can put actions on code blocks, and takes
plugins for syntax of your own.

The parsing, layout and selection live in the kit's base crate; the
`text` module of the components re-exports them and fits the colours to
the active theme.

Text in a `TextView` can be selected unless you turn that off with
`selectable(false)`. The selection is shared with the rest of the window,
so a drag can run from one text view into the next.

## Import

```rust
use isonomic_ui::component::text::{TextView, markdown};
```

## Usage

### Markdown

`markdown` is the quickest way to show a piece of Markdown. It identifies
the view by the place in your code where it is called.

```rust
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

fn release_notes() -> impl IntoElement {
    markdown("## Version 4.2\n\nSearch is *faster* and keeps **your filters**.").scrollable(true)
}
```

Build a `TextView` yourself when the view needs an id you choose, such as
one per message in a list:

```rust
use isonomic_ui::component::text::TextView;
use isonomic_ui::*;

fn message_body(index: usize, body: SharedString) -> impl IntoElement {
    TextView::markdown(("message-body", index), body)
}
```

### HTML

```rust
use isonomic_ui::component::text::TextView;
use isonomic_ui::*;

fn html_snippet() -> impl IntoElement {
    TextView::html("legal-note", "<p>Prices include <em>all</em> taxes.</p>")
}
```

### Inside a colored surface

A text view with no `style(...)` of its own takes the text colour of its
container. On a surface that inverts the page, such as a filled bubble,
links, quiet text, code and table fills, borders and the selection are all
worked out from that colour, and code is drawn without syntax colours, so
nothing needs restyling:

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleVariant};
use isonomic_ui::component::text::TextView;
use isonomic_ui::*;

fn own_reply(text: SharedString) -> impl IntoElement {
    Bubble::new()
        .with_variant(BubbleVariant::Filled)
        .child(TextView::markdown("own-reply", text))
}
```

### Clamp to a number of lines

`max_lines(n)` shows a short preview of a long document, for instance
behind a "Show more" button. The height is capped at `n` lines of body
text, and no line is ever drawn half: a line that would cross the bottom
edge is dropped whole, whether it belongs to a paragraph, a list, a
heading, a code block or a table.

```rust
use isonomic_ui::component::text::TextView;
use isonomic_ui::*;

fn teaser(article: SharedString) -> impl IntoElement {
    TextView::markdown("article-teaser", article).max_lines(4)
}
```

Content with less than a line's worth on screen is skipped, so a table row
never leaves a stray border; larger content, such as an image, is cut at
the edge.

`TextViewState::is_clamped()` reports whether the last frame actually cut
something, which tells you whether to offer an expand button. `max_lines`
counts body lines and only applies when the view sizes to its content, not
when it is `scrollable`.

### Align paragraphs

`paragraph_align` sets where the rows of every paragraph sit in the view's
width:

- `ParagraphAlign::Start` and `ParagraphAlign::End` follow the paragraph's
  direction: in a right-to-left application the start is the right edge.
- `ParagraphAlign::Center` centres each row.
- `ParagraphAlign::Justify` widens the spaces between words until each row
  fills the width. The last row of a paragraph, a row that ends in a hard
  line break and a row of one word keep the start alignment.

Spaces at the end of a row hang past the edge it is aligned to, so the last
word meets the edge; spaces starting a paragraph are kept as written. The
alignment also applies to the paragraphs inside table cells. Selection, the
caret and clicks follow the rows where they are drawn under every alignment.

```rust
use isonomic_ui::component::text::{ParagraphAlign, TextView};
use isonomic_ui::*;

fn article(body: SharedString) -> impl IntoElement {
    TextView::markdown("article", body).paragraph_align(ParagraphAlign::Justify)
}
```

Without `paragraph_align`, paragraphs follow the text alignment of the
element around the view. An editor that hands the view its own block tree
sets the alignment and the direction per paragraph with
`Paragraph::with_align` and `Paragraph::with_direction`:

```rust
use isonomic_ui::base::LayoutDirection;
use isonomic_ui::base::text::editor_host::{InlineNode, Paragraph, ParagraphAlign};

fn quoted(text: &str) -> Paragraph {
    let mut paragraph = Paragraph::default();
    paragraph.push(InlineNode::new(text.to_string()));
    paragraph
        .with_align(ParagraphAlign::End)
        .with_direction(LayoutDirection::Rtl)
}
```

### Fade in streamed text

An assistant's answer arrives a few words at a time. With
`stream_fade(true)` each new piece fades in where it appears instead of
jumping onto the screen:

```rust
use isonomic_ui::component::text::{TextView, TextViewState};
use isonomic_ui::*;

struct Answer {
    text: Entity<TextViewState>,
}

impl Answer {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            text: cx.new(|cx| TextViewState::markdown("", cx)),
        }
    }

    fn on_chunk(&mut self, chunk: &str, cx: &mut Context<Self>) {
        self.text.update(cx, |state, cx| state.push_str(chunk, cx));
    }
}

impl Render for Answer {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        TextView::new(&self.text).stream_fade(true)
    }
}
```

Only new text fades: what `push_str` adds, or a `set_text` that extends the
text, eases in over a little under 300 ms, long enough for consecutive
chunks to blend. Code and table cells fade too. Replaced content, and
everything under reduced motion, appears at once.

`motion(...)` takes a `TextViewMotion` to set your own duration or easing,
or to reveal each chunk one word at a time.

### Highlight ranges

To mark search results or a cited passage, paint ranges with
`set_range_highlights`. The search is yours: look for ranges in
`rendered_text()`, the text as the reader sees it, and pass them back with
a colour each, a stronger one for the current hit:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::text::{RangeHighlight, RangeHighlightError, TextViewState};
use isonomic_ui::*;

fn mark_hits(
    state: &mut TextViewState,
    needle: &str,
    focused: usize,
    cx: &mut Context<TextViewState>,
) -> Result<(), RangeHighlightError> {
    let soft = cx.theme().info.opacity(0.25);
    let strong = cx.theme().info.opacity(0.6);
    let shown = state.rendered_text();
    let mut marks = Vec::new();
    if !needle.is_empty() {
        for (n, (at, hit)) in shown.as_str().match_indices(needle).enumerate() {
            let tint = if n == focused { strong } else { soft };
            marks.push(RangeHighlight::new(at..at + hit.len(), tint));
        }
    }
    state.set_range_highlights(marks, cx)
}
```

`rendered_text()` is the text a plain copy gives, with markup, escapes and
list markers gone. Offsets are UTF-8 bytes, as `str` searches return them.

Highlights are painted under the text and the selection, so layout, links
and copying are unchanged; later ones paint over earlier ones. Gaps between
blocks and table cells, custom and HTML blocks, and inline plugin objects
are never painted. A range that is reversed, past the end or inside a
character rejects the whole set.

A highlight stays with its block while that block's text is unchanged, so
streamed text keeps earlier highlights; in a table, an edited row and the
rows after it lose theirs. The view notifies when its text changes: search
the new `rendered_text()` again and set the ranges in the same update.
`<mark>` and syntax colours paint over a highlight, highlights do not fade
with streamed text, and HTML views refuse them.

If your ranges point into the Markdown source instead, for example the
passages people comment on, as `selected_source_range()` reports them,
turn each into a shown range with `range_for_source`:

```rust
use std::ops::Range;

use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::text::{RangeHighlight, RangeHighlightError, TextViewState};
use isonomic_ui::*;

fn mark_notes(
    state: &mut TextViewState,
    source: &str,
    notes: &[Range<usize>],
    cx: &mut Context<TextViewState>,
) -> Result<(), RangeHighlightError> {
    let shown = state.rendered_text();
    // Until the new source is parsed the view still shows the old one, so
    // wait for the next notify before converting.
    if shown.source() != source {
        return Ok(());
    }
    let tint = cx.theme().warning.opacity(0.3);
    let marks: Vec<_> = notes
        .iter()
        .filter_map(|note| shown.range_for_source(note.clone()))
        .map(|range| RangeHighlight::new(range, tint))
        .collect();
    state.set_range_highlights(marks, cx)
}
```

`range_for_source` returns the smallest shown range covering what the
source range draws. Pure syntax (emphasis markers, `#`, bullets, fences,
table pipes, link targets) draws nothing, so `**bold**` and `bold` give the
same range, and touching part of `&amp;` or of a plugin's source takes the
whole character or object.

`rendered_text().source()` gives the input of the latest finished parse.
Right after `set_text` it may still be the old document, so compare it with
your source first, as above. Conversion returns `None` for empty or invalid
ranges, ranges that draw nothing, and for HTML content.

### Scroll to a range

`reveal_range` brings part of the same text on screen, say the next search
hit after the reader presses Enter:

```rust
use std::ops::Range;

use isonomic_ui::component::text::{RangeHighlightError, TextViewState};
use isonomic_ui::*;

fn show_hit(
    state: &Entity<TextViewState>,
    hit: Range<usize>,
    cx: &mut App,
) -> Result<(), RangeHighlightError> {
    state.update(cx, |state, cx| state.reveal_range(hit, cx))
}
```

The view scrolls until the range's first line shows, and stays put if it
already does. A `scrollable` view scrolls itself; one that sizes to its
content scrolls the `list` around it once its row is laid out. In any other
scrolling element, scroll from `on_reveal`, which gets the line's bounds in
window coordinates:

```rust
use isonomic_ui::component::text::{TextView, TextViewState};
use isonomic_ui::*;

fn in_scroll_area(state: &Entity<TextViewState>, handle: &ScrollHandle) -> impl IntoElement {
    let handle_for_reveal = handle.clone();
    let view = TextView::new(state).on_reveal(move |line, _window, _cx| {
        let frame = handle_for_reveal.bounds();
        let mut offset = handle_for_reveal.offset();
        if line.top() < frame.top() {
            offset.y += frame.top() - line.top();
        } else if line.bottom() > frame.bottom() {
            offset.y -= line.bottom() - frame.bottom();
        }
        handle_for_reveal.set_offset(offset);
    });
    div()
        .id("doc-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(handle)
        .child(view)
}
```

Only the latest request counts, and it is dropped if its text changes, if
`max_lines` clamps the view, or if it cannot be shown within a second.

`Ok(())` only means the range was valid and the request taken.

## Touch Selection

On touch screens a long press selects a word and follows the finger.
Lifting it shows handles at both ends and a menu with Copy and Select All.

The window's `Root` draws the handles and the menu, so they also work
across several views; a tap elsewhere dismisses them.

## Link Click Handling

`on_link_click` lets your application decide what a link does instead of
opening it with `App::open_url`. The callback gets the resolved URL and the
`ClickEvent`, so it can tell mouse buttons, keyboard presses, touch and
modifier keys apart:

```rust
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

fn help_text() -> impl IntoElement {
    markdown("Read the [setup guide](https://example.com/setup) first.").on_link_click(
        |url, event, _window, cx| {
            if event.is_right_click() {
                println!("offer to copy {url}");
            } else if event.modifiers().control {
                println!("open {url} in a side panel");
            } else {
                cx.open_url(url);
            }
        },
    )
}
```

With a handler installed, the click belongs to you and the URL is not
opened for you. Without one, links open through `App::open_url` as usual.
The same callback runs for text links and for linked images.

## Task Lists

Task items in Markdown (`- [ ]`, `- [x]`) show a checkbox that does
nothing on its own. `on_task_toggle` makes them clickable. Its
`TaskToggleEvent` tells you:

- `checked()`: the state the item should have now
- `item_range()`: the byte range of the pressed item in the source,
  nested lists included
- `marker_range()`: the byte range of its `[ ]` or `[x]`

```rust
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

struct Checklist {
    source: String,
}

impl Render for Checklist {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        markdown(self.source.clone()).on_task_toggle(move |event, _window, cx| {
            let mark = if event.checked() { "[x]" } else { "[ ]" };
            let range = event.marker_range();
            let _ = this.update(cx, |list, cx| {
                list.source.replace_range(range, mark);
                cx.notify();
            });
        })
    }
}
```

The view never edits its own text: you own the source, swap the marker and
draw the new text.

## Images

Images, whether `![alt](src)` in Markdown or `<img src>` in HTML, go
through GPUI's `img` element. Where the data comes from depends on `src`:

- `http://` and `https://` images are downloaded with the application's
  HTTP client.
- `data:` images are decoded in place.
- Anything else is passed on as a URI; the view never reads files or
  assets for a document.

To decide where every image comes from, give the view an `image_source`
resolver. It is asked for each image in the document, embedded ones
included, and its answer is final:

```rust
use std::path::PathBuf;

use isonomic_ui::component::text::TextView;
use isonomic_ui::*;

fn manual_page(body: SharedString) -> impl IntoElement {
    TextView::markdown("manual", body).image_source(|uri| {
        match uri.as_ref().strip_prefix("figures/") {
            Some(name) => ImageSource::from(PathBuf::from("/opt/manual/figures").join(name)),
            None => ImageSource::from(uri.clone()),
        }
    })
}
```

A GPUI image cache around the view works too; either way the application
decides how images load.

## Markdown Plugins

`plugin(...)` adds a syntax of your own. A plugin both parses and draws
its nodes, so all the caller does is attach it:

```rust
use isonomic_ui::component::text::{
    MarkdownNode, MarkdownParseContext, MarkdownPlugin, markdown, markdown_ast,
};
use isonomic_ui::*;

struct Shortcut {
    keys: String,
}

struct ShortcutPlugin;

impl MarkdownPlugin for ShortcutPlugin {
    fn is_block(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        "shortcut"
    }

    fn parse(
        &self,
        node: &markdown_ast::Node,
        cx: &MarkdownParseContext<'_>,
    ) -> Option<MarkdownNode> {
        let markdown_ast::Node::Paragraph(para) = node else {
            return None;
        };
        let [markdown_ast::Node::Text(only)] = &para.children[..] else {
            return None;
        };
        let keys = only.value.strip_prefix("keys:")?.trim().to_owned();
        let label = format!("Press {keys}");
        let source = cx.node_source(node).unwrap_or(&only.value).to_owned();
        Some(
            MarkdownNode::new("shortcut", Shortcut { keys })
                .text(label)
                .markdown(source),
        )
    }

    fn render(&self, node: &MarkdownNode, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let keys = node
            .data::<Shortcut>()
            .map(|s| s.keys.clone())
            .unwrap_or_default();
        div().px_2().py_1().rounded_md().border_1().child(keys)
    }
}

fn with_shortcuts() -> impl IntoElement {
    markdown("To save:\n\nkeys: Ctrl S").plugin(ShortcutPlugin)
}
```

## MarkdownNode

`MarkdownNode` carries a plugin's result from `parse` to `render`.

```rust
use isonomic_ui::component::text::MarkdownNode;

struct Mention {
    handle: String,
}

fn mention_node(handle: &str) -> MarkdownNode {
    let shown = format!("@{handle}");
    MarkdownNode::new(
        "mention",
        Mention {
            handle: handle.to_owned(),
        },
    )
    .text(shown.clone())
    .markdown(shown)
}
```

- Its name links the node to the plugin that renders it.
- Its data is your parser's output, typed; get it back with
  `node.data::<T>()`.
- `text` gives the plain-text version, which selection and plain
  rendering use.
- `markdown` gives the Markdown version, used when the document is saved
  back to Markdown.

## Block Plugins

A plugin whose `is_block()` returns `true` is parsed and drawn as a block:

```rust
use isonomic_ui::component::text::{
    MarkdownNode, MarkdownParseContext, MarkdownPlugin, markdown_ast,
};

struct Divider;

impl MarkdownPlugin for Divider {
    fn is_block(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        "divider"
    }

    fn parse(
        &self,
        node: &markdown_ast::Node,
        _cx: &MarkdownParseContext<'_>,
    ) -> Option<MarkdownNode> {
        let markdown_ast::Node::ThematicBreak(_) = node else {
            return None;
        };
        Some(MarkdownNode::new("divider", ()).text("* * *"))
    }
}
```

Inline plugins keep `is_block()` false and return an
`Option<InlineElement>` from `render_inline`; wrap any element in
`InlineElement::new(...)` and set `with_baseline` if needed. The view
selects and copies it as one unit.

## Code Fences of Your Own

`MarkdownExtensions::code_fence_renderer` draws each code block, fenced or
indented, with an element of yours, such as the library's code block, and
hands it a `CodeFence` with the block's language, code and offset in the
source. The offset stays put while text is appended and no two blocks share
it, so it keys the element. Streaming keeps its cost: each append re-reads
only the last block, so a fence still being written is parsed again and the
blocks before it are not; the renderer runs for every block on each frame.

A block drawn this way is no longer the view's code block: code block
actions, the highlighter and the code block style do not apply to it, it
selects and copies as one unit (as a fenced block of Markdown), range
highlights do not reach inside it, and it appears whole rather than fading
in. The first parser that takes a node wins, so register a plugin for some
languages of its own, such as diagrams, before this one.

```rust
use isonomic_ui::component::text::{MarkdownExtensions, TextView, TextViewState};
use isonomic_ui::{ElementId, Entity};
use isonomic_ui_extra::code_block::CodeBlock;

fn answer(state: &Entity<TextViewState>) -> TextView {
    let fences = MarkdownExtensions::default().code_fence_renderer(|fence, _, _| {
        let id = ElementId::NamedInteger("fence".into(), fence.offset as u64);
        let block = CodeBlock::new(id, fence.code.clone());
        match fence.lang.clone() {
            Some(lang) => block.language(lang),
            None => block,
        }
    });
    TextView::new(state).markdown_extensions(fences)
}
```

## YAML Frontmatter

Frontmatter is not part of standard Markdown, so it is off by default.
Turn the parser feature on and attach `FrontmatterPlugin` to show the
top-level keys as a description list:

```rust
use isonomic_ui::component::text::{FrontmatterPlugin, MarkdownExtensions, markdown};
use isonomic_ui::*;

fn post_with_metadata() -> impl IntoElement {
    markdown("---\ntitle: Moving day\nauthor: Priya\n---\nWe moved the servers on Friday.")
        .markdown_extensions(MarkdownExtensions::default().frontmatter())
        .plugin(FrontmatterPlugin::new())
}
```

Values show as plain text. Plain values and `|-` or `>-` block scalars are
read; anything more involved, like quoted values, lists or aliases, is
shown as a YAML code block so nothing is misread.

## Code Block Actions

`code_block_actions` puts your own controls on every code block:

```rust
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

fn runnable(source: SharedString) -> impl IntoElement {
    markdown(source).code_block_actions(|block, _window, _cx| {
        let language = block.lang().unwrap_or_else(|| "text".into());
        div().text_xs().child(format!("Open as {language}"))
    })
}
```

## Inline code style

`inline_code_style(StyleRefinement)` refines inline code on top of the
theme, and wins over `TextViewStyle::inline_code`. Unset properties keep
their defaults.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::text::TextView;
use isonomic_ui::*;

fn boxed_code(cx: &App) -> impl IntoElement {
    TextView::markdown("tips", "Press `Ctrl K` to search anywhere.").inline_code_style(
        StyleRefinement::default()
            .px(rems(0.3))
            .rounded_sm()
            .border_1()
            .border_color(cx.theme().border),
    )
}
```

Font, size, weight, colour, decoration, background, border, corner radii
and padding can be refined. Without your own size, code is 0.875 times the
text around it, and it has no border unless you add one. Margins,
positioning and line height are not used.

## List and blockquote style

Two more refinements apply on top of the theme: `list_style` for list
markers and `blockquote_style` for quotes. Unset properties keep their
defaults.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::text::TextView;
use isonomic_ui::*;

fn accented(cx: &App) -> impl IntoElement {
    let accent = cx.theme().success;
    TextView::markdown("plan", "- Draft\n- Review\n\n> Ship on Thursday.")
        .list_style(StyleRefinement::default().text_color(accent))
        .blockquote_style(StyleRefinement::default().border_color(accent))
}
```

The list refinement styles each item's marker column, which by default is
quiet, right-aligned and as wide as the list indent. Text properties change
the marker, box properties the column, and the text colour also outlines an
empty task box. `list_indent`, `list_marker_gap` and `list_marker_color`
cover the usual cases, with `bullet_` and `ordered_` variants for one kind
of list.

The quote refinement styles the quote's container, which by default has
quiet text, a 2 pixel bar on the left and some padding. Border properties
change the bar; text, fill, padding and rounding change the quote. Blocks
inside keep their own explicit styles.