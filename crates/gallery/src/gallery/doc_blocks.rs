// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parts a page of the documentation is drawn from: headings,
//! paragraphs, code boxes, tables, swatches and corner samples.

use super::chrome::{Chrome, Glyph, MONO, body, label, text};
use super::docs::{Code, Owned, Plain, Run, Strong};
use super::*;
use isonomic_ui::component::notification::Notification;

/// A heading of a page's part.
pub(super) fn heading(title: &'static str, first: bool, chrome: &Chrome) -> Div {
    text(20., 24., FontWeight::SEMIBOLD, chrome.strong)
        .mt(px(if first { 47. } else { 56. }))
        .child(title)
}

/// A paragraph of runs.
pub(super) fn paragraph(runs: Vec<Run>, chrome: &Chrome) -> Div {
    let mut content = String::new();
    let mut highlights = Vec::new();
    for run in runs {
        let start = content.len();
        let style = match &run {
            Plain(words) => {
                content.push_str(words);
                None
            }
            Owned(words) => {
                content.push_str(words);
                None
            }
            Strong(words) => {
                content.push_str(words);
                Some(HighlightStyle {
                    color: Some(chrome.ink),
                    font_weight: Some(FontWeight::MEDIUM),
                    ..Default::default()
                })
            }
            Code(words) => {
                content.push_str(words);
                Some(HighlightStyle {
                    color: Some(chrome.ink),
                    background_color: Some(chrome.tray),
                    ..Default::default()
                })
            }
        };
        if let Some(style) = style {
            highlights.push((start..content.len(), style));
        }
    }
    body(14., 22., chrome.muted).child(StyledText::new(content).with_highlights(highlights))
}

/// A code box: an optional tray of tabs or a file's name over the code,
/// with a copy button.
pub(super) fn code_box(
    id: impl Into<ElementId>,
    head: Option<AnyElement>,
    code: String,
    chrome: &Chrome,
) -> Stateful<Div> {
    let chrome = *chrome;
    let copied = code.clone();
    v_flex()
        .id(id)
        .relative()
        .mt(px(13.))
        .w_full()
        .rounded(px(12.))
        .bg(if chrome.dark {
            chrome.stage
        } else {
            rgb(0xfcfcfc).into()
        })
        .border_1()
        .border_color(chrome.ring)
        .when_some(head, |this, head| this.child(head))
        .child(
            v_flex()
                .py(px(8.))
                .px(px(16.))
                .font_family(MONO)
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(chrome.ink)
                .children(code.lines().map(|line| {
                    div()
                        .whitespace_nowrap()
                        .min_h(px(20.))
                        .child(SharedString::from(line.to_string()))
                })),
        )
        .child(
            h_flex()
                .id("copy")
                .absolute()
                .top(px(8.))
                .right(px(9.))
                .h(px(24.))
                .pl(px(6.))
                .pr(px(8.))
                .gap(px(4.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(move |this| this.bg(chrome.hover))
                .active(move |this| this.bg(chrome.pressed))
                .child(Glyph::CopyFilled.icon(14., chrome.muted))
                .child(label("Copy", chrome.muted).text_size(px(12.)))
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                    window.push_notification(Notification::new().message("Copied"), cx);
                }),
        )
}

/// The head of a code box that holds a file: the file's name.
pub(super) fn file_head(name: &'static str, chrome: &Chrome) -> AnyElement {
    h_flex()
        .h(px(36.))
        .pl(px(16.))
        .gap(px(8.))
        .border_b(px(0.5))
        .border_color(chrome.rule)
        .child(Glyph::Code.icon(14., chrome.faint))
        .child(text(12., 16., FontWeight::MEDIUM, chrome.faint).child(name))
        .into_any_element()
}

/// Whether a cell names something in the code, such as `radius_lg` or
/// `input.border`: one word holding a `_` or a `.`.
fn is_code(cell: &str) -> bool {
    !cell.contains(' ') && cell.contains(['_', '.'])
}

