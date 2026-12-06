// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A panel drawn with documentation under its story.

// The glob also carries GPUI's `test` attribute; keep the built-in one for `#[test]`.
use super::*;
#[allow(unused_imports)]
use core::prelude::v1::test;

const PANEL_HEIGHT: f32 = 400.;
const DOCS: &str = "## Usage\n\nGive it a range.\n";

/// A story whose root fills the panel around rows drawn only when in view.
struct FillingStory;

impl Render for FillingStory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .debug_selector(|| "filling-story".into())
            .child(
                uniform_list("rows", 1000, |range, _, _| {
                    range
                        .map(|ix| div().h(px(20.)).child(format!("Row {ix}")))
                        .collect()
                })
                .size_full()
                .debug_selector(|| "filling-rows".into()),
            )
    }
}

/// A story as tall as what it shows.
struct ShortStory;

impl Render for ShortStory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .h(px(40.))
            .debug_selector(|| "short-story".into())
    }
}

/// A panel of a fixed height.
struct Host(Entity<StoryContainer>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).h(px(PANEL_HEIGHT)).child(self.0.clone())
    }
}

/// Draws the panel of `story` with the documentation of a file written for
/// this test, and gives the height of its paddings.
fn panel<'a, S: Render>(
    name: &str,
    story: impl FnOnce() -> S + 'static,
    cx: &'a mut TestAppContext,
) -> (f32, &'a mut VisualTestContext) {
    let dir = std::env::temp_dir().join(format!(
        "isonomic-gallery-panel-{name}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("the temporary directory is writable");
    std::fs::write(dir.join("stepper.md"), DOCS).expect("the temporary directory is writable");

    cx.update(isonomic_ui::init);
    let (host, cx) = cx.add_window_view(|window, cx| {
        let story: AnyView = cx.new(|_| story()).into();
        let container = cx.new(|cx| {
            let mut container = StoryContainer::new(window, cx);
            container.docs = doc_sections::DocSections::from_dir(
                &dir,
                "StepperStory",
                &container.scroll_handle,
                cx,
            );
            container.story = Some(story);
            container
        });
        Host(container)
    });
    _ = std::fs::remove_dir_all(&dir);
    let paddings = host.read_with(cx, |host, cx| {
        let container = host.0.read(cx);
        assert!(container.docs.is_some(), "the file is read");
        f32::from(container.paddings)
    });
    // The story is measured on the first frame and settles on the next.
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    (paddings, cx)
}

#[isonomic_ui::test]
fn a_story_that_fills_the_panel_keeps_its_height_above_documentation(cx: &mut TestAppContext) {
    let (paddings, cx) = panel("filling", || FillingStory, cx);

    let story = cx
        .debug_bounds("filling-story")
        .expect("the story is drawn");
    let rows = cx.debug_bounds("filling-rows").expect("the rows are drawn");
    assert_eq!(story.size.height, px(PANEL_HEIGHT - 2. * paddings));
    assert_eq!(rows.size.height, story.size.height);

    // The documentation follows the panel's worth of story.
    let heading = cx
        .debug_bounds("doc-toggle-0")
        .expect("the documentation is drawn");
    assert!(heading.top() >= story.bottom() + px(paddings));
}

#[isonomic_ui::test]
fn documentation_starts_right_under_a_story_shorter_than_the_panel(cx: &mut TestAppContext) {
    let (paddings, cx) = panel("short", || ShortStory, cx);

    let story = cx.debug_bounds("short-story").expect("the story is drawn");
    assert_eq!(story.size.height, px(40.));
    let heading = cx
        .debug_bounds("doc-toggle-0")
        .expect("the documentation is drawn");
    assert!(heading.top() >= story.bottom());
    // Under the story: its padding, then the documentation's own and its rule.
    assert!(heading.top() < story.bottom() + px(2. * paddings + 100.));
    assert!(heading.top() < px(PANEL_HEIGHT));
}
