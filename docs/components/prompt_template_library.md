# Prompt template library

A library of saved prompts with blanks in them. People type straight into
the sentence, see the finished prompt come together in a preview below, and
can use it as soon as every blank holds something.

## When to use

- Products where the same prompts come back with small changes: summaries,
  release notes, outreach emails, bug reports
- Next to the message box of a chat, where someone chooses a stored
  prompt, completes it and sends it off
- Shared team prompts where the wording is fixed and only a few words
  change each time

## When not to use

- Free writing: when nothing repeats, a plain composer is quicker
- Long templates with many blanks: beyond roughly six, a labelled form is
  easier to read than a sentence full of fields
- Picking a command or an action: use
  [`CommandPalette`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/command_palette.rs)

## Installation

Add the kit and its extra components to your application. The library
lives in the `isonomic-ui-extra` crate.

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

The library is an entity: it owns the search, the text field of every
blank and what has been typed. Write each blank in the body as `{name}`,
then describe it with a `PromptVariable` for a placeholder or a starting
value.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::prompt_template_library::{
    PromptTemplate, PromptTemplateLibrary, PromptVariable,
};

struct Prompts {
    library: Entity<PromptTemplateLibrary>,
}

impl Prompts {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let library = cx.new(|cx| {
            PromptTemplateLibrary::new(window, cx)
                .template(
                    PromptTemplate::new(
                        "standup",
                        "Standup notes",
                        "Turn these notes into a standup update for {team}, under {words} words.",
                    )
                    .category("Team")
                    .variable(PromptVariable::new("team").description("team name"))
                    .variable(PromptVariable::new("words").default("120")),
                )
                .template(
                    PromptTemplate::new(
                        "bug",
                        "Bug report",
                        "Write a bug report for {feature} that fails when {trigger}.",
                    )
                    .category("Engineering")
                    .variable(PromptVariable::new("feature").description("feature"))
                    .variable(PromptVariable::new("trigger").description("what happens")),
                )
        });
        Self { library }
    }
}

impl Render for Prompts {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.library.clone()
    }
}
```

## Examples

### Chosen from your view, with descriptions

`chosen` picks the template shown first; otherwise it is the first one
added. Call `choose` on the entity to switch later, for example when your
app restores the last prompt someone used, and listen for
`PromptLibraryEvent::Selected` to remember it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::prompt_template_library::{
    PromptLibraryEvent, PromptTemplate, PromptTemplateLibrary, PromptVariable,
};

struct RememberedPrompt {
    library: Entity<PromptTemplateLibrary>,
    last_chosen: SharedString,
    _events: Subscription,
}

impl RememberedPrompt {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let library = cx.new(|cx| {
            PromptTemplateLibrary::new(window, cx)
                .template(
                    PromptTemplate::new(
                        "tweet",
                        "Launch post",
                        "Announce {product} to {audience}.",
                    )
                    .variable(PromptVariable::new("product").description("what launches"))
                    .variable(PromptVariable::new("audience").description("who it is for")),
                )
                .template(PromptTemplate::new(
                    "faq",
                    "FAQ answer",
                    "Answer this question in a friendly tone: {question}",
                ))
                .chosen("faq")
        });
        let events = cx.subscribe(&library, |this, _, event: &PromptLibraryEvent, cx| {
            if let PromptLibraryEvent::Selected(id) = event {
                this.last_chosen = id.clone();
                cx.notify();
            }
        });
        Self {
            library,
            last_chosen: "faq".into(),
            _events: events,
        }
    }

    fn restore(&mut self, cx: &mut Context<Self>) {
        let id = self.last_chosen.clone();
        self.library
            .update(cx, |library, cx| library.choose(&id, cx));
    }
}
```

### Into the composer, with your own labels

`title` and `use_label` change the heading and the button. When Use is
pressed with every blank filled, the library emits
`PromptLibraryEvent::Used` with the finished prompt and the value of each
blank; pass the prompt to your composer from there.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::prompt_template_library::{
    PromptLibraryEvent, PromptTemplate, PromptTemplateLibrary,
};

struct Composer {
    library: Entity<PromptTemplateLibrary>,
    draft: String,
    _events: Subscription,
}

