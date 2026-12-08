// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The foot of a component's page: cards for the components next to it in
//! its category.

use super::chrome::Chrome;
use super::page::COLUMN_WIDTH;
use super::*;

/// How many cards of related components a page ends with, and the room
/// between them.
pub(super) const RELATED_COUNT: usize = 3;
const RELATED_GAP: f32 = 14.;

/// A related card's least width.
const RELATED_MIN_WIDTH: f32 = 200.;

impl Gallery {
    /// The cards at the foot of a component's page: the components next to
    /// it in its category, or nothing for a page that has no category.
    pub(super) fn render_related(
        &self,
        ix: usize,
        chrome: &Chrome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let related = self.related_stories(ix, cx);
        let previewed = self.search_preview(cx);
        if related.is_empty() {
            return div().into_any_element();
        }
        // The page's column narrows with the panel, and the cards with it;
        // fewer show where three would be too narrow to read.
        let column = f32::from(COLUMN_WIDTH.min(self.panel_width(window)));
        let count = (((column + RELATED_GAP) / (RELATED_MIN_WIDTH + RELATED_GAP)).floor() as usize)
            .clamp(1, RELATED_COUNT)
            .min(related.len());
        let width = (column - RELATED_GAP * (count - 1) as f32) / count as f32;
        v_flex()
            .id("related")
            .child(super::doc_blocks::heading("Related", false, chrome))
            .child(
                h_flex().mt(px(14.)).gap(px(RELATED_GAP)).children(
                    related
                        .into_iter()
                        .take(count)
                        .map(|ix| self.card(ix, width, previewed != Some(ix), chrome, window, cx)),
                ),
            )
            .into_any_element()
    }

    /// Up to [`RELATED_COUNT`] stories of the category of the story at
    /// `ix`, the ones that follow it by name first, then from the start.
    pub(super) fn related_stories(&self, ix: usize, cx: &App) -> Vec<usize> {
        let story = &self.stories[ix];
        let shelf = self.shelf(story);
        let Some(category) = self.category_of(story) else {
            return Vec::new();
        };
        if !matches!(shelf, Shelf::Components | Shelf::DuplicateSet) {
            return Vec::new();
        }
        let mut members: Vec<usize> = (0..self.stories.len())
            .filter(|other| {
                let other_story = &self.stories[*other];
                self.shelf(other_story) == shelf && self.category_of(other_story) == Some(category)
            })
            .collect();
        members.sort_by_cached_key(|other| self.stories[*other].read(cx).name.to_lowercase());
        let at = members.iter().position(|other| *other == ix).unwrap_or(0);
        (1..members.len())
            .map(|step| members[(at + step) % members.len()])
            .take(RELATED_COUNT)
            .collect()
    }
}
