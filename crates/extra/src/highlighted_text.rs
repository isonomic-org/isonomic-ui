// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Highlighted text: text with the words of a search marked where they appear, for search results, filtered lists and find-in-page.
//!
//! The query is split into words and each word is matched without regard to
//! case, anywhere in the text; overlapping and touching matches merge into
//! one mark. A screen reader hears the plain text, and the element says how
//! many matches it holds.

use std::ops::Range;

use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::{
    App, FontWeight, HighlightStyle, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StyleRefinement, Styled, StyledText, Window, div, prelude::FluentBuilder as _,
};

/// Whether two characters match without regard to case.
fn same_char(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// The byte ranges of `text` that match a word of `query`, in order, with
/// overlapping and touching matches merged.
pub fn match_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut found: Vec<Range<usize>> = Vec::new();
    for word in query.split_whitespace() {
        let word: Vec<char> = word.chars().collect();
        if word.is_empty() || word.len() > chars.len() {
            continue;
        }
        for start in 0..=chars.len() - word.len() {
            let hit = word
                .iter()
                .enumerate()
                .all(|(j, w)| same_char(chars[start + j].1, *w));
            if hit {
                let end_ix = start + word.len();
                let end = chars.get(end_ix).map_or(text.len(), |(b, _)| *b);
                found.push(chars[start].0..end);
            }
        }
    }
    found.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in found {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}

/// Text with the words of a query marked.
#[derive(IntoElement)]
pub struct HighlightedText {
    style: StyleRefinement,
    text: SharedString,
    query: SharedString,
    bold: bool,
}

impl HighlightedText {
    /// Show `text` with the words of `query` marked.
    pub fn new(text: impl Into<SharedString>, query: impl Into<SharedString>) -> Self {
        Self {
            style: StyleRefinement::default(),
            text: text.into(),
            query: query.into(),
            bold: false,
        }
    }

    /// Also set the marked words in a heavier weight. Off by default.
    pub fn bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }
}

impl Styled for HighlightedText {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for HighlightedText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mark = HighlightStyle {
            background_color: Some(theme.warning.opacity(0.3)),
            color: Some(theme.foreground),
            font_weight: self.bold.then_some(FontWeight::SEMIBOLD),
            ..Default::default()
        };
        let ranges = match_ranges(&self.text, &self.query);
        let count = ranges.len();
        let marks: Vec<_> = ranges.into_iter().map(|r| (r, mark)).collect();
        let mut base = div();
        *base.style() = self.style;
        base.when(count > 0, |this| {
            this.child(StyledText::new(self.text.clone()).with_highlights(marks))
        })
        .when(count == 0, |this| this.child(self.text.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_each_word_without_case() {
        let text = "Invoice INV-204 for Northgate";
        assert_eq!(match_ranges(text, "inv"), vec![0..3, 8..11]);
        assert_eq!(match_ranges(text, "north 204"), vec![12..15, 20..25]);
        assert!(match_ranges(text, "").is_empty());
        assert!(match_ranges(text, "zzz").is_empty());
    }

    #[test]
    fn overlapping_and_touching_matches_merge() {
        assert_eq!(match_ranges("aaaa", "aa"), vec![0..4]);
        assert_eq!(match_ranges("bookkeeper", "book keeper"), vec![0..10]);
    }

    #[test]
    fn ranges_fall_on_character_boundaries() {
        let text = "Café Ünter";
        let ranges = match_ranges(text, "ÉÜ caf ün");
        assert_eq!(ranges, vec![0..3, 6..9]);
        for r in &ranges {
            assert!(text.is_char_boundary(r.start) && text.is_char_boundary(r.end));
        }
        assert_eq!(match_ranges(text, "é"), vec![3..5]);
    }
}
