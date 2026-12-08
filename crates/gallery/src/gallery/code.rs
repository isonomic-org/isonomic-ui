// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Code tab: the demo's source file, numbered and coloured, under a head
//! with its name and a copy button.

use super::chrome::{Chrome, Glyph, MONO, label, text};
use super::*;
use isonomic_ui::component::notification::Notification;
use std::{cell::RefCell, ops::Range, rc::Rc};

/// A line's height, and the panel's.
const LINE_HEIGHT: Pixels = px(20.);
const PANEL_HEIGHT: Pixels = px(520.);

/// What a run of a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    Keyword,
    Str,
    Comment,
}

/// The coloured runs of each line of `source`, by byte range in its line.
pub(crate) fn tokenize(source: &str) -> Vec<Vec<(Range<usize>, Token)>> {
    const KEYWORDS: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
        "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while",
    ];
    let mut in_block = false;
    source
        .lines()
        .map(|line| {
            let bytes = line.as_bytes();
            let mut runs = Vec::new();
            let mut i = 0;
            while i < bytes.len() {
                if in_block {
                    let start = i;
                    match line[i..].find("*/") {
                        Some(end) => {
                            i += end + 2;
                            in_block = false;
                        }
                        None => i = bytes.len(),
                    }
                    runs.push((start..i, Token::Comment));
                    continue;
                }
                let rest = &line[i..];
                if rest.starts_with("//") {
                    runs.push((i..bytes.len(), Token::Comment));
                    break;
                }
                if rest.starts_with("/*") {
                    in_block = true;
                    let start = i;
                    i += 2;
                    match line[i..].find("*/") {
                        Some(end) => {
                            i += end + 2;
                            in_block = false;
                        }
                        None => i = bytes.len(),
                    }
                    runs.push((start..i, Token::Comment));
                    continue;
                }
                let ch = bytes[i];
                if ch == b'"' {
                    let start = i;
                    i += 1;
                    while i < bytes.len() && bytes[i] != b'"' {
                        i += if bytes[i] == b'\\' { 2 } else { 1 };
                    }
                    i = (i + 1).min(bytes.len());
                    runs.push((start..i, Token::Str));
                    continue;
                }
                if ch == b'\'' {
                    // A character, not a lifetime: it closes within a few
                    // bytes.
                    let close = line[i + 1..]
                        .char_indices()
                        .take(3)
                        .find(|(_, c)| *c == '\'')
                        .map(|(at, _)| i + 1 + at);
                    if let Some(close) = close.filter(|close| *close > i + 1) {
                        runs.push((i..close + 1, Token::Str));
                        i = close + 1;
                        continue;
                    }
                }
                if ch.is_ascii_alphabetic() || ch == b'_' {
                    let start = i;
                    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_')
                    {
                        i += 1;
                    }
                    if KEYWORDS.contains(&&line[start..i]) {
                        runs.push((start..i, Token::Keyword));
                    }
                    continue;
                }
                // Past any other character, whole.
                i += line[i..].chars().next().map_or(1, char::len_utf8);
            }
            runs
        })
        .collect()
}

thread_local! {
    /// The runs of the last file shown, so scrolling does not colour it
    /// again.
    static TOKENS: RefCell<Option<(usize, Rc<Vec<Vec<(Range<usize>, Token)>>>)>> =
        const { RefCell::new(None) };
}

fn tokens_of(source: &'static str) -> Rc<Vec<Vec<(Range<usize>, Token)>>> {
    TOKENS.with(|cell| {
        let mut cell = cell.borrow_mut();
        let key = source.as_ptr() as usize;
        if let Some((cached, tokens)) = cell.as_ref()
            && *cached == key
        {
            return tokens.clone();
        }
        let tokens = Rc::new(tokenize(source));
        *cell = Some((key, tokens.clone()));
        tokens
    })
}

