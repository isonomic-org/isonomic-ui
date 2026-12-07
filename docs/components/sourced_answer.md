# Sourced answer

A finished answer tied to the sources behind it. Every cited sentence ends
in numbered markers: pointing at a marker tints its sentence and lights up
its source, and pressing it unfolds the quoted passage with the words it
shares with the answer marked.

## Overview

An answer card for checking claims. The head shows how many sources were
used and how many pages were read, the body is the answer with its
markers, and a row of numbered chips names each source. Two optional
extras go further: a small preview card that floats by the pointer while
it rests on a marker, and a panel that lists every source with where it
comes from and how many sentences cite it.

## When to use

- Search, research and support answers, where a reader wants to see which
  sentence rests on which source before trusting it.
- Results from a retrieval step that kept, for every claim, the passage
  it relied on: the card displays that very passage.
- Once an answer is complete and the job is to verify it, rather than to
  watch it arrive.

## When not to use

- Answers still streaming in, with follow-up questions and feedback: use
  the chat thread.
- Small talk with nothing to cite: an ordinary message weighs less.
- Long reports that cite dozens of sources: the chip row suits a handful.

## Installation

The answer lives in the `isonomic-ui-extra` crate, which builds on
`isonomic-ui`. Add both to your application.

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

Add the sources first, then the answer one segment at a time. A segment is
usually one sentence; `cite` names a source by id and adds one marker for
it. Keep the space between sentences inside the text.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::sourced_answer::{AnswerSegment, AnswerSource, SourcedAnswer};

fn leave_answer() -> impl IntoElement {
    SourcedAnswer::new("leave")
        .source(
            AnswerSource::new("handbook", "Staff handbook")
                .page_title("Annual leave")
                .site("intranet.example")
                .quote("Full-time staff receive 25 days of paid leave each calendar year."),
        )
        .source(
            AnswerSource::new("memo", "HR memo")
                .page_title("Carrying leave over")
                .date("Jan 8, 2026")
                .quote("Up to five unused days may be carried into the next year."),
        )
        .segment(AnswerSegment::new("You get 25 days of paid leave a year.").cite("handbook"))
        .segment(
            AnswerSegment::new(" Up to five days you don't use can move to next year.")
                .cite("memo"),
        )
}
```

## Examples

### From your model's citations

Build the segments from whatever your pipeline returns. Ids that match no
source are skipped, so a citation the model made up never shows a broken
marker. `mark` picks the exact phrase to highlight in a passage; without
it, the longer words the passage shares with its citing sentences are
marked.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::sourced_answer::{AnswerSegment, AnswerSource, SourcedAnswer};

struct Claim {
    sentence: SharedString,
    source_ids: Vec<SharedString>,
}

struct Passage {
    id: SharedString,
    title: SharedString,
    text: SharedString,
    exact: Option<SharedString>,
}

fn from_pipeline(claims: &[Claim], passages: &[Passage]) -> impl IntoElement {
    let answer = passages.iter().fold(SourcedAnswer::new("rag"), |answer, p| {
        let source = AnswerSource::new(p.id.clone(), p.title.clone()).quote(p.text.clone());
        let source = match &p.exact {
            Some(phrase) => source.mark(phrase.clone()),
            None => source,
        };
        answer.source(source)
    });
    claims.iter().fold(answer, |answer, claim| {
        let segment = claim
            .source_ids
            .iter()
            .fold(AnswerSegment::new(claim.sentence.clone()), |segment, id| {
                segment.cite(id.clone())
            });
        answer.segment(segment)
    })
}
```

### Opening a passage first and following what readers inspect

`default_open` unfolds one passage on first render. `on_preview_change`
reports every passage that opens, switches or closes, and `on_open_source`
takes over the "Open source" button. `action` adds a button to the last
row of the card.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::sourced_answer::{AnswerSegment, AnswerSource, SourcedAnswer};

