// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
#[allow(unused_imports)]
use core::prelude::v1::test;

#[test]
fn component_command_uses_story_name() {
    assert!(matches!(component_command("Button"), CommandEntry::Item(_)));
}

#[test]
fn the_search_text_narrows_by_name_in_any_case() {
    assert!(story_matches("Date Picker", "picker"));
    assert!(story_matches("Date Picker", "date p"));
    assert!(!story_matches("Date Picker", "button"));
}

#[test]
fn the_design_pages_sit_under_design_system() {
    for key in ["theme_colors", "typography", "icon"] {
        assert_eq!(Shelf::of(key, None), Shelf::DesignSystem);
    }
    assert_eq!(Shelf::of("welcome", None), Shelf::Hidden);
    assert_eq!(
        Shelf::of("button", Some(Category::ButtonsActions)),
        Shelf::Components
    );
    assert_eq!(
        Shelf::of("buttons_set", Some(Category::DuplicateSets)),
        Shelf::DuplicateSet
    );
}

#[test]
fn every_story_has_its_source() {
    for (name, file, _, source) in crate::STORY_SOURCES {
        assert!(name.ends_with("Story"), "{name}");
        assert!(file.ends_with(".rs"), "{file}");
        assert!(
            source.contains(&format!("pub struct {name}")),
            "{file} declares {name}"
        );
    }
    assert!(page::story_source("ButtonStory").is_some());
}