impl Composer {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let library = cx.new(|cx| {
            PromptTemplateLibrary::new(window, cx)
                .title("Saved prompts")
                .use_label("Insert")
                .template(PromptTemplate::new(
                    "recap",
                    "Meeting recap",
                    "Recap the meeting about {topic} with decisions and owners.",
                ))
        });
        let events = cx.subscribe(
            &library,
            |this, _, event: &PromptLibraryEvent, cx| match event {
                PromptLibraryEvent::Used { prompt, .. } => {
                    this.draft = prompt.clone();
                    cx.notify();
                }
                PromptLibraryEvent::Copied(_) | PromptLibraryEvent::Selected(_) => {}
            },
        );
        Self {
            library,
            draft: String::new(),
            _events: events,
        }
    }
}
```

## API reference

### PromptTemplateLibrary

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PromptTemplateLibrary::new` | `(&mut Window, &mut Context<PromptTemplateLibrary>)` | none | An empty library with its search field. |
| `template` | `PromptTemplate` | none | Adds a template; the first one added is chosen unless `chosen` says otherwise. |
| `chosen` | `impl Into<SharedString>` | first template | The id of the template shown first. |
| `choose` | `(&SharedString, &mut Context<PromptTemplateLibrary>)` | none | Switches to another template and emits `Selected`. |
| `title` | `impl Into<SharedString>` | `"Prompts"` | The heading above the list. |
| `use_label` | `impl Into<SharedString>` | `"Use prompt"` | The label of the use button. |
| `PromptLibraryEvent::Selected` | `SharedString` | none | Another template was chosen. |
| `PromptLibraryEvent::Used` | `{ id, prompt: String, values: Vec<(SharedString, String)> }` | none | Use was pressed with every blank filled. |
| `PromptLibraryEvent::Copied` | `String` | none | The finished prompt was copied to the clipboard. |

### PromptTemplate and PromptVariable

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PromptTemplate::new` | `(id, title, body)` | none | A saved prompt; blanks in the body are written `{name}`. |
| `category` | `impl Into<SharedString>` | none | A tag shown beside the title. |
| `tone` | `impl Into<Hsla>` | next colour | The colour of the category tag. |
| `variable` | `PromptVariable` | none | Describes one of the blanks. |
| `PromptVariable::new` | `impl Into<SharedString>` | none | Matches the blank `{name}` in the body. |
| `description` | `impl Into<SharedString>` | none | Shown as the field's placeholder. |
| `default` | `impl Into<SharedString>` | empty | What the blank holds at first. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Up` or `Down` | Moves through the list from the search field or the list, opening each template on the way |
| `Home` or `End` | Goes straight to the top or bottom template |
| `Escape` | Empties the search when it holds text |
| `Tab` | Goes through the blanks of the sentence, then Copy and Use |
| `Enter` | Inside a blank, hops to the next one still empty; when none is left, it uses the prompt |

## Accessibility

- Every blank is a real text field, with its description as placeholder
- The row under the template says how many blanks are left, and the
  header counts how many are filled
- Use is disabled until the prompt is complete

## Motion

- The part being typed is highlighted in the preview, so it is easy to see
  where each blank lands
- Copy turns into a check mark with "Copied" after a copy
- Rows fade their background in as the pointer passes over them

## Responsive behavior

- The card fills its container up to 700 px, with a 250 px list on the left
- Each field grows with what is typed in it and never gets wider than the
  line, so the sentence wraps like text
- Colours come from the active theme and follow it between light and dark

## Notes

- Blank names use letters, digits, `-` or `_`; a name that appears twice is
  one field, and any other braces stay as plain text
- Values are kept per template, so switching away and back keeps what was
  typed
- The token count is a guess of about four characters per token; run the
  prompt through your tokenizer when you need the real figure
- Category tags take colours in the order categories first appear; set
  `tone` on a template to choose one

## Related

- [`PromptComposer`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  the box where a prompt is written and sent, with its attachments and
  controls
- [`CommandPalette`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/command_palette.rs):
  search and run any action from one field
- [`WritingAssistantCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/writing_assistant_card.rs):
  a writing card with suggestions and streamed replies

## Guides

- [`PromptSuggestions`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_suggestions.rs)
  and
  [`ChatThread`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/chat_thread.rs)
  are the other parts of a chat screen: starting suggestions and the
  conversation itself. The gallery's
  [chat screen](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/gallery/src/stories/screens/chat_screen.rs)
  puts them together.