fn tracked() -> impl IntoElement {
    SourcedAnswer::new("tracked")
        .pages_read(14)
        .source(
            AnswerSource::new("spec", "Battery spec")
                .url("https://docs.example/battery")
                .quote("The pack holds 72 kWh and charges to 80 percent in 30 minutes."),
        )
        .segment(AnswerSegment::new("It reaches 80 percent in half an hour.").cite("spec"))
        .default_open("spec")
        .on_preview_change(|open, _window, _cx| match open {
            Some(id) => println!("reading {id}"),
            None => println!("passage closed"),
        })
        .on_open_source(|id, _window, _cx| println!("open {id} in the side panel"))
        .action("Ask a follow-up", |_window, _cx| println!("follow-up"))
}
```

## API reference

### SourcedAnswer

[`SourcedAnswer`] is a `RenderOnce` element that implements `Styled`. It
keeps which passage is open in window state keyed by its id.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `impl Into<ElementId>` | required | Creates an empty answer. |
| `source` | `AnswerSource` | none | Adds a source; sources are numbered in the order added. |
| `segment` | `AnswerSegment` | none | Adds the next stretch of the answer. |
| `pages_read` | `usize` | none | Shown in the head, as in "2 sources · 14 pages read". |
| `default_open` | `impl Into<SharedString>` | none | The source whose passage starts unfolded. |
| `on_open_source` | `Fn(&SharedString, &mut Window, &mut App)` | opens the url | Handles "Open source" with the source's id. |
| `on_preview_change` | `Fn(Option<&SharedString>, &mut Window, &mut App)` | none | Called when a passage opens, switches or closes. |
| `action` | `(impl Into<SharedString>, Fn(&mut Window, &mut App))` | none | A button in the last row, such as "Follow up". |
| `hover_previews` | `bool` | `false` | Floats a short preview by the pointer while it rests on a marker. |
| `sources_panel` | `bool` | `false` | Adds a header button that shows a panel of every source. |
| `default_panel_open` | `bool` | `false` | Starts with that panel open. |

### AnswerSource

| Method | Type | Description |
| --- | --- | --- |
| `new` | `(impl Into<SharedString>, impl Into<SharedString>)` | The id segments cite and the name on its chip. |
| `page_title` | `impl Into<SharedString>` | The title of the page or document, above the passage. |
| `site` | `impl Into<SharedString>` | Where it lives, such as a host name. |
| `date` | `impl Into<SharedString>` | When it was written, already formatted. |
| `url` | `impl Into<SharedString>` | Where "Open source" goes. |
| `quote` | `impl Into<SharedString>` | The passage the answer relied on. |
| `mark` | `impl Into<SharedString>` | An exact phrase to highlight in the passage; call again for more. |

### AnswerSegment

| Method | Type | Description |
| --- | --- | --- |
| `new` | `impl Into<SharedString>` | The text, spaces included. |
| `cite` | `impl Into<SharedString>` | Cites a source by id, adding one marker. |
| `new_paragraph` | none | Starts a new paragraph with this segment. |

[`SourcedAnswer`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sourced_answer.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the markers in reading order, the source chips, the passage's buttons, then the action button |
| `Enter` or `Space` | Shows or hides the passage behind a marker or chip |
| `Left`, `Right`, `Home`, `End` | Move between the source chips |
| `Up`, `Down` | Move through the rows of the sources panel |
| `Escape` | Closes the passage and returns focus to its chip |

## Accessibility

- Markers and chips are buttons named after their source, such as
  "Source 2: HR memo".
- Giving a marker or chip keyboard focus highlights exactly what
  hovering it would.
- The hover preview is a tooltip named after its source, and the sources
  panel is a labelled list whose rows say how often each source is cited.
- The last row of the card says what is being pointed at, and "Quote
  copied" after Copy quote.

## Motion

- Pointing at a marker tints its sentence and highlights its chip;
  hovering a chip shades each sentence that refers to it.
- The passage appears below the chips when opened and goes away when
  closed.
- The hover preview fades in briefly, and appears at once under the
  kit's reduced-motion setting.

## Responsive behavior

- The card fills its container up to 460 px wide.
- The chips wrap onto further rows when they do not fit, and long names
  are shortened.
- Colours come from the active theme, so the card follows light and dark
  themes.

## Notes

- Numbers follow the order sources are added, not the text: cite by id,
  and add sources in a different order to renumber them.
- Ids in `cite` that match no source are left out.
- Nothing is fetched by the card: set `quote` to the text your search
  really relied on.

## Related

- Chat thread: streamed answers with message actions.
- Deep research progress: the searching and reading that comes before an
  answer.
- Artifact panel: a document or result beside the conversation.

## Guides

- Give each sentence its own segment so its markers sit right after it.
- Prefer `mark` with the exact phrase when you know it; the automatic
  match is a fallback for passages you only have as plain text.

## Usage with your data

The same answer can open with the full list of sources, which suits a
"Sources" tab: turn on the panel and start it open. Add hover previews when
readers should glance at a source without unfolding it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::sourced_answer::{AnswerSegment, AnswerSource, SourcedAnswer};

fn sources_tab(sources: Vec<AnswerSource>, segments: Vec<AnswerSegment>) -> impl IntoElement {
    let answer = SourcedAnswer::new("sources-tab")
        .sources_panel(true)
        .default_panel_open(true)
        .hover_previews(true)
        .on_open_source(|id, _window, _cx| println!("opened {id}"));
    let answer = sources.into_iter().fold(answer, SourcedAnswer::source);
    segments.into_iter().fold(answer, SourcedAnswer::segment)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `source` / `segment` | `AnswerSource` / `AnswerSegment` | none | The sources in citation order, and the answer with its citations. |
| `sources_panel` | `bool` | `false` | Adds the panel listing every source and how often it is cited. |
| `hover_previews` | `bool` | `false` | Shows a preview by the pointer while it rests on a marker. |
| `on_open_source` | `Fn(&SharedString, &mut Window, &mut App)` | opens the url | Called when a source is opened. |
