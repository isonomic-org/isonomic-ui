// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

// The glob also carries GPUI's `test` attribute; keep the built-in one for `#[test]`.
use super::*;
use core::prelude::v1::test;
use isonomic_ui::component::scroll::ScrollableElement as _;
use std::path::PathBuf;

const SAMPLE: &str = "\
# Stepper

Moves a number up and down.

## Usage

Give it a range.

```sh
# not a heading
stepper --min 0
```

### Details

Stays in its section.

## `Options` and *more* ##

| Name | Default |
|---|---|
| min | 0 |

## Notes

- one
- two
";

#[test]
fn a_document_is_cut_at_its_sections_under_the_title() {
    let document = parse(SAMPLE);

    assert_eq!(
        document.lead.as_ref(),
        "# Stepper\n\nMoves a number up and down."
    );
    let titles: Vec<&str> = document
        .sections
        .iter()
        .map(|section| section.title.as_ref())
        .collect();
    assert_eq!(titles, ["Usage", "Options and more", "Notes"]);
    let usage = &document.sections[0].body;
    assert!(usage.starts_with("Give it a range."));
    assert!(usage.contains("# not a heading"), "a fence keeps its lines");
    assert!(usage.ends_with("Stays in its section."));
    assert_eq!(document.sections[2].body.as_ref(), "- one\n- two");
}

#[test]
fn the_shallowest_headings_cut_when_there_is_no_title() {
    let document = parse("Before.\n\n# One\n\na\n\n## Inside\n\nb\n\n# Two\n\nc\n");
    assert_eq!(document.lead.as_ref(), "Before.");
    assert_eq!(document.sections.len(), 2);
    assert_eq!(document.sections[0].body.as_ref(), "a\n\n## Inside\n\nb");
    assert_eq!(document.sections[1].title.as_ref(), "Two");

    // A lone heading is a section, not a title with nothing under it.
    let document = parse("# Only\n\ntext\n");
    assert!(document.lead.is_empty());
    assert_eq!(document.sections.len(), 1);

    // No heading at all: everything is the lead.
    let document = parse("Just text.\n\n#hashtag and #another\n");
    assert_eq!(
        document.lead.as_ref(),
        "Just text.\n\n#hashtag and #another"
    );
    assert!(document.sections.is_empty());
}

/// A directory of this test's own, removed when the test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "isonomic-gallery-docs-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("the temporary directory is writable");
        Self(dir)
    }

    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.0.join(file), text).expect("the temporary directory is writable");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_panel_without_a_file_or_with_an_empty_one_has_no_document() {
    let dir = TempDir::new("read");
    dir.write("stepper.md", SAMPLE);
    dir.write("blank.md", " \n\n");

    assert_eq!(read(&dir.0, "stepper").map(|d| d.sections.len()), Some(3));
    assert_eq!(read(&dir.0, "blank"), None);
    assert_eq!(read(&dir.0, "missing"), None);
    assert_eq!(read(&dir.0.join("nowhere"), "stepper"), None);
}

/// A panel in small: a demo's worth of room, then the documentation, in one
/// scroll area 300 high.
struct Host {
    scroll_handle: ScrollHandle,
    docs: Option<Entity<DocSections>>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).h(px(300.)).child(
            v_flex()
                .size_full()
                .overflow_y_scrollbar()
                .track_scroll(&self.scroll_handle)
                .child(div().h(px(40.)).flex_none())
                .children(self.docs.clone()),
        )
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn click(selector: &str, cx: &mut VisualTestContext) {
    let bounds = cx
        .debug_bounds(Box::leak(selector.to_owned().into_boxed_str()))
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

/// Opens a window on the documentation of `klass` out of a directory that
/// holds `files`.
fn host<'a>(
    name: &str,
    files: &[(&str, &str)],
    klass: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<Host>, &'a mut VisualTestContext) {
    let dir = TempDir::new(name);
    for (file, text) in files {
        dir.write(file, text);
    }
    cx.update(isonomic_ui::init);
    let (host, cx) = cx.add_window_view(|_, cx| {
        let scroll_handle = ScrollHandle::default();
        let docs = DocSections::from_dir(&dir.0, klass, &scroll_handle, cx);
        Host {
            scroll_handle,
            docs,
        }
    });
    draw(cx);
    (host, cx)
}

/// Three sections, each taller than the window.
fn long_document() -> String {
    let body = "A line of text.\n\n".repeat(30);
    format!("Lead.\n\n## First\n\n{body}## Second\n\n{body}## Third\n\n{body}")
}