/// The panel of the Code tab for the story whose source is `source`.
pub(super) fn code_panel(
    source: Option<(&'static str, bool, &'static str)>,
    chrome: &Chrome,
    _: &mut Window,
    _: &mut Context<Gallery>,
) -> impl IntoElement {
    let chrome = *chrome;
    let panel = v_flex()
        .id("code-panel")
        .h(PANEL_HEIGHT)
        .w_full()
        .rounded(px(18.))
        .bg(chrome.stage)
        .border_1()
        .border_color(chrome.stage_border)
        .overflow_hidden();
    let Some((file, _, code)) = source else {
        return panel.child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(text(13., 20., FontWeight::NORMAL, chrome.muted).child("No code to show")),
        );
    };
    let file_name: SharedString = file.rsplit('/').next().unwrap_or(file).to_string().into();
    let lines: Rc<Vec<&'static str>> = Rc::new(code.lines().collect());
    let tokens = tokens_of(code);
    let count = lines.len();
    let digits = count.to_string().len().max(2);
    let number_width = px(16. + 14. + 7.3 * digits as f32);

    panel
        .child(
            h_flex()
                .flex_none()
                .h(px(36.))
                .pl(px(18.))
                .pr(px(6.))
                .gap(px(8.))
                .border_b(px(0.5))
                .border_color(chrome.rule)
                .child(Glyph::Code.icon(14., chrome.faint))
                .child(
                    text(12., 16., FontWeight::MEDIUM, chrome.faint)
                        .flex_1()
                        .child(file_name),
                )
                .child(
                    h_flex()
                        .id("code-copy")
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
                            cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                            window.push_notification(
                                Notification::new().message("Copied the code"),
                                cx,
                            );
                        }),
                ),
        )
        .child(
            uniform_list("code-lines", count, move |range, _, _| {
                range
                    .map(|ix| {
                        let line = lines[ix];
                        let highlights = tokens[ix]
                            .iter()
                            .map(|(range, token)| {
                                let color = match token {
                                    Token::Keyword => chrome.code_keyword,
                                    Token::Str => chrome.code_string,
                                    Token::Comment => chrome.muted,
                                };
                                (
                                    range.clone(),
                                    HighlightStyle {
                                        color: Some(color),
                                        ..Default::default()
                                    },
                                )
                            })
                            .collect::<Vec<_>>();
                        h_flex()
                            .h(LINE_HEIGHT)
                            .font_family(MONO)
                            .text_size(px(12.))
                            .line_height(LINE_HEIGHT)
                            .whitespace_nowrap()
                            .child(
                                div()
                                    .w(number_width)
                                    .flex_none()
                                    .pr(px(14.))
                                    .flex()
                                    .justify_end()
                                    .text_color(chrome.ghost)
                                    .child((ix + 1).to_string()),
                            )
                            .child(
                                div().text_color(chrome.ink).child(
                                    StyledText::new(SharedString::from(line))
                                        .with_highlights(highlights),
                                ),
                            )
                            .into_any_element()
                    })
                    .collect()
            })
            .flex_1()
            .pt(px(10.))
            .pb(px(10.)),
        )
}

#[cfg(test)]
mod tests {
    use super::{Token, tokenize};

    #[test]
    fn keywords_strings_and_comments_are_coloured() {
        let lines = tokenize(
            "pub fn a() -> &'static str { \"x\\\"y\" } // done\n/* one\ntwo */ let c = 'z';",
        );
        let first: Vec<_> = lines[0].iter().map(|(_, token)| *token).collect();
        assert_eq!(
            first,
            [
                Token::Keyword,
                Token::Keyword,
                Token::Keyword,
                Token::Str,
                Token::Comment
            ]
        );
        assert_eq!(lines[1], [(0..6, Token::Comment)]);
        assert_eq!(
            lines[2],
            [
                (0..6, Token::Comment),
                (7..10, Token::Keyword),
                (15..18, Token::Str)
            ]
        );
    }
}
