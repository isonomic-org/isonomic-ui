// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Replays the recorded `fuzzy-match` set against the search picker's
//! matching: which options match, where the letters fall, and the order of
//! the list. The rules are in `docs/components/search_picker.md`; the cases
//! where the picker differs from the reference on purpose are listed in the
//! set's `known-diffs.toml`.

use isonomic_ui_extra::search_picker::{fuzzy_matches, fuzzy_positions};
use isonomic_ui_replay::{Case, Outcome, Value, json};

/// Where the letters fall, as UTF-16 offsets: a matched character covers
/// every unit it is made of.
fn match_positions(case: &Case) -> Outcome {
    let text = case.text("text");
    let query = case.text("query");
    Ok(match fuzzy_positions(&text.text, &query.text) {
        None => Value::Null,
        Some(bytes) => {
            let mut units = Vec::new();
            for byte in bytes {
                let range = text
                    .utf16_units_at(byte)
                    .ok_or_else(|| format!("offset {byte} is not on a character"))?;
                units.extend(range);
            }
            json!(units)
        }
    })
}

/// The indexes of the matching options in the order the picker lists them.
fn list_order(case: &Case) -> Outcome {
    let query = case.text("query");
    let options = case.texts("options");
    let order: Vec<usize> = fuzzy_matches(options.iter().map(|o| o.text.as_str()), &query.text)
        .into_iter()
        .map(|(ix, _)| ix)
        .collect();
    Ok(json!(order))
}

isonomic_ui_replay::replay_fixtures! {
    set: "fuzzy-match",
    dir: concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/reference/fuzzy-match"),
    bindings: {
        positions => match_positions,
        order => list_order,
    }
}
