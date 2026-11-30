// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Parity fixtures: each shows one of our components with exactly the sample
//! data, layout and starting state of the reference it is checked against, so
//! the parity runner can pair every part one to one. A fixture is opened with
//! `--story parity/<name>`, where the name is the reference's name and,
//! after a slash, its variant (`prompt-suggestions/chips`).

use isonomic_ui::{AnyView, App, Window};

mod prompt_suggestions;
mod status_pill;
mod surface;

/// The story-name prefix that selects a fixture.
pub const PREFIX: &str = "parity/";

/// Every fixture's name.
pub const NAMES: &[&str] = &[
    "prompt-suggestions",
    "prompt-suggestions/chips",
    "status-pill",
    "status-pill/tags",
    "surface",
    "surface/headers",
];

/// The fixture called `name`, if there is one.
pub fn open(name: &str, window: &mut Window, cx: &mut App) -> Option<AnyView> {
    let name = name.to_ascii_lowercase();
    Some(match name.as_str() {
        "prompt-suggestions" => prompt_suggestions::cards(window, cx),
        "prompt-suggestions/chips" => prompt_suggestions::chips(window, cx),
        "status-pill" => status_pill::statuses(window, cx),
        "status-pill/tags" => status_pill::tags(window, cx),
        "surface" => surface::default(window, cx),
        "surface/headers" => surface::headers(window, cx),
        _ => return None,
    })
}
