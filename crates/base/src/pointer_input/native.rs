// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads the stylus state of the system event being handled.

use super::Reading;

/// The stylus state of the event being handled, or `None` when the event
/// does not come from a stylus or the system offers no reading.
#[cfg(not(target_os = "macos"))]
pub(super) fn read() -> Option<Reading> {
    None
}

/// The stylus state of the event being handled, or `None` when the event
/// does not come from a stylus.
#[cfg(target_os = "macos")]
pub(super) fn read() -> Option<Reading> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEventSubtype, NSEventType};

    use super::PointerKind;

    // Pointer listeners run on the main thread, inside the system's delivery
    // of the event, so the application's current event is the one handled.
    let main_thread = MainThreadMarker::new()?;
    let event = NSApplication::sharedApplication(main_thread).currentEvent()?;
    let kind = event.r#type();
    let from_tablet = if kind == NSEventType::TabletPoint {
        true
    } else if [
        NSEventType::LeftMouseDown,
        NSEventType::LeftMouseUp,
        NSEventType::LeftMouseDragged,
        NSEventType::RightMouseDown,
        NSEventType::RightMouseUp,
        NSEventType::RightMouseDragged,
        NSEventType::OtherMouseDown,
        NSEventType::OtherMouseUp,
        NSEventType::OtherMouseDragged,
        NSEventType::MouseMoved,
    ]
    .contains(&kind)
    {
        // Only mouse events have a subtype; asking another event raises.
        event.subtype() == NSEventSubtype::TabletPoint
    } else {
        false
    };
    if !from_tablet {
        return None;
    }
    // The system gives the lean as -1..=1 on each axis, with positive `y`
    // away from the user.
    let tilt = event.tilt();
    Some(Reading {
        kind: PointerKind::Pen,
        pressure: event.pressure(),
        tilt_x: tilt.x as f32 * 90.,
        tilt_y: -(tilt.y as f32) * 90.,
        twist: event.rotation(),
    })
}
