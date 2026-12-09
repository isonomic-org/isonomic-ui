// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks the pen reading on Windows with the system's own pen input: opens
//! a window, injects a synthetic pen (hover, press, drag, lift, then the
//! eraser), and checks what the window's pointer events report.
//!
//! It moves a pen over the desktop, so it runs only when asked:
//!
//! ```sh
//! PEN_INPUT_CHECK=1 cargo test -p isonomic-ui --test pen_input
//! ```
//!
//! It needs Windows 10 (1809) or later and a desktop session.

fn main() {
    #[cfg(target_os = "windows")]
    {
        if std::env::var("PEN_INPUT_CHECK").as_deref() != Ok("1") {
            println!("pen_input: skipped; set PEN_INPUT_CHECK=1 to inject pen input");
            return;
        }
        std::process::exit(check::run());
    }
    #[cfg(not(target_os = "windows"))]
    println!("pen_input: skipped; the check uses the pen input of Windows");
}

#[cfg(target_os = "windows")]
mod check {
    use std::{
        cell::RefCell,
        rc::Rc,
        sync::atomic::{AtomicI32, Ordering},
        time::Duration,
    };

    use isonomic_ui::base::{PointerEventExt as _, PointerKind, PointerSample};
    use isonomic_ui::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Controls::{
        CreateSyntheticPointerDevice, DestroySyntheticPointerDevice, HSYNTHETICPOINTERDEVICE,
        POINTER_FEEDBACK_DEFAULT, POINTER_TYPE_INFO, POINTER_TYPE_INFO_0,
    };
    use windows::Win32::UI::Input::Pointer::{
        GetPointerPenInfo, InjectSyntheticPointerInput, POINTER_FLAG_DOWN, POINTER_FLAG_INCONTACT,
        POINTER_FLAG_INRANGE, POINTER_FLAG_PRIMARY, POINTER_FLAG_UP, POINTER_FLAG_UPDATE,
        POINTER_FLAGS, POINTER_INFO, POINTER_PEN_INFO,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetClientRect, GetMessageExtraInfo, HC_ACTION, HHOOK, MSG, PEN_FLAG_ERASER,
        PEN_FLAG_INVERTED, PEN_MASK_PRESSURE, PEN_MASK_ROTATION, PEN_MASK_TILT_X, PEN_MASK_TILT_Y,
        PM_REMOVE, PT_PEN, SetForegroundWindow, SetWindowsHookExW, WH_GETMESSAGE,
    };

    /// Prints every pointer and mouse message the thread takes, with what the
    /// system says about it, so a failing run shows what arrived and when.
    unsafe extern "system" fn trace(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let removed = wparam.0 & PM_REMOVE.0 as usize != 0;
        if code == HC_ACTION as i32 && removed && lparam.0 != 0 {
            // SAFETY: for this hook, `lparam` points at the message taken.
            let message = unsafe { &*(lparam.0 as *const MSG) };
            let id = (message.wParam.0 & 0xFFFF) as u32;
            match message.message {
                0x0245..=0x024A => {
                    let mut info = POINTER_PEN_INFO::default();
                    // SAFETY: writes only to `info`.
                    let read = unsafe { GetPointerPenInfo(id, &mut info) }.is_ok();
                    eprintln!(
                        "pen_input: trace pointer 0x{:04x} id {id} read {read} flags {:#x} mask {:#x} pressure {}",
                        message.message, info.penFlags, info.penMask, info.pressure
                    );
                }
                0x0200..=0x0202 => {
                    // SAFETY: reads a value of the thread's message queue.
                    let extra = unsafe { GetMessageExtraInfo() }.0 as u32;
                    eprintln!(
                        "pen_input: trace mouse 0x{:04x} extra {extra:#x}",
                        message.message
                    );
                }
                _ => {}
            }
        }
        // SAFETY: hands the message on unchanged.
        unsafe { CallNextHookEx(HHOOK::default(), code, wparam, lparam) }
    }

    /// The exit code: 0 when every expectation held.
    static RESULT: AtomicI32 = AtomicI32::new(2);

    #[derive(Clone, Copy, Debug)]
    enum Phase {
        Down,
        Move(bool),
        Up,
    }

    type Log = Rc<RefCell<Vec<(Phase, PointerSample)>>>;

    struct Pad {
        log: Log,
    }

