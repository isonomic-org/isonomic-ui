// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which tool of each stylus is near the tablet, from the proximity events
//! the system sends as a tool comes into range and leaves it.

use super::PointerKind;

/// The tool near the tablet for each device that has said so.
#[derive(Debug, Default)]
#[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
pub(super) struct Tools {
    pub(super) near: Vec<(usize, PointerKind)>,
}

#[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
impl Tools {
    /// Records that `kind`, the tool of `device`, came into range
    /// (`entering`) or left it.
    pub(super) fn proximity(&mut self, device: usize, kind: PointerKind, entering: bool) {
        self.near.retain(|(near, _)| *near != device);
        if entering {
            self.near.push((device, kind));
        }
    }

    /// The tool of `device`: the one last seen coming into range, or the pen
    /// when none was, as for a stylus already in range when the application
    /// started watching.
    pub(super) fn kind(&self, device: usize) -> PointerKind {
        self.near
            .iter()
            .find(|(near, _)| *near == device)
            .map_or(PointerKind::Pen, |(_, kind)| *kind)
    }
}
