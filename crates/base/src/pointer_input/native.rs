// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads the stylus state of the system event being handled.

#[cfg(not(target_os = "windows"))]
use super::{Native, Phase};

#[cfg(target_os = "windows")]
mod pen_messages;
#[cfg(target_os = "windows")]
pub(super) use pen_messages::{read, watch};

/// No reading on this system: every pointer event is taken as it comes.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(super) fn read(_: Phase) -> Native {
    Native::Plain
}

/// Nothing to watch on this system.
#[cfg(not(target_os = "windows"))]
pub(super) fn watch() {}

/// What the system event being handled says about a pointer event in
/// `phase`.
#[cfg(target_os = "macos")]
pub(super) fn read(phase: Phase) -> Native {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEventSubtype, NSEventType};

    use super::Reading;

    // Pointer listeners run on the main thread. For an event the system
    // delivers, they run inside its delivery, so the application's current
    // event is the one handled. A move repeated while a button is held still
    // is made up later, when the current event may be any other.
    let Some(main_thread) = MainThreadMarker::new() else {
        return Native::Other;
    };
    let Some(event) = NSApplication::sharedApplication(main_thread).currentEvent() else {
        return Native::Other;
    };
    let kind = event.r#type();
    let matching: &[NSEventType] = match phase {
        Phase::Down => &[
            NSEventType::LeftMouseDown,
            NSEventType::RightMouseDown,
            NSEventType::OtherMouseDown,
        ],
        Phase::Move(true) => &[
            NSEventType::LeftMouseDragged,
            NSEventType::RightMouseDragged,
            NSEventType::OtherMouseDragged,
        ],
        Phase::Move(false) => &[NSEventType::MouseMoved],
        Phase::Up => &[
            NSEventType::LeftMouseUp,
            NSEventType::RightMouseUp,
            NSEventType::OtherMouseUp,
        ],
    };
    if !matching.contains(&kind) {
        return Native::Other;
    }
    // Only mouse events have a subtype; asking another event raises.
    if event.subtype() != NSEventSubtype::TabletPoint {
        return Native::Plain;
    }
    // A move with no button held presses on nothing, and the system does not
    // promise a pressure for it.
    let pressure = if phase == Phase::Move(false) {
        0.
    } else {
        event.pressure()
    };
    let tilt = event.tilt();
    Native::Stylus(Reading::from_scaled(
        pressure,
        tilt.x as f32,
        tilt.y as f32,
        event.rotation(),
    ))
}