    impl Render for Pad {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (down, moved, up) = (self.log.clone(), self.log.clone(), self.log.clone());
            div()
                .size_full()
                .bg(white())
                .on_mouse_down(MouseButton::Left, move |event, _, _| {
                    down.borrow_mut()
                        .push((Phase::Down, event.pointer_sample()));
                })
                .on_mouse_move(move |event, _, _| {
                    let pressed = event.pressed_button.is_some();
                    moved
                        .borrow_mut()
                        .push((Phase::Move(pressed), event.pointer_sample()));
                })
                .on_mouse_up(MouseButton::Left, move |event, _, _| {
                    up.borrow_mut().push((Phase::Up, event.pointer_sample()));
                })
        }
    }

    /// One frame of pen input at `at`, in screen pixels.
    fn frame(at: POINT, flags: POINTER_FLAGS, pen_flags: u32, pressure: u32) -> POINTER_TYPE_INFO {
        POINTER_TYPE_INFO {
            r#type: PT_PEN,
            Anonymous: POINTER_TYPE_INFO_0 {
                penInfo: POINTER_PEN_INFO {
                    pointerInfo: POINTER_INFO {
                        pointerType: PT_PEN,
                        pointerFlags: flags | POINTER_FLAG_PRIMARY,
                        ptPixelLocation: at,
                        ..Default::default()
                    },
                    penFlags: pen_flags,
                    penMask: PEN_MASK_PRESSURE
                        | PEN_MASK_ROTATION
                        | PEN_MASK_TILT_X
                        | PEN_MASK_TILT_Y,
                    pressure,
                    rotation: 90,
                    tiltX: 30,
                    tiltY: -20,
                },
            },
        }
    }

    /// The centre of the window's client area, in screen pixels.
    fn centre(window: &Window) -> Option<(HWND, POINT)> {
        let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(window).ok()?.as_raw()
        else {
            return None;
        };
        let hwnd = HWND(handle.hwnd.get() as _);
        let mut rect = RECT::default();
        // SAFETY: the window is open; both calls write only to the values given.
        unsafe { GetClientRect(hwnd, &mut rect) }.ok()?;
        let mut at = POINT {
            x: (rect.right - rect.left) / 2,
            y: (rect.bottom - rect.top) / 2,
        };
        unsafe { ClientToScreen(hwnd, &mut at) }.ok().ok()?;
        Some((hwnd, at))
    }

    fn inject(device: HSYNTHETICPOINTERDEVICE, frame: POINTER_TYPE_INFO) -> bool {
        // SAFETY: the device is live and the frame is fully set.
        match unsafe { InjectSyntheticPointerInput(device, &[frame]) } {
            Ok(()) => true,
            Err(error) => {
                eprintln!("pen_input: injecting failed: {error}");
                false
            }
        }
    }

    /// Whether the log holds what the injected pen should have reported.
    fn verdict(log: &[(Phase, PointerSample)]) -> bool {
        for (phase, sample) in log {
            eprintln!("pen_input: {phase:?} {sample:?}");
        }
        let close = |a: f32, b: f32| (a - b).abs() < 0.01;
        let leaning = |sample: &PointerSample| {
            close(sample.tilt_x, 30.) && close(sample.tilt_y, -20.) && close(sample.twist, 90.)
        };
        let downs: Vec<_> = log
            .iter()
            .filter(|(phase, _)| matches!(phase, Phase::Down))
            .map(|(_, sample)| *sample)
            .collect();
        let mut ok = true;
        let mut expect = |what: &str, held: bool| {
            eprintln!("pen_input: {} {what}", if held { "ok  " } else { "FAIL" });
            ok &= held;
        };
        expect(
            "a press with the pen tip at half pressure, leaning",
            downs.first().is_some_and(|sample| {
                sample.kind == PointerKind::Pen
                    && sample.has_pressure
                    && close(sample.pressure, 0.5)
                    && leaning(sample)
            }),
        );
        expect(
            "a drag at three quarters pressure",
            log.iter().any(|(phase, sample)| {
                matches!(phase, Phase::Move(true))
                    && sample.kind == PointerKind::Pen
                    && close(sample.pressure, 0.75)
            }),
        );
        let lifts: Vec<_> = log
            .iter()
            .filter(|(phase, _)| matches!(phase, Phase::Up))
            .map(|(_, sample)| *sample)
            .collect();
        expect(
            "two lifts, each from the stylus and pressing on nothing",
            lifts.len() == 2
                && lifts
                    .iter()
                    .all(|sample| sample.is_stylus() && sample.pressure == 0.),
        );
        expect(
            "the eraser lifted as the eraser",
            lifts
                .get(1)
                .is_some_and(|sample| sample.kind == PointerKind::Eraser),
        );
        expect(
            "a press with the eraser",
            downs.get(1).is_some_and(|sample| {
                sample.kind == PointerKind::Eraser && close(sample.pressure, 0.25)
            }),
        );
        ok
    }

    pub fn run() -> i32 {
        // A check that hangs fails rather than holding the machine.
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(60));
            eprintln!("pen_input: timed out");
            std::process::exit(3);
        });
        isonomic_ui::application()
            .with_quit_mode(QuitMode::Explicit)
            .run(|cx| {
                isonomic_ui::init(cx);
                // Set after the library's hook, so it sees each message first.
                // SAFETY: a plain function, on this thread only.
                let _ = unsafe {
                    SetWindowsHookExW(
                        WH_GETMESSAGE,
                        Some(trace),
                        HINSTANCE::default(),
                        GetCurrentThreadId(),
                    )
                };
                let log: Log = Rc::default();
                let options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(480.), px(360.)),
                        cx,
                    ))),
                    focus: true,
                    show: true,
                    ..Default::default()
                };
                let pad_log = log.clone();
                let (window, _) =
                    isonomic_ui::open_window(options, cx, |_, cx| cx.new(|_| Pad { log: pad_log }))
                        .expect("open the pad window");
                cx.spawn(async move |cx| {
                    let executor = cx.background_executor().clone();
                    let pause = |ms| executor.timer(Duration::from_millis(ms));
                    pause(800).await;
                    let place = window
                        .update(cx, |_, window, _| centre(window))
                        .ok()
                        .flatten();
                    let passed = 'check: {
                        let Some((hwnd, at)) = place else {
                            eprintln!("pen_input: no window to aim at");
                            break 'check false;
                        };
                        // SAFETY: the window is open.
                        let _ = unsafe { SetForegroundWindow(hwnd) };
                        // SAFETY: creates a device this check owns and destroys.
                        let device = match unsafe {
                            CreateSyntheticPointerDevice(PT_PEN, 1, POINTER_FEEDBACK_DEFAULT)
                        } {
                            Ok(device) => device,
                            Err(error) => {
                                eprintln!("pen_input: no synthetic pen: {error}");
                                break 'check false;
                            }
                        };
                        let near = POINT { x: at.x + 40, ..at };
                        let hover = POINTER_FLAG_INRANGE | POINTER_FLAG_UPDATE;
                        let press = POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT;
                        let frames = [
                            frame(at, hover, 0, 0),
                            frame(at, press | POINTER_FLAG_DOWN, 0, 512),
                            frame(near, press | POINTER_FLAG_UPDATE, 0, 768),
                            frame(near, POINTER_FLAG_INRANGE | POINTER_FLAG_UP, 0, 0),
                            // The tip leaves range; the pen is turned over and
                            // the eraser end comes near, then touches.
                            frame(near, POINTER_FLAG_UPDATE, 0, 0),
                            frame(at, hover, PEN_FLAG_INVERTED, 0),
                            frame(at, press | POINTER_FLAG_DOWN, PEN_FLAG_ERASER, 256),
                            frame(
                                at,
                                POINTER_FLAG_INRANGE | POINTER_FLAG_UP,
                                PEN_FLAG_ERASER,
                                0,
                            ),
                            frame(at, POINTER_FLAG_UPDATE, 0, 0),
                        ];
                        let mut injected = true;
                        for frame in frames {
                            injected &= inject(device, frame);
                            pause(120).await;
                        }
                        // SAFETY: the device was created above.
                        unsafe { DestroySyntheticPointerDevice(device) };
                        pause(300).await;
                        injected && verdict(&log.borrow())
                    };
                    RESULT.store(if passed { 0 } else { 1 }, Ordering::SeqCst);
                    eprintln!("pen_input: {}", if passed { "passed" } else { "failed" });
                    cx.update(|cx| cx.quit());
                })
                .detach();
            });
        RESULT.load(Ordering::SeqCst)
    }
}
