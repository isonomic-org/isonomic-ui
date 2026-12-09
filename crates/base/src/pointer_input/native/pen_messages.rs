// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads a pen on Windows. The system sends a pen's pointer messages first
//! and makes mouse messages from them afterwards; the window turns only the
//! mouse messages into pointer events. A hook on the thread's message queue
//! keeps the pen information of the last pointer messages, and a mouse
//! message that says it came from a pen takes its reading from there.
//!
//! The mouse message for a press can come late, after later pointer
//! messages, while the system waits to tell a tap from a drag. So a press
//! reads the pen as it was at the last pointer down, a move with the pen
//! down as it was at the last pointer message in contact, and any other move
//! as it is now. The mouse message for a lift can come before the pointer up, so a
//! lift reads the pointer up when one came after the last pointer down, and
//! the pen as it is now otherwise.

use std::cell::{Cell, OnceCell};

use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::Pointer::{GetPointerPenInfo, GetPointerType, POINTER_PEN_INFO};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageExtraInfo, HC_ACTION, HHOOK, MSG, PM_REMOVE, POINTER_INPUT_TYPE,
    PT_PEN, SetWindowsHookExW, WH_GETMESSAGE, WM_POINTERDOWN, WM_POINTERENTER, WM_POINTERLEAVE,
    WM_POINTERUP, WM_POINTERUPDATE,
};

use super::super::{Native, PenInfo, Phase, Reading};

/// The extra information of a mouse message the system made from pen or
/// touch input carries this signature in the bits of `SIGNATURE_MASK`.
const SIGNATURE_MASK: u32 = 0xFFFF_FF00;
const FROM_PEN_OR_TOUCH: u32 = 0xFF51_5700;
/// Set in that extra information when the input was touch.
const FROM_TOUCH: u32 = 0x80;

thread_local! {
    /// The hook on this thread's message queue, once set.
    static HOOK: OnceCell<Option<HHOOK>> = const { OnceCell::new() };
    /// The reading of the last pointer message from a pen; `None` after one
    /// from any other device.
    static PEN: Cell<Option<Reading>> = const { Cell::new(None) };
    /// The same, for the last pointer down, the last pointer message in
    /// contact with the surface and the last pointer up.
    static PEN_DOWN: Cell<Option<Reading>> = const { Cell::new(None) };
    static PEN_CONTACT: Cell<Option<Reading>> = const { Cell::new(None) };
    static PEN_UP: Cell<Option<Reading>> = const { Cell::new(None) };
}

/// The hook stays for the life of the thread: the library is linked into the
/// application, never unloaded on its own.
///
/// Starts keeping the pen information of the pointer messages this thread
/// takes from its queue. Does nothing when already keeping it.
pub(in super::super) fn watch() {
    HOOK.with(|hook| {
        hook.get_or_init(|| {
            // SAFETY: the hook procedure is a plain function that lives as
            // long as the program, and the hook is for this thread only.
            unsafe {
                SetWindowsHookExW(
                    WH_GETMESSAGE,
                    Some(take_message),
                    HINSTANCE::default(),
                    GetCurrentThreadId(),
                )
            }
            .ok()
        });
    });
}

/// What the message being handled says about a pointer event.
pub(in super::super) fn read(phase: Phase) -> Native {
    // A listener can run before the application calls `init`.
    watch();
    // SAFETY: reads a value of the thread's message queue.
    let extra = unsafe { GetMessageExtraInfo() }.0 as u32;
    if extra & SIGNATURE_MASK != FROM_PEN_OR_TOUCH || extra & FROM_TOUCH != 0 {
        return Native::Plain;
    }
    let kept = |pen: &'static std::thread::LocalKey<Cell<Option<Reading>>>| {
        pen.try_with(Cell::get).ok().flatten()
    };
    let reading = match phase {
        Phase::Down => kept(&PEN_DOWN),
        Phase::Up => kept(&PEN_UP).or_else(|| kept(&PEN)),
        Phase::Move(true) => kept(&PEN_CONTACT).or_else(|| kept(&PEN)),
        Phase::Move(false) => kept(&PEN),
    };
    reading.map_or(Native::Plain, Native::Stylus)
}

/// Called for every message this thread takes from its queue, before it is
/// handled.
unsafe extern "system" fn take_message(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let removed = wparam.0 & PM_REMOVE.0 as usize != 0;
    if code == HC_ACTION as i32 && removed && lparam.0 != 0 {
        // SAFETY: for this hook, `lparam` points at the message taken.
        let message = unsafe { &*(lparam.0 as *const MSG) };
        if matches!(
            message.message,
            WM_POINTERUPDATE | WM_POINTERDOWN | WM_POINTERUP | WM_POINTERENTER | WM_POINTERLEAVE
        ) {
            // The pointer's id is the low word of the message's `wParam`.
            let reading = pen_reading((message.wParam.0 & 0xFFFF) as u32);
            let _ = PEN.try_with(|pen| pen.set(reading));
            let edge = match message.message {
                WM_POINTERDOWN => Some(&PEN_DOWN),
                WM_POINTERUP => Some(&PEN_UP),
                _ => None,
            };
            if let Some(edge) = edge {
                let _ = edge.try_with(|pen| pen.set(reading));
            }
            // The high word of `wParam` carries the pointer's flags.
            const IN_CONTACT: usize = 0x0004;
            if (message.wParam.0 >> 16) & IN_CONTACT != 0 {
                let _ = PEN_CONTACT.try_with(|pen| pen.set(reading));
            }
            // A new press: the lift of the last one no longer applies.
            if message.message == WM_POINTERDOWN {
                let _ = PEN_UP.try_with(|pen| pen.set(None));
            }
        }
    }
    // SAFETY: hands the message on unchanged.
    unsafe { CallNextHookEx(HHOOK::default(), code, wparam, lparam) }
}

/// The reading of pointer `id` when it is a pen.
fn pen_reading(id: u32) -> Option<Reading> {
    let mut kind = POINTER_INPUT_TYPE::default();
    // SAFETY: both calls here write only to the value they are given.
    unsafe { GetPointerType(id, &mut kind) }.ok()?;
    if kind != PT_PEN {
        return None;
    }
    let mut info = POINTER_PEN_INFO::default();
    // SAFETY: as above.
    unsafe { GetPointerPenInfo(id, &mut info) }.ok()?;
    Some(Reading::from_pen(PenInfo {
        flags: info.penFlags,
        mask: info.penMask,
        pressure: info.pressure,
        rotation: info.rotation,
        tilt_x: info.tiltX,
        tilt_y: info.tiltY,
    }))
}
