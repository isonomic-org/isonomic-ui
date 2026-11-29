// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bar's state between frames and the plain rules it follows: votes,
//! versions, picked reasons and what a send carries.

use std::time::Duration;

use isonomic_ui::{FocusHandle, SharedString, Task};

use super::{SwapDirection, Vote};

/// How long the row says thanks before it folds away.
const THANKS_FOR: Duration = Duration::from_millis(1600);

/// The vote after a thumb is pressed: pressing the cast vote takes it back.
pub(super) fn vote_after(current: Option<Vote>, pressed: Vote) -> Option<Vote> {
    (current != Some(pressed)).then_some(pressed)
}

/// How long reading a text aloud takes, at a calm pace and never too short to
/// notice.
pub(super) fn speak_duration(text: &str) -> Duration {
    let words = text.split_whitespace().count() as u64;
    Duration::from_millis((words * 380).max(2600))
}

/// Which version shows once the number of versions is known: the kept one,
/// or the newest when one was just added.
pub(super) fn settle_version(kept: usize, known: usize, count: usize) -> usize {
    let last = count.saturating_sub(1);
    if count > known { last } else { kept.min(last) }
}

/// The chips picked after pressing chip `ix`: pressing a picked chip drops
/// it, and with one at a time a new pick replaces the old.
pub(super) fn toggle_pick(picked: &[usize], ix: usize, multi: bool) -> Vec<usize> {
    if picked.contains(&ix) {
        return picked.iter().copied().filter(|p| *p != ix).collect();
    }
    if !multi {
        return vec![ix];
    }
    let mut next = picked.to_vec();
    next.push(ix);
    next.sort_unstable();
    next
}

/// What a send carries: the picked chips by name, in order, and the note.
/// `None` when there is nothing to send. A chip past the last reason is
/// "Something else", which stands for the note.
pub(super) fn gather(
    reasons: &[SharedString],
    picked: &[usize],
    note: &str,
) -> Option<(Vec<SharedString>, Option<SharedString>)> {
    let chips: Vec<SharedString> = picked
        .iter()
        .filter_map(|ix| reasons.get(*ix).cloned())
        .collect();
    let note = note.trim();
    let note = (!note.is_empty()).then(|| SharedString::from(note.to_string()));
    (!chips.is_empty() || note.is_some()).then_some((chips, note))
}

/// The one line `on_feedback` hears for a send: the chips joined, then the
/// note.
pub(super) fn joined_reason(chips: &[SharedString], note: Option<&SharedString>) -> SharedString {
    let mut parts: Vec<&str> = chips.iter().map(|chip| chip.as_ref()).collect();
    parts.extend(note.map(|note| note.as_ref()));
    parts.join(", ").into()
}

#[derive(Default)]
pub(super) struct BarState {
    pub(super) seeded: bool,
    pub(super) version: usize,
    /// How many versions there were at the last draw.
    pub(super) known_versions: usize,
    /// The vote on each version that has one.
    pub(super) votes: Vec<(usize, Vote)>,
    pub(super) row_open: bool,
    /// The vote the open row asks about.
    pub(super) row_vote: Option<Vote>,
    /// The picked reasons. One past the last reason means something else.
    pub(super) picked: Vec<usize>,
    pub(super) thanked: bool,
    /// Whether Undo is on offer beside the thank-you.
    pub(super) undoable: bool,
    pub(super) playing: bool,
    /// The version drawn last, to tell which way a switch went.
    pub(super) shown: Option<usize>,
    pub(super) direction: SwapDirection,
    /// Counts the switches, so each one slides in afresh.
    pub(super) swaps: usize,
    pub(super) map_focus: Option<FocusHandle>,
    pub(super) hovered: bool,
    pub(super) _stop_playing: Option<Task<()>>,
    pub(super) _close_row: Option<Task<()>>,
}

/// Fold the feedback row away once the thank-you line has been read.
pub(super) fn fold_later(cx: &mut isonomic_ui::Context<BarState>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(THANKS_FOR).await;
        this.update(cx, |state, cx| {
            state.row_open = false;
            state.thanked = false;
            state.picked.clear();
            cx.notify();
        })
        .ok();
    })
}

/// How long Undo stays on offer after reasons are sent.
pub(super) const UNDO_FOR: Duration = Duration::from_millis(5000);

/// Take Undo off the offer once its time is up, then fold the row away
/// unless the thank-you is kept.
pub(super) fn undo_later(cx: &mut isonomic_ui::Context<BarState>, keep: bool) -> Task<()> {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(UNDO_FOR).await;
        this.update(cx, |state, cx| {
            state.undoable = false;
            if !keep {
                state.row_open = false;
                state.thanked = false;
                state.picked.clear();
            }
            cx.notify();
        })
        .ok();
    })
}
