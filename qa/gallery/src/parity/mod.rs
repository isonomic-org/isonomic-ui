// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Parity fixtures: each shows one of our components with exactly the sample
//! data, layout and starting state of the reference it is checked against, so
//! the parity runner can pair every part one to one. A fixture is opened with
//! `--story parity/<name>`, where the name is the reference's name and,
//! after a slash, its variant (`prompt-suggestions/chips`).

use isonomic_ui::{AnyView, App, Window};

mod action_button;
mod choice_controls;
mod progress_bar;
mod prompt_suggestions;
mod rolling_number;
mod segmented_control;
mod status_pill;
mod surface;
mod text_field;

/// The story-name prefix that selects a fixture.
pub const PREFIX: &str = "parity/";

/// Every fixture's name.
pub const NAMES: &[&str] = &[
    "action-button",
    "action-button/states",
    "text-field",
    "text-field/states",
    "choice-controls",
    "choice-controls/with-labels",
    "progress-bar",
    "progress-bar/segmented",
    "rolling-number",
    "rolling-number/currency",
    "segmented-control",
    "segmented-control/sizes",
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
        "action-button" => action_button::emphases(window, cx),
        "action-button/states" => action_button::states(window, cx),
        "text-field" => text_field::fields(window, cx),
        "text-field/states" => text_field::states(window, cx),
        "choice-controls" => choice_controls::states(window, cx),
        "choice-controls/with-labels" => choice_controls::labels(window, cx),
        "progress-bar" => progress_bar::single(window, cx),
        "progress-bar/segmented" => progress_bar::segmented(window, cx),
        "rolling-number" => rolling_number::tokens(window, cx),
        "rolling-number/currency" => rolling_number::currency(window, cx),
        "segmented-control" => segmented_control::modes(window, cx),
        "segmented-control/sizes" => segmented_control::sizes(window, cx),
        "prompt-suggestions" => prompt_suggestions::cards(window, cx),
        "prompt-suggestions/chips" => prompt_suggestions::chips(window, cx),
        "status-pill" => status_pill::statuses(window, cx),
        "status-pill/tags" => status_pill::tags(window, cx),
        "surface" => surface::default(window, cx),
        "surface/headers" => surface::headers(window, cx),
        _ => return None,
    })
}
