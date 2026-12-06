// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The documentation under a panel's demo.
//!
//! A panel has documentation when the directory named by
//! [`DOCS_DIR_VAR`] holds `<panel>.md`, `<panel>` being the panel's key
//! (`OtpInputStory` is the panel `otp_input`). Without the variable or the
//! file the area draws nothing.
//!
//! The file is Markdown. Its sections are cut at its headings: each becomes
//! a part that opens and closes, and a row above them lists the parts and
//! jumps to the one pressed. What comes before the first section is drawn
//! above the row as it is.

use std::{cell::Cell, path::Path, rc::Rc};

use isonomic_ui::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    clipboard::Clipboard,
    collapsible::Collapsible,
    h_flex,
    text::TextView,
    v_flex,
};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

/// The environment variable that names the directory of the Markdown files.
pub(crate) const DOCS_DIR_VAR: &str = "ISONOMIC_COMPONENT_DOCS_DIR";

/// The room left above a part the page has jumped to.
const JUMP_MARGIN: f32 = 8.;

/// How many frames a jump keeps the part in place while it opens.
const JUMP_FRAMES: u8 = 60;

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
    Some((level, text.trim().trim_end_matches('#').trim_end()))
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
    let mut fence: Option<char> = None;
    let mut found = Vec::new();
    for (ix, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        let marker = ['`', '~']
            .into_iter()
            .find(|marker| trimmed.starts_with(&marker.to_string().repeat(3)));
        match (fence, marker) {
            (None, Some(marker)) => fence = Some(marker),
            (Some(open), Some(marker)) if open == marker => fence = None,
            (None, None) => {
                if let Some((level, text)) = heading(line) {
                    found.push((ix, level, text));
                }
            }
            _ => {}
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

/// The document of `panel` in `dir`; `None` when there is no such file or
/// it holds nothing.
fn read(dir: &Path, panel: &str) -> Option<Document> {
    let source = std::fs::read_to_string(dir.join(format!("{panel}.md"))).ok()?;
    let document = parse(&source);
    (!document.lead.is_empty() || !document.sections.is_empty()).then_some(document)
}

/// A jump under way: the part to bring to the top, and for how many more
/// frames. The part grows while it opens, so the place it can scroll to
/// moves with it.
#[derive(Clone, Copy)]
struct Jump {
    section: usize,
    frames: u8,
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
    /// The documentation of the panel whose story type is `klass`, when the
    /// directory named by [`DOCS_DIR_VAR`] has a file for it.
    pub(crate) fn for_story(
        klass: &str,
        scroll_handle: &ScrollHandle,
        cx: &mut App,
    ) -> Option<Entity<Self>> {
        let dir = std::env::var_os(DOCS_DIR_VAR).filter(|dir| !dir.is_empty())?;
        Self::from_dir(Path::new(&dir), klass, scroll_handle, cx)
    }

    /// [`Self::for_story`] with the directory given.
    pub(crate) fn from_dir(
        dir: &Path,
        klass: &str,
        scroll_handle: &ScrollHandle,
        cx: &mut App,
    ) -> Option<Entity<Self>> {
        let panel = crate::categories::panel_key(klass);
        let document = read(dir, &panel)?;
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
        }));
        cx.notify();
    }

    fn set_all(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open.fill(open);
        cx.notify();
    }

    /// Markdown drawn with the kit's text view; every fenced code block has
    /// a button that copies its code.
    fn markdown(&self, id: ElementId, source: &SharedString) -> TextView {
        let copy = self.panel.clone();
        TextView::markdown(id, source.clone())
            .selectable(true)
            .code_block_actions(move |block, _, _| {
                let code = block.code();
                // One button per block: the same code copies the same text.
                let key = code.len() as u64 ^ (code.chars().map(u64::from).sum::<u64>() << 20);
                Clipboard::new(ElementId::NamedInteger(
                    format!("{copy}-doc-copy").into(),
                    key,
                ))
                .value(code)
                .tooltip("Copy code")
                .accessibility_label("Copy code")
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
                            .child(div().text_base().font_semibold().child(title.clone()))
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

/// While a jump to the part `ix` is under way, scrolls so that its heading,
/// now at `top`, sits at the top of the area, and asks for the next frame.
/// The jump ends once the heading is there, or after its frames: a part near
/// the end of the page cannot reach the top.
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
    let wanted = scroll_handle.bounds().top() + px(JUMP_MARGIN);
    let off = top - wanted;
    if off.abs() <= px(0.5) || current.frames == 0 {
        jump.set(None);
        return;
    }
    let mut offset = scroll_handle.offset();
    offset.y = (offset.y - off).min(px(0.));
    scroll_handle.set_offset(offset);
    jump.set(Some(Jump {
        frames: current.frames - 1,
        ..current
    }));
    window.request_animation_frame();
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
