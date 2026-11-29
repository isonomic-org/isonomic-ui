// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bar's rules, checked without drawing it.

use super::state::*;
use super::*;

#[test]
fn pressing_the_cast_vote_takes_it_back() {
    assert_eq!(vote_after(None, Vote::Up), Some(Vote::Up));
    assert_eq!(vote_after(Some(Vote::Up), Vote::Up), None);
    assert_eq!(vote_after(Some(Vote::Up), Vote::Down), Some(Vote::Down));
}

#[test]
fn reading_takes_longer_for_longer_text() {
    assert_eq!(speak_duration("Short."), Duration::from_millis(2600));
    let twenty_words = "word ".repeat(20);
    assert_eq!(speak_duration(&twenty_words), Duration::from_millis(7600));
}

#[test]
fn reason_chips_pick_one_or_several() {
    assert_eq!(toggle_pick(&[], 1, false), [1]);
    assert_eq!(toggle_pick(&[1], 2, false), [2]);
    assert_eq!(toggle_pick(&[1], 1, false), Vec::<usize>::new());
    assert_eq!(toggle_pick(&[2], 0, true), [0, 2]);
    assert_eq!(toggle_pick(&[0, 2], 2, true), [0]);
}

#[test]
fn a_send_carries_the_chips_and_the_note() {
    let reasons: Vec<SharedString> = vec!["Too long".into(), "Wrong".into()];
    assert_eq!(gather(&reasons, &[], "  "), None);
    assert_eq!(
        gather(&reasons, &[1, 0], ""),
        Some((vec!["Wrong".into(), "Too long".into()], None))
    );
    // "Something else" sends only its note.
    assert_eq!(gather(&reasons, &[2], ""), None);
    assert_eq!(
        gather(&reasons, &[2], " the totals are off "),
        Some((Vec::new(), Some("the totals are off".into())))
    );
    assert_eq!(
        joined_reason(
            &["Too long".into(), "Wrong".into()],
            Some(&"see row 4".into())
        ),
        "Too long, Wrong, see row 4"
    );
}

#[test]
fn a_new_version_is_shown_as_soon_as_it_is_added() {
    // Nothing new: the kept version stays.
    assert_eq!(settle_version(0, 3, 3), 0);
    // One was added: jump to it.
    assert_eq!(settle_version(0, 3, 4), 3);
    // Versions went away: stay inside what is left.
    assert_eq!(settle_version(3, 4, 2), 1);
    assert_eq!(settle_version(0, 0, 0), 0);
}
