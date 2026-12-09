// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which pen reading a pointer event takes, when a system sends the pen's
//! own messages apart from the mouse messages it makes from them, and not
//! always in order.
//!
//! The mouse message for a press can come late, after later pen messages,
//! while the system waits to tell a tap from a drag. So a press takes the pen
//! as it was at the last pen down, a move with the pen down as it was at the
//! last pen message in contact, and any other move as it is now. The mouse
//! message for a lift can come before the pen up, so a lift takes the pen up
//! when one came after the last pen down, and the pen as it is now otherwise.

use super::{Phase, Reading};

/// What a pen message says about the pen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(test, target_os = "windows")), allow(dead_code))]
pub(super) enum PenMessage {
    /// The pen touches the surface.
    Down,
    /// The pen moves, comes into range or leaves it.
    Update,
    /// The pen leaves the surface.
    Up,
}

/// The pen readings kept from a system's pen messages.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(any(test, target_os = "windows")), allow(dead_code))]
pub(super) struct PenEdges {
    /// The last pen message; `None` after one from any other device.
    latest: Option<Reading>,
    /// The last pen down.
    down: Option<Reading>,
    /// The last pen message in contact with the surface.
    contact: Option<Reading>,
    /// The last pen up, while no pen down has come after it.
    up: Option<Reading>,
}

#[cfg_attr(not(any(test, target_os = "windows")), allow(dead_code))]
impl PenEdges {
    /// Nothing kept yet.
    pub(super) const fn new() -> Self {
        Self {
            latest: None,
            down: None,
            contact: None,
            up: None,
        }
    }

    /// Keeps what a pen message says: `reading` is the pen's state with it,
    /// `None` when the message is from another device, and `in_contact`
    /// whether the pointer touches the surface.
    pub(super) fn note(&mut self, message: PenMessage, in_contact: bool, reading: Option<Reading>) {
        self.latest = reading;
        match message {
            PenMessage::Down => {
                self.down = reading;
                // A new press: the lift of the last one no longer applies.
                self.up = None;
            }
            PenMessage::Up => self.up = reading,
            PenMessage::Update => {}
        }
        if in_contact {
            self.contact = reading;
        }
    }

    /// The reading for a pointer event in `phase` that came from the pen.
    pub(super) fn pick(&self, phase: Phase) -> Option<Reading> {
        match phase {
            Phase::Down => self.down,
            Phase::Move(true) => self.contact.or(self.latest),
            Phase::Move(false) => self.latest,
            Phase::Up => self.up.or(self.latest),
        }
    }
}