#[isonomic_ui::test]
fn a_panel_without_a_file_draws_nothing(cx: &mut TestAppContext) {
    let (host, cx) = host("none", &[("other.md", SAMPLE)], "StepperStory", cx);

    assert!(host.read_with(cx, |host, _| host.docs.is_none()));
    assert!(cx.debug_bounds("doc-toggle-0").is_none());
}

#[isonomic_ui::test]
fn a_section_closes_and_opens_from_its_heading(cx: &mut TestAppContext) {
    let (host, cx) = host("toggle", &[("otp_input.md", SAMPLE)], "OtpInputStory", cx);
    let docs = host.read_with(cx, |host, _| host.docs.clone().expect("the file is read"));

    // Every section starts open, under its own heading.
    assert_eq!(docs.read_with(cx, |docs, _| docs.open.clone()), [true; 3]);
    let heading = cx
        .debug_bounds("doc-toggle-0")
        .expect("the heading is drawn");
    let body = cx.debug_bounds("doc-body-0").expect("the body is drawn");
    assert!(heading.bottom() <= body.top());
    assert!(body.size.height > px(0.));

    click("doc-toggle-0", cx);
    assert_eq!(
        docs.read_with(cx, |docs, _| docs.open.clone()),
        [false, true, true]
    );

    click("doc-toggle-0", cx);
    assert_eq!(docs.read_with(cx, |docs, _| docs.open.clone()), [true; 3]);

    // The button at the end of the row closes them all, then opens them all.
    click("doc-all", cx);
    assert_eq!(docs.read_with(cx, |docs, _| docs.open.clone()), [false; 3]);
    click("doc-all", cx);
    assert_eq!(docs.read_with(cx, |docs, _| docs.open.clone()), [true; 3]);
}

#[isonomic_ui::test]
fn a_name_in_the_row_brings_its_section_to_the_top(cx: &mut TestAppContext) {
    let long = long_document();
    let (host, cx) = host("jump", &[("stepper.md", &long)], "StepperStory", cx);
    let (docs, scroll_handle) = host.read_with(cx, |host, _| {
        (
            host.docs.clone().expect("the file is read"),
            host.scroll_handle.clone(),
        )
    });
    assert_eq!(scroll_handle.offset().y, px(0.));
    let view_top = scroll_handle.bounds().top();

    click("doc-jump-1", cx);
    for _ in 0..3 {
        draw(cx);
    }
    let heading = cx
        .debug_bounds("doc-toggle-1")
        .expect("the heading is drawn");
    assert_eq!(heading.top(), view_top + px(JUMP_MARGIN));
    assert!(scroll_handle.offset().y < px(0.));
    assert!(docs.read_with(cx, |docs, _| docs.jump.get().is_none()));

    // A closed section opens when the page jumps to it.
    scroll_handle.set_offset(point(px(0.), px(0.)));
    cx.update(|window, _| window.refresh());
    draw(cx);
    click("doc-all", cx);
    assert_eq!(docs.read_with(cx, |docs, _| docs.open.clone()), [false; 3]);
    click("doc-jump-2", cx);
    assert_eq!(
        docs.read_with(cx, |docs, _| docs.open.clone()),
        [false, false, true]
    );
}

#[test]
fn a_fence_closes_only_on_a_run_as_long_as_its_own() {
    let titles = |source: &str| -> Vec<String> {
        parse(source)
            .sections
            .iter()
            .map(|section| section.title.to_string())
            .collect()
    };

    // A shorter run inside a longer fence is code, and so is what follows it.
    let source = "## One\n\n````md\n```\n# inside\n```\n# still inside\n````\n\n## Two\n";
    assert_eq!(titles(source), ["One", "Two"]);

    // A run set in four or more spaces neither closes a fence nor opens one.
    assert_eq!(
        titles("## One\n\n```\n    ```\n# inside\n```\n\n## Two\n"),
        ["One", "Two"]
    );
    assert_eq!(titles("## One\n\n    ```\n\n## Two\n"), ["One", "Two"]);

    // A fence closes on its own character, with nothing after the run.
    assert_eq!(
        titles("## One\n\n~~~\n```\n# inside\n~~~ no\n# inside\n~~~~\n\n## Two\n"),
        ["One", "Two"]
    );

    // Backticks with a backtick after them are text on one line, not a fence.
    assert_eq!(titles("## One\n\n```a``` b\n\n## Two\n"), ["One", "Two"]);
}