/// A table in a rounded frame, every other row on a soft fill.
pub(super) fn table(heads: Vec<&'static str>, rows: Vec<Vec<String>>, chrome: &Chrome) -> Div {
    let chrome = *chrome;
    let first = |ix: usize, cell: Div| {
        if ix == 0 {
            cell.w(px(190.)).flex_none().pr(px(12.))
        } else {
            cell.flex_1().min_w_0().pr(px(12.))
        }
    };
    v_flex()
        .mt(px(12.))
        .p(px(3.))
        .rounded(px(12.))
        .border_1()
        .border_color(chrome.panel_border)
        .child(
            h_flex().h(px(40.)).px(px(14.)).children(
                heads
                    .into_iter()
                    .enumerate()
                    .map(move |(ix, head)| first(ix, div()).child(label(head, chrome.muted))),
            ),
        )
        .children(rows.into_iter().enumerate().map(move |(row, cells)| {
            h_flex()
                .w_full()
                .items_start()
                .px(px(14.))
                .py(px(10.))
                .rounded(px(9.))
                .when(row % 2 == 0, |this| this.bg(chrome.hover))
                .children(cells.into_iter().enumerate().map(move |(ix, cell)| {
                    first(
                        ix,
                        text(
                            13.,
                            20.,
                            FontWeight::NORMAL,
                            if ix == 0 { chrome.ink } else { chrome.muted },
                        )
                        .when(ix == 0 && is_code(&cell), |this| {
                            this.font_family(MONO).text_size(px(12.))
                        }),
                    )
                    .child(cell)
                }))
        }))
}

/// A grid of colour swatches, each with its name and its use.
pub(super) fn swatch_grid(
    swatches: Vec<(&'static str, &'static str, Hsla)>,
    chrome: &Chrome,
) -> Div {
    let chrome = *chrome;
    let mut rows = Vec::new();
    let mut swatches = swatches.into_iter().peekable();
    while swatches.peek().is_some() {
        let row: Vec<_> = swatches.by_ref().take(3).collect();
        rows.push(h_flex().gap(px(12.)).children(row.into_iter().map(
            move |(name, used, color)| {
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(10.))
                    .p(px(8.))
                    .rounded(px(10.))
                    .border(px(0.5))
                    .border_color(chrome.rule)
                    .child(
                        div()
                            .size(px(36.))
                            .flex_none()
                            .rounded(px(8.))
                            .bg(color)
                            .border(px(0.5))
                            .border_color(chrome.ring),
                    )
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(
                                text(12., 16., FontWeight::MEDIUM, chrome.ink)
                                    .font_family(MONO)
                                    .child(name),
                            )
                            .child(text(12., 16., FontWeight::NORMAL, chrome.muted).child(used)),
                    )
            },
        )));
    }
    v_flex().gap(px(12.)).children(rows)
}

/// Samples of the corners: a square with the radius, its name and value.
pub(super) fn corner_samples(
    corners: Vec<(&'static str, Pixels, &'static str)>,
    chrome: &Chrome,
) -> Div {
    let chrome = *chrome;
    h_flex()
        .gap(px(12.))
        .children(corners.into_iter().map(move |(name, radius, used)| {
            v_flex()
                .flex_1()
                .gap(px(8.))
                .p(px(12.))
                .rounded(px(12.))
                .border(px(0.5))
                .border_color(chrome.rule)
                .child(
                    div()
                        .h(px(72.))
                        .w_full()
                        .bg(chrome.stage)
                        .border_1()
                        .border_color(chrome.ring)
                        .rounded(radius),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .child(label(name, chrome.ink))
                        .child(
                            text(12., 16., FontWeight::NORMAL, chrome.faint)
                                .font_family(MONO)
                                .child(if radius >= px(999.) {
                                    "full".to_string()
                                } else {
                                    format!("{}px", f32::from(radius))
                                }),
                        ),
                )
                .child(text(12., 16., FontWeight::NORMAL, chrome.muted).child(used))
        }))
}
