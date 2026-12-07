// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The documentation under a panel's demo.
//!
//! The gallery carries its documents: `docs/components/<panel>.md` at the
//! root of the repository documents the panel `<panel>`, the panel's key
//! (`OtpInputStory` is the panel `otp_input`; `otp-input.md` names it too).
//! The build puts every file there into the gallery, so nothing is read from
//! disk at run time. A panel without a file draws nothing here.
//!
//! The file is Markdown. Its sections are cut at its headings: each becomes
//! a part that opens and closes, and a row above them lists the parts and
//! jumps to the one pressed. What comes before the first section is drawn
//! above the row as it is. An "Install" part comes first, with the lines
//! that add this library to an app and a link to the demo's code.

use std::{cell::Cell, rc::Rc};

use isonomic_ui::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    collapsible::Collapsible,
    copy_button::CopyButton,
    h_flex,
    text::{TextView, TextViewStyle},
    v_flex,
};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

include!(concat!(env!("OUT_DIR"), "/component_docs.rs"));

/// Where this library's code is published.
pub(crate) const REPOSITORY: &str = "https://github.com/isonomic-org/isonomic-ui-kit";

/// The face of the documentation's headings: the parts' titles and the
/// headings in their text. The demo above keeps the components' own faces.
pub(crate) const HEADING_FONT: &str = isonomic_ui::assets::SANS;

/// The face of the documentation's text.
pub(crate) const BODY_FONT: &str = isonomic_ui::assets::SERIF;

/// The face of the documentation's code, in blocks and inline.
pub(crate) const CODE_FONT: &str = isonomic_ui::assets::MONO;

/// The room left above a part the page has jumped to.
const JUMP_MARGIN: f32 = 8.;

/// How many frames a jump keeps the part in place while it opens.
const JUMP_FRAMES: u8 = 60;

/// How many frames in a row the page may stay where it is, short of the
/// part, before the jump gives up: the part cannot come any higher.
const JUMP_STILL_FRAMES: u8 = 3;

/// One part of a document: a heading and everything under it.
#[derive(Debug, PartialEq)]
struct Section {
    title: SharedString,
    body: SharedString,
}

/// A Markdown file cut into what precedes its sections, and its sections.
#[derive(Debug, PartialEq)]
struct Document {
    lead: SharedString,
    sections: Vec<Section>,
}

/// The level and the text of an ATX heading line, if `line` is one.
fn heading(line: &str) -> Option<(usize, &str)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let level = rest.len() - rest.trim_start_matches('#').len();
    let text = &rest[level..];
    if !(1..=6).contains(&level) || !(text.is_empty() || text.starts_with([' ', '\t'])) {
        return None;
    }
    // A run of `#` closes the heading only after a space: `## C#` is "C#".
    let text = text.trim();
    let open = text.trim_end_matches('#');
    Some((
        level,
        if open.is_empty() || open.ends_with([' ', '\t']) {
            open.trim_end()
        } else {
            text
        },
    ))
}

/// The character and the length of the run that opens or closes a fenced
/// code block, and what follows the run, if `line` starts with one.
fn fence_run(line: &str) -> Option<(char, usize, &str)> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let marker = rest.chars().next().filter(|ch| matches!(ch, '`' | '~'))?;
    let length = rest.len() - rest.trim_start_matches(marker).len();
    (length >= 3).then(|| (marker, length, &rest[length..]))
}

/// A heading's text as a plain title: without the marks of code and emphasis.
fn plain_title(text: &str) -> SharedString {
    text.chars()
        .filter(|ch| !matches!(ch, '`' | '*'))
        .collect::<String>()
        .trim()
        .to_owned()
        .into()
}

/// The lines of `source` that are headings, as (line, level, text); a line
/// inside a fenced code block is never one.
fn headings(source: &str) -> Vec<(usize, usize, &str)> {
    // The run that opened the block the line is in.
    let mut fence: Option<(char, usize)> = None;
    let mut found = Vec::new();
    for (ix, line) in source.lines().enumerate() {
        match (fence, fence_run(line)) {
            // Only a run of the same character, at least as long and with
            // nothing after it, closes the block.
            (Some((open, length)), Some((marker, run, after))) => {
                if marker == open && run >= length && after.trim().is_empty() {
                    fence = None;
                }
            }
            (Some(_), None) => {}
            // What follows an opening run of backticks holds no backtick.
            (None, Some((marker, run, after))) if marker != '`' || !after.contains('`') => {
                fence = Some((marker, run));
            }
            (None, _) => {
                if let Some((level, text)) = heading(line) {
                    found.push((ix, level, text));
                }
            }
        }
    }
    found
}