#[test]
fn a_heading_keeps_a_hash_that_is_part_of_its_text() {
    assert_eq!(heading("## C#"), Some((2, "C#")));
    assert_eq!(heading("## C# ##"), Some((2, "C#")));
    assert_eq!(heading("## Closed ##"), Some((2, "Closed")));
    assert_eq!(heading("## ##"), Some((2, "")));
    assert_eq!(heading("#"), Some((1, "")));
    assert_eq!(heading("#hashtag"), None);
    assert_eq!(heading("    # code"), None);
}

#[test]
fn an_unset_or_empty_variable_names_no_directory() {
    assert_eq!(docs_dir(None), None);
    assert_eq!(docs_dir(Some(OsString::new())), None);
    assert_eq!(
        docs_dir(Some(OsString::from("/docs"))),
        Some(PathBuf::from("/docs"))
    );
}

#[isonomic_ui::test]
fn a_story_has_no_documentation_without_a_directory(cx: &mut TestAppContext) {
    // The variable is the developer's to set; this holds when it is not.
    if std::env::var_os(DOCS_DIR_VAR).is_some_and(|dir| !dir.is_empty()) {
        return;
    }
    cx.update(|cx| {
        assert!(DocSections::for_story("StepperStory", &ScrollHandle::default(), cx).is_none());
    });
}

fn clipboard_text(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
}

#[isonomic_ui::test]
fn every_code_block_copies_its_own_code(cx: &mut TestAppContext) {
    // Two blocks of the same length and the same characters.
    let source = "## Usage\n\n```rust\na.b()\n```\n\nThen:\n\n```rust\nb.a()\n```\n";
    let (_, cx) = host("copy", &[("stepper.md", source)], "StepperStory", cx);

    click("doc-copy-a.b()", cx);
    assert_eq!(clipboard_text(cx).as_deref(), Some("a.b()"));

    // The first button now shows that it copied; the second still copies.
    click("doc-copy-b.a()", cx);
    assert_eq!(clipboard_text(cx).as_deref(), Some("b.a()"));
}

#[isonomic_ui::test]
fn a_jump_that_cannot_reach_the_top_gives_the_page_back(cx: &mut TestAppContext) {
    let body = "A line of text.\n\n".repeat(30);
    let source = format!("## First\n\n{body}## Last\n\nShort.\n");
    let (host, cx) = host("stuck", &[("stepper.md", &source)], "StepperStory", cx);
    let (docs, scroll_handle) = host.read_with(cx, |host, _| {
        (
            host.docs.clone().expect("the file is read"),
            host.scroll_handle.clone(),
        )
    });
    let view_top = scroll_handle.bounds().top();

    click("doc-jump-1", cx);
    for _ in 0..(JUMP_STILL_FRAMES + 2) {
        draw(cx);
    }
    // The page is at its end, the heading short of the top, and the jump over.
    let heading = cx
        .debug_bounds("doc-toggle-1")
        .expect("the heading is drawn");
    assert!(heading.top() > view_top + px(JUMP_MARGIN));
    let end = scroll_handle.offset().y;
    assert!(end < px(0.));
    assert!(docs.read_with(cx, |docs, _| docs.jump.get().is_none()));

    // So the page stays where the reader scrolls it next.
    scroll_handle.set_offset(point(px(0.), end + px(100.)));
    cx.update(|window, _| window.refresh());
    draw(cx);
    draw(cx);
    assert_eq!(scroll_handle.offset().y, end + px(100.));
}

#[test]
fn a_jump_ends_once_the_page_stops_moving() {
    let start = Jump {
        section: 0,
        frames: JUMP_FRAMES,
        seen: None,
        still: 0,
    };

    // The heading stays 100 down and the page where it is, as at the end of
    // a page: the jump gives up after a few frames.
    let mut jump = Some(start);
    for _ in 0..JUMP_STILL_FRAMES {
        jump = advance(jump.expect("the jump is under way"), px(100.), px(-40.));
    }
    assert!(jump.is_some());
    assert_eq!(advance(jump.unwrap(), px(100.), px(-40.)), None);

    // A page that keeps moving keeps its jump, until the heading is there.
    let mut jump = Some(start);
    for frame in 0..10u8 {
        let at = px(-10. * f32::from(frame));
        jump = advance(jump.expect("the jump is under way"), px(100.), at);
    }
    assert_eq!(jump.map(|jump| jump.frames), Some(JUMP_FRAMES - 10));
    assert_eq!(advance(jump.unwrap(), px(0.), px(-100.)), None);

    // And no jump outlasts its frames.
    let last = Jump { frames: 0, ..start };
    assert_eq!(advance(last, px(100.), px(-40.)), None);
}
