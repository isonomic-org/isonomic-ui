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
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(super) fn watch() {}

/// A watch on events, kept for as long as it should run.
#[cfg(target_os = "macos")]
type Monitor = objc2::rc::Retained<objc2::runtime::AnyObject>;

#[cfg(target_os = "macos")]
thread_local! {
    /// The tool near the tablet for each stylus.
    static TOOLS: std::cell::RefCell<super::tools::Tools> = std::cell::RefCell::default();
    /// The application's watches on proximity events, once set up: one for
    /// the events sent to it, one for those sent to other applications.
    static MONITORS: std::cell::OnceCell<[Option<Monitor>; 2]> =
        const { std::cell::OnceCell::new() };
}

/// Starts watching the proximity events that say which end of a stylus
/// comes near the tablet, in this application and in the others, so a stylus
/// turned over while another application is in front is still seen. Does
/// nothing off the main thread, or when already watching.
#[cfg(target_os = "macos")]
pub(super) fn watch() {
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSEvent, NSEventMask};

    if MainThreadMarker::new().is_none() {
        return;
    }
    MONITORS.with(|monitors| {
        monitors.get_or_init(|| {
            let local = RcBlock::new(|event: NonNull<NSEvent>| -> *mut NSEvent {
                // SAFETY: the system hands the handler a live event.
                note_proximity(unsafe { event.as_ref() });
                event.as_ptr()
            });
            let global = RcBlock::new(|event: NonNull<NSEvent>| {
                // SAFETY: the system hands the handler a live event.
                note_proximity(unsafe { event.as_ref() });
            });
            [
                // SAFETY: the handler returns the event it was given,
                // unchanged.
                unsafe {
                    NSEvent::addLocalMonitorForEventsMatchingMask_handler(
                        NSEventMask::TabletProximity,
                        &local,
                    )
                },
                NSEvent::addGlobalMonitorForEventsMatchingMask_handler(
                    NSEventMask::TabletProximity,
                    &global,
                ),
            ]
        });
    });
}

/// Records which tool a proximity event brings into range or takes out of
/// it.
#[cfg(target_os = "macos")]
fn note_proximity(event: &objc2_app_kit::NSEvent) {
    use objc2_app_kit::NSPointingDeviceType;

    use super::PointerKind;

    let kind = match event.pointingDeviceType() {
        NSPointingDeviceType::Eraser => PointerKind::Eraser,
        // A puck on the tablet moves the pointer as a mouse does.
        NSPointingDeviceType::Cursor => PointerKind::Mouse,
        _ => PointerKind::Pen,
    };
    let (device, entering) = (event.deviceID(), event.isEnteringProximity());
    TOOLS.with_borrow_mut(|tools| tools.proximity(device, kind, entering));
}

/// What the system event being handled says about a pointer event in
/// `phase`.
#[cfg(target_os = "macos")]
pub(super) fn read(phase: Phase) -> Native {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEventSubtype, NSEventType};

    use super::{PointerKind, Reading};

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
    // A listener can run before the application calls `init`.
    watch();
    // Only mouse events have a subtype; asking another event raises.
    match event.subtype() {
        NSEventSubtype::TabletPoint => {}
        // Some tablets send proximity as a mouse event of its own subtype,
        // which the watch on proximity events does not see. It is read here
        // when a pointer listener asks for it.
        NSEventSubtype::TabletProximity => {
            note_proximity(&event);
            return Native::Plain;
        }
        _ => return Native::Plain,
    }
    // A move with no button held presses on nothing, and the system does not
    // promise a pressure for it.
    let pressure = if phase == Phase::Move(false) {
        0.
    } else {
        event.pressure()
    };
    let tilt = event.tilt();
    let kind = TOOLS.with_borrow(|tools| tools.kind(event.deviceID()));
    // A puck is read as a mouse is, with the mouse's defaults.
    if kind == PointerKind::Mouse {
        return Native::Plain;
    }
    Native::Stylus(
        Reading::from_scaled(pressure, tilt.x as f32, tilt.y as f32, event.rotation())
            .with_kind(kind),
    )
}
