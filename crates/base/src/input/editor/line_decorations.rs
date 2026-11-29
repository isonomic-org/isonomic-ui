// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Whole-line decorations for the code editor: a band of colour behind every
//! row a buffer line wraps to, and a tint over the same rows in the gutter.
//!
//! A diff view marks added and removed lines this way. Decorations come from
//! providers the editor asks on every frame for the lines it shows, so they
//! follow edits, folds and theme changes without being stored or adjusted.

use std::{ops::Range, rc::Rc};

use gpui::{App, Context, Hsla};

use super::{EditorMode, InputBaseState};

/// A decoration of one buffer line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineDecoration {
    line: usize,
    background: Option<Hsla>,
    gutter: Option<Hsla>,
}

impl LineDecoration {
    /// An empty decoration for a zero-based buffer line.
    pub fn new(line: usize) -> Self {
        Self {
            line,
            background: None,
            gutter: None,
        }
    }

    /// The zero-based buffer line it decorates.
    pub fn line(&self) -> usize {
        self.line
    }

    /// The band painted behind the line's text, if any.
    pub fn background(&self) -> Option<Hsla> {
        self.background
    }

    /// The tint painted over the line's gutter, if any.
    pub fn gutter(&self) -> Option<Hsla> {
        self.gutter
    }

    /// Paint a band of `color` behind every row of the line.
    pub fn with_background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// Tint the line's rows in the gutter with `color`. Shown while line
    /// numbers are.
    pub fn with_gutter(mut self, color: Hsla) -> Self {
        self.gutter = Some(color);
        self
    }
}

/// Supplies line decorations.
///
/// The editor asks on every frame with the buffer lines it is about to paint
/// and ignores what falls outside them, so an answer must be cheap. Read
/// colours from `cx` to follow the theme.
pub trait LineDecorationProvider {
    /// The decorations of lines within `lines`.
    fn line_decorations(&self, lines: Range<usize>, cx: &App) -> Vec<LineDecoration>;
}

impl<F> LineDecorationProvider for F
where
    F: Fn(Range<usize>, &App) -> Vec<LineDecoration>,
{
    fn line_decorations(&self, lines: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        self(lines, cx)
    }
}

/// Names a provider added to an editor, to remove it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LineDecorationsId(u64);

/// The providers of one editor, painted in the order they were added.
#[derive(Default)]
pub(crate) struct LineDecorationProviders {
    next: u64,
    providers: Vec<(LineDecorationsId, Rc<dyn LineDecorationProvider>)>,
}

impl LineDecorationProviders {
    fn add(&mut self, provider: Rc<dyn LineDecorationProvider>) -> LineDecorationsId {
        let id = LineDecorationsId(self.next);
        self.next += 1;
        self.providers.push((id, provider));
        id
    }

    fn remove(&mut self, id: LineDecorationsId) -> bool {
        let before = self.providers.len();
        self.providers.retain(|(own, _)| *own != id);
        self.providers.len() != before
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.providers.is_empty()
    }

    /// Every provider's decorations within `lines`, sorted by line; for one
    /// line, later providers come after earlier ones and paint over them.
    pub(crate) fn collect(&self, lines: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        let mut all: Vec<LineDecoration> = self
            .providers
            .iter()
            .flat_map(|(_, provider)| provider.line_decorations(lines.clone(), cx))
            .filter(|decoration| lines.contains(&decoration.line))
            .collect();
        // Stable, so providers keep their order within a line.
        all.sort_by_key(|decoration| decoration.line);
        all
    }
}

/// The colours to paint on `line`, in paint order, from decorations sorted
/// by line.
pub(crate) fn for_line(
    decorations: &[LineDecoration],
    line: usize,
) -> impl Iterator<Item = &LineDecoration> {
    let start = decorations.partition_point(|d| d.line < line);
    decorations[start..]
        .iter()
        .take_while(move |d| d.line == line)
}

impl InputBaseState<EditorMode> {
    /// Add a provider of line decorations. Its decorations paint over those
    /// of providers added before it. Returns an id to remove it with.
    pub fn add_line_decorations(
        &mut self,
        provider: impl LineDecorationProvider + 'static,
        cx: &mut Context<Self>,
    ) -> LineDecorationsId {
        let id = self.extras.line_decorations.add(Rc::new(provider));
        cx.notify();
        id
    }

    /// Remove a provider added with [`Self::add_line_decorations`]. Removing
    /// one twice does nothing.
    pub fn remove_line_decorations(&mut self, id: LineDecorationsId, cx: &mut Context<Self>) {
        if self.extras.line_decorations.remove(id) {
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, hsla};

    #[gpui::test]
    fn providers_are_asked_for_the_lines_shown(cx: &mut TestAppContext) {
        let mut providers = LineDecorationProviders::default();
        let red = hsla(0., 1., 0.5, 0.2);
        let green = hsla(0.33, 1., 0.5, 0.2);
        providers.add(Rc::new(move |lines: Range<usize>, _: &App| {
            lines
                .filter(|line| line % 2 == 0)
                .map(|line| LineDecoration::new(line).with_background(red))
                .chain([LineDecoration::new(99).with_background(red)])
                .collect()
        }));
        let second = providers.add(Rc::new(move |_: Range<usize>, _: &App| {
            vec![LineDecoration::new(4).with_gutter(green)]
        }));
        cx.update(|cx| {
            let found = providers.collect(3..7, cx);
            let lines: Vec<usize> = found.iter().map(LineDecoration::line).collect();
            assert_eq!(lines, vec![4, 4, 6]);
            let on_four: Vec<_> = for_line(&found, 4).collect();
            assert_eq!(on_four.len(), 2);
            assert_eq!(on_four[0].background(), Some(red));
            assert_eq!(on_four[1].gutter(), Some(green));
            assert_eq!(for_line(&found, 5).count(), 0);
        });
        assert!(providers.remove(second));
        assert!(!providers.remove(second));
        cx.update(|cx| assert_eq!(providers.collect(3..7, cx).len(), 2));
    }
}
