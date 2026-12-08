// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The library's tabs under its row in the sidebar, and which stories each
//! one shows.

use super::*;

/// A tab of the library under its row in the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LibraryTab {
    All,
    Components,
    AgentComponents,
    Screens,
    DuplicateSets,
    Saved,
}

impl LibraryTab {
    pub(super) const ALL: [LibraryTab; 6] = [
        LibraryTab::All,
        LibraryTab::Components,
        LibraryTab::AgentComponents,
        LibraryTab::Screens,
        LibraryTab::DuplicateSets,
        LibraryTab::Saved,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            LibraryTab::All => "All",
            LibraryTab::Components => "Components",
            LibraryTab::AgentComponents => "Agent components",
            LibraryTab::Screens => "Screens",
            LibraryTab::DuplicateSets => "Duplicate sets",
            LibraryTab::Saved => "Saved",
        }
    }

    /// The section, the kind and whether only saved components show.
    pub(super) fn filter(self) -> (Option<Category>, Option<Kind>, bool) {
        match self {
            LibraryTab::All => (None, None, false),
            LibraryTab::Components => (None, Some(Kind::Kit), false),
            LibraryTab::AgentComponents => (None, Some(Kind::Extra), false),
            LibraryTab::Screens => (None, Some(Kind::Screen), false),
            LibraryTab::DuplicateSets => (Some(Category::DuplicateSets), None, false),
            LibraryTab::Saved => (None, None, true),
        }
    }
}

impl Gallery {
    /// The tab of the library in force, or All when the Section menu chose
    /// one category.
    pub(super) fn library_tab(&self) -> LibraryTab {
        LibraryTab::ALL
            .into_iter()
            .find(|tab| tab.filter() == (self.section, self.kind_filter, self.saved_only))
            .unwrap_or(LibraryTab::All)
    }

    /// Shows the library on `tab`.
    pub(super) fn set_library_tab(&mut self, tab: LibraryTab, cx: &mut Context<Self>) {
        (self.section, self.kind_filter, self.saved_only) = tab.filter();
        self.show_library(cx);
    }

    /// How many stories the library shows on `tab`.
    pub(super) fn library_tab_count(&self, tab: LibraryTab, cx: &App) -> usize {
        let (section, kind, saved_only) = tab.filter();
        self.stories_for(section, kind, saved_only, cx).len()
    }

    /// The stories the library shows, in the catalog's order of sections.
    pub(super) fn library_stories(&self, saved_only: bool, cx: &App) -> Vec<usize> {
        self.stories_for(self.section, self.kind_filter, saved_only, cx)
    }

    /// The stories of `section` and `kind`, or of every one of them, the
    /// saved ones only if `saved_only`, in the catalog's order of sections.
    pub(super) fn stories_for(
        &self,
        section: Option<Category>,
        kind: Option<Kind>,
        saved_only: bool,
        cx: &App,
    ) -> Vec<usize> {
        let rank = |category: Option<Category>| {
            category
                .and_then(|category| Category::ALL.iter().position(|c| *c == category))
                .unwrap_or(Category::ALL.len())
        };
        let mut found: Vec<usize> = (0..self.stories.len())
            .filter(|ix| {
                let story = &self.stories[*ix];
                let category = self.categories.get(&story.entity_id()).copied();
                let shelf = self.shelf(story);
                let in_section = match section {
                    Some(Category::DuplicateSets) => shelf == Shelf::DuplicateSet,
                    Some(section) => shelf == Shelf::Components && category == Some(section),
                    None => shelf == Shelf::Components,
                };
                let of_kind = kind.is_none_or(|kind| self.kind_of(story) == kind);
                let name = &story.read(cx).name;
                in_section && of_kind && (!saved_only || self.saved.contains(name))
            })
            .collect();
        found.sort_by_key(|ix| rank(self.categories.get(&self.stories[*ix].entity_id()).copied()));
        found
    }
}