/// Cuts `source` into sections at its shallowest headings. A single heading
/// that opens the file above deeper ones is the document's title: it stays
/// in the lead, and the sections are cut one level down.
fn parse(source: &str) -> Document {
    let headings = headings(source);
    let lines: Vec<&str> = source.lines().collect();
    let shallowest = |from: usize| headings[from..].iter().map(|(_, level, _)| *level).min();
    let cut = shallowest(0).and_then(|top| {
        let titled = headings[0].1 == top
            && headings
                .iter()
                .filter(|(_, level, _)| *level == top)
                .count()
                == 1
            && lines[..headings[0].0]
                .iter()
                .all(|line| line.trim().is_empty());
        if titled {
            shallowest(1).or(Some(top))
        } else {
            Some(top)
        }
    });
    let starts: Vec<(usize, &str)> = headings
        .iter()
        .filter(|(_, level, _)| Some(*level) == cut)
        .map(|(line, _, text)| (*line, *text))
        .collect();

    let text = |range: std::ops::Range<usize>| -> SharedString {
        lines[range].join("\n").trim().to_owned().into()
    };
    let lead_end = starts.first().map_or(lines.len(), |(line, _)| *line);
    let sections = starts
        .iter()
        .enumerate()
        .map(|(ix, (line, title))| {
            let end = starts.get(ix + 1).map_or(lines.len(), |(next, _)| *next);
            Section {
                title: plain_title(title),
                body: text(line + 1..end),
            }
        })
        .collect();
    Document {
        lead: text(0..lead_end),
        sections,
    }
}

/// The document of `panel` among `docs`, as (panel, whether its demo needs
/// `isonomic-ui-extra`, story file, Markdown), with its "Install" part first; `None` when there is no such
/// document or it holds nothing.
fn read(docs: &[(&str, bool, &str, &str)], panel: &str) -> Option<Document> {
    let (_, extra, story, source) = docs.iter().find(|(name, ..)| *name == panel)?;
    let mut document = parse(source);
    if document.lead.is_empty() && document.sections.is_empty() {
        return None;
    }
    document.sections.insert(
        0,
        Section {
            title: "Install".into(),
            body: install(*extra, story).into(),
        },
    );
    Some(document)
}

/// The "Install" part of a panel whose demo is in the file `story`; `extra`
/// when the demo needs `isonomic-ui-extra` too.
fn install(extra: bool, story: &str) -> String {
    let mut lines = format!("[dependencies]\nisonomic-ui = {{ git = \"{REPOSITORY}\" }}\n");
    let mut add = format!("cargo add isonomic-ui --git {REPOSITORY}\n");
    if extra {
        lines.push_str(&format!(
            "isonomic-ui-extra = {{ git = \"{REPOSITORY}\" }}\n"
        ));
        add.push_str(&format!("cargo add isonomic-ui-extra --git {REPOSITORY}\n"));
    }
    let crates = if extra {
        "`isonomic-ui` and `isonomic-ui-extra`"
    } else {
        "`isonomic-ui`"
    };
    format!(
        "Add {crates} to the app's `Cargo.toml`, with the patch that points \
         GPUI's macros at this library:\n\n\
         ```toml\n{lines}\n[patch.crates-io]\n\
         gpui-pre-macros = {{ git = \"{REPOSITORY}\" }}\n```\n\n\
         Or add the crates from the command line, and the patch by hand:\n\n\
         ```sh\n{add}```\n\n\
         The code of this demo: [{story}]({REPOSITORY}/blob/main/{story})"
    )
}

/// A jump under way: the part to bring to the top, and for how many more
/// frames. The part grows while it opens, so the place it can scroll to
/// moves with it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Jump {
    section: usize,
    frames: u8,
    /// Where the page was on the frame before, and for how many frames it
    /// has been there.
    seen: Option<Pixels>,
    still: u8,
}

/// The documentation of one panel, drawn under its demo.
pub(crate) struct DocSections {
    panel: SharedString,
    document: Document,
    open: Vec<bool>,
    /// The handle of the area that scrolls the panel, to jump to a part.
    scroll_handle: ScrollHandle,
    jump: Rc<Cell<Option<Jump>>>,
}

impl DocSections {
    /// The documentation of the panel whose story type is `klass`, when
    /// `docs/components` has a file for it.
    pub(crate) fn for_story(
        klass: &str,
        scroll_handle: &ScrollHandle,
        cx: &mut App,
    ) -> Option<Entity<Self>> {
        Self::from_docs(COMPONENT_DOCS, klass, scroll_handle, cx)
    }

    /// [`Self::for_story`] out of the documents given.
    pub(crate) fn from_docs(
        docs: &[(&str, bool, &str, &str)],
        klass: &str,
        scroll_handle: &ScrollHandle,
        cx: &mut App,
    ) -> Option<Entity<Self>> {
        let panel = crate::categories::panel_key(klass);
        let document = read(docs, &panel)?;
        Some(cx.new(|_| Self {
            panel: panel.into(),
            open: vec![true; document.sections.len()],
            document,
            scroll_handle: scroll_handle.clone(),
            jump: Rc::default(),
        }))
    }

    fn id(&self, part: &'static str, ix: usize) -> ElementId {
        ElementId::NamedInteger(format!("{}-doc-{part}", self.panel).into(), ix as u64)
    }

    fn toggle(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.open[ix] = !self.open[ix];
        cx.notify();
    }

    /// Opens the part `ix` and brings its heading to the top of the panel.
    fn jump_to(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.open[ix] = true;
        self.jump.set(Some(Jump {
            section: ix,
            frames: JUMP_FRAMES,
            seen: None,
            still: 0,
        }));
        cx.notify();
    }

    fn set_all(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open.fill(open);
        cx.notify();
    }

    /// Markdown drawn with the library's text view, in the documentation's
    /// faces: headings in [`HEADING_FONT`], text in [`BODY_FONT`] and code in
    /// [`CODE_FONT`]. Every fenced code block has a button that copies its code.
    fn markdown(&self, id: ElementId, source: &SharedString) -> TextView {
        TextView::markdown(id, source.clone())
            .font_family(BODY_FONT)
            .heading_style(StyleRefinement::default().font_family(HEADING_FONT))
            .inline_code_style(StyleRefinement::default().font_family(CODE_FONT))
            .style(
                TextViewStyle::default()
                    .code_block(StyleRefinement::default().font_family(CODE_FONT)),
            )
            .selectable(true)
            .code_block_actions(|block, _, _| {
                // The text view gives every block its own scope for ids, so
                // each button keeps its own state under the one name.
                let copy = CopyButton::new("copy")
                    .value(block.code())
                    .tooltip("Copy code")
                    .accessibility_label("Copy code");
                let code = block.code();
                div()
                    .when(cfg!(test), |this| {
                        this.debug_selector(move || format!("doc-copy-{}", code.trim()))
                    })
                    .child(copy)
            })
    }

    /// The row that lists the parts: pressing a name jumps to its part, and
    /// the button at the end opens or closes them all.
    fn contents_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let all_open = self.open.iter().all(|open| *open);
        h_flex()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap_1()
            .child(
                div()
                    .mr_1()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("On this page"),
            )
            .children(
                self.document
                    .sections
                    .iter()
                    .enumerate()
                    .map(|(ix, section)| {
                        Button::new(self.id("jump", ix))
                            .ghost()
                            .small()
                            .cursor_pointer()
                            .label(section.title.clone())
                            .when(cfg!(test), |this| {
                                this.debug_selector(move || format!("doc-jump-{ix}"))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| this.jump_to(ix, cx)))
                    }),
            )
            .child(div().flex_1())
            .child(
                Button::new(self.id("all", 0))
                    .ghost()
                    .small()
                    .cursor_pointer()
                    .label(if all_open {
                        "Collapse all"
                    } else {
                        "Expand all"
                    })
                    .when(cfg!(test), |this| this.debug_selector(|| "doc-all".into()))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_all(!all_open, cx))),
            )
    }

    /// One part: the heading that opens and closes it, and its Markdown.
    fn section(&self, ix: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let section = &self.document.sections[ix];
        let open = self.open[ix];
        let title = section.title.clone();
        let toggle_id = self.id("toggle", ix);
        let toggle = cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle(ix, cx));
        let jump = self.jump.clone();
        let scroll_handle = self.scroll_handle.clone();

        div()
            .relative()
            .w_full()
            // Where the heading is, for a jump to it.
            .child(
                canvas(
                    move |bounds, window, _| {
                        keep_at_top(ix, bounds.top(), &jump, &scroll_handle, window);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .h_0(),
            )
            .child(
                Collapsible::new()
                    .w_full()
                    .motion_id(self.id("reveal", ix))
                    .open(open)
                    .header(move |progress, _, cx| {
                        Button::new(toggle_id)
                            .ghost()
                            .w_full()
                            .cursor_pointer()
                            .accessibility_label(if open {
                                format!("{title}, expanded")
                            } else {
                                format!("{title}, collapsed")
                            })
                            .child(
                                div()
                                    .font_family(HEADING_FONT)
                                    .text_base()
                                    .font_semibold()
                                    .child(title.clone()),
                            )
                            // A spacer takes the free width, so the chevron sits at the end.
                            .child(div().flex_1())
                            .child(
                                Icon::new(IconName::ChevronDown)
                                    .small()
                                    .text_color(cx.theme().muted_foreground)
                                    // Turns with the reveal rather than snapping.
                                    .rotate(percentage(0.5 * progress.clamp(0., 1.))),
                            )
                            .when(cfg!(test), |this| {
                                this.debug_selector(move || format!("doc-toggle-{ix}"))
                            })
                            .on_click(toggle)
                    })
                    .content(
                        v_flex()
                            .w_full()
                            .min_w_0()
                            .px_3()
                            .pt_2()
                            .pb_3()
                            .when(cfg!(test), |this| {
                                this.debug_selector(move || format!("doc-body-{ix}"))
                            })
                            .child(self.markdown(self.id("body", ix), &section.body)),
                    ),
            )
    }
}

/// The jump `current` a frame on, with the heading `off` from its place and
/// the page at `at`; `None` when the jump is over. It ends once the heading
/// is there, once the page has stopped moving short of it (a part near the
/// end of the page cannot reach the top, and the page is the reader's to
/// scroll again), or after its frames.
fn advance(current: Jump, off: Pixels, at: Pixels) -> Option<Jump> {
    // The area holds the offset it was given last frame to what it can
    // scroll: an offset that comes back unchanged did not move the page.
    let still = match current.seen {
        Some(seen) if (seen - at).abs() <= px(0.5) => current.still + 1,
        _ => 0,
    };
    if off.abs() <= px(0.5) || current.frames == 0 || still >= JUMP_STILL_FRAMES {
        return None;
    }
    Some(Jump {
        frames: current.frames - 1,
        seen: Some(at),
        still,
        ..current
    })
}

/// While a jump to the part `ix` is under way, scrolls so that its heading,
/// now at `top`, sits at the top of the area, and asks for the next frame.
fn keep_at_top(
    ix: usize,
    top: Pixels,
    jump: &Cell<Option<Jump>>,
    scroll_handle: &ScrollHandle,
    window: &mut Window,
) {
    let Some(current) = jump.get().filter(|jump| jump.section == ix) else {
        return;
    };
    let off = top - (scroll_handle.bounds().top() + px(JUMP_MARGIN));
    let mut offset = scroll_handle.offset();
    let next = advance(current, off, offset.y);
    jump.set(next);
    if next.is_some() {
        offset.y = (offset.y - off).min(px(0.));
        scroll_handle.set_offset(offset);
        window.request_animation_frame();
    }
}

impl Render for DocSections {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = self.document.sections.len();
        v_flex()
            .id(self.id("area", 0))
            .w_full()
            .min_w_0()
            .gap_3()
            .pt_6()
            .border_t_1()
            .border_color(cx.theme().border)
            .when(!self.document.lead.is_empty(), |this| {
                this.child(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .px_3()
                        .child(self.markdown(self.id("lead", 0), &self.document.lead)),
                )
            })
            .when(sections > 0, |this| this.child(self.contents_row(cx)))
            .children(
                (0..sections)
                    .map(|ix| self.section(ix, cx).into_any_element())
                    .collect::<Vec<_>>(),
            )
    }
}

#[cfg(test)]
mod tests;
