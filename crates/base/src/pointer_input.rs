// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the pointing device reports beyond a position: how hard a stylus
//! presses, how it leans, and whether the pointer is a mouse, a pen, an
//! eraser or a finger.
//!
//! Read a [`PointerSample`] inside a mouse listener with
//! [`PointerEventExt::pointer_sample`]. A device that measures nothing
//! yields the defaults (see [`PointerSample::mouse`]), so one drawing
//! routine serves a mouse and a pen.

mod native;
#[cfg(test)]
mod tests;
mod tools;

use std::cell::Cell;

use gpui::{MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels};

/// The pressure reported for a held button on a device that measures none.
pub const DEFAULT_PRESSURE: f32 = 0.5;

/// The device behind a pointer event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PointerKind {
    /// A mouse or a trackpad, and any device that does not say what it is.
    #[default]
    Mouse,
    /// The writing tip of a stylus.
    Pen,
    /// The eraser end of a stylus, or its eraser button.
    Eraser,
    /// A finger on a touch screen.
    Touch,
}

/// The state of the pointing device for one pointer event.
///
/// The constructors and the `with_` methods keep every value in its range. A
/// field set directly is taken as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct PointerSample {
    /// The device behind the event.
    pub kind: PointerKind,
    /// How hard the pointer presses, from 0 to 1.
    pub pressure: f32,
    /// Whether the device measures pressure. When false, `pressure` is
    /// [`DEFAULT_PRESSURE`] while a button is held and 0 otherwise.
    pub has_pressure: bool,
    /// Lean to the left (negative) or right (positive), in degrees from
    /// upright, -90 to 90.
    pub tilt_x: f32,
    /// Lean away from the user (negative) or toward the user (positive), in
    /// degrees from upright, -90 to 90.
    pub tilt_y: f32,
    /// Rotation of the stylus around its own axis, in degrees, 0 up to 360.
    pub twist: f32,
}

impl Default for PointerSample {
    fn default() -> Self {
        Self::mouse(false)
    }
}

impl PointerSample {
    /// The sample of a device that measures nothing: a mouse, upright, with
    /// [`DEFAULT_PRESSURE`] while `pressed` and no pressure otherwise.
    pub fn mouse(pressed: bool) -> Self {
        Self {
            kind: PointerKind::Mouse,
            pressure: if pressed { DEFAULT_PRESSURE } else { 0. },
            has_pressure: false,
            tilt_x: 0.,
            tilt_y: 0.,
            twist: 0.,
        }
    }

    /// An upright pen pressing with `pressure`, clamped to 0..=1.
    pub fn pen(pressure: f32) -> Self {
        Self {
            kind: PointerKind::Pen,
            pressure: unit(pressure),
            has_pressure: true,
            ..Self::mouse(false)
        }
    }

    /// The same sample from another kind of device.
    pub fn with_kind(mut self, kind: PointerKind) -> Self {
        self.kind = kind;
        self
    }

    /// The same sample leaning `x` degrees to the right and `y` degrees
    /// toward the user, each clamped to -90..=90.
    pub fn with_tilt(mut self, x: f32, y: f32) -> Self {
        self.tilt_x = lean(x);
        self.tilt_y = lean(y);
        self
    }

    /// The same sample rotated `degrees` around the stylus's own axis,
    /// wrapped into 0..360.
    pub fn with_twist(mut self, degrees: f32) -> Self {
        self.twist = if degrees.is_finite() {
            degrees.rem_euclid(360.)
        } else {
            0.
        };
        self
    }

    /// The same sample with its lean given as an altitude and an azimuth
    /// (see [`altitude`](Self::altitude) and [`azimuth`](Self::azimuth)).
    /// The altitude is clamped to 0..=90; an altitude that is not a number,
    /// or an azimuth that is not finite, stands the stylus upright.
    ///
    /// Lying flat (altitude 0), a lean is all the way along each axis the
    /// azimuth points at, so a diagonal azimuth reads back as 45, 135, 225
    /// or 315.
    pub fn with_altitude_azimuth(self, altitude: f32, azimuth: f32) -> Self {
        if altitude.is_nan() || !azimuth.is_finite() {
            return self.with_tilt(0., 0.);
        }
        let altitude = altitude.clamp(0., 90.);
        if altitude >= 90. {
            return self.with_tilt(0., 0.);
        }
        let (sin, cos) = azimuth.to_radians().sin_cos();
        // Lying flat, the stylus leans all the way along whichever axes the
        // azimuth points at.
        let flat = |part: f32| {
            if part.abs() < 1e-6 {
                0.
            } else {
                90f32.copysign(part)
            }
        };
        if altitude <= 0. {
            return self.with_tilt(flat(cos), flat(sin));
        }
        let run = altitude.to_radians().tan();
        self.with_tilt(
            (cos / run).atan().to_degrees(),
            (sin / run).atan().to_degrees(),
        )
    }

    /// The angle between the stylus and the surface, in degrees: 90 when
    /// upright, 0 when lying flat.
    pub fn altitude(&self) -> f32 {
        if self.tilt_x == 0. && self.tilt_y == 0. {
            return 90.;
        }
        if self.tilt_x.abs() >= 90. || self.tilt_y.abs() >= 90. {
            return 0.;
        }
        let x = self.tilt_x.to_radians().tan();
        let y = self.tilt_y.to_radians().tan();
        (1. / x.hypot(y)).atan().to_degrees()
    }

    /// The direction the stylus leans in, in degrees, 0 up to 360: 0 to the
    /// right, 90 toward the user, 180 to the left, 270 away from the user.
    /// 0 when upright.
    pub fn azimuth(&self) -> f32 {
        if self.tilt_x == 0. && self.tilt_y == 0. {
            return 0.;
        }
        let x = self.tilt_x.to_radians().tan();
        let y = self.tilt_y.to_radians().tan();
        // Lying flat along an axis, the other axis decides nothing.
        let (x, y) = match (self.tilt_x.abs() >= 90., self.tilt_y.abs() >= 90.) {
            (true, false) => (self.tilt_x.signum(), 0.),
            (false, true) => (0., self.tilt_y.signum()),
            (true, true) => (self.tilt_x.signum(), self.tilt_y.signum()),
            (false, false) => (x, y),
        };
        y.atan2(x).to_degrees().rem_euclid(360.)
    }

    /// Whether the event comes from either end of a stylus.
    pub fn is_stylus(&self) -> bool {
        matches!(self.kind, PointerKind::Pen | PointerKind::Eraser)
    }
}

/// A number in 0..=1; anything that is not a number is 0.
fn unit(value: f32) -> f32 {
    if value.is_nan() {
        0.
    } else {
        value.clamp(0., 1.)
    }
}

/// A lean in -90..=90 degrees; anything that is not a number is upright.
fn lean(degrees: f32) -> f32 {
    if degrees.is_nan() {
        0.
    } else {
        degrees.clamp(-90., 90.)
    }
}

thread_local! {
    static OVERRIDE: Cell<Option<PointerSample>> = const { Cell::new(None) };
    /// The stylus reading of the stroke under way.
    static STROKE: Cell<Option<Reading>> = const { Cell::new(None) };
}

/// Starts watching what the system says about a stylus between pointer
/// events, such as which end of it comes near the tablet.
pub(crate) fn init() {
    native::watch();
}

/// Makes every later [`PointerEventExt::pointer_sample`] on this thread
/// report `sample`, until it is set back to `None`. As with a real device,
/// the pressure is reported as 0 for an event with no button held.
///
/// For an application that reads a device itself, and for tests.
pub fn set_pointer_sample_override(sample: Option<PointerSample>) {
    OVERRIDE.set(sample);
}

/// Where in a press a pointer event falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Down,
    /// A move, with a button held or not.
    Move(bool),
    Up,
}

impl Phase {
    fn pressed(self) -> bool {
        matches!(self, Phase::Down | Phase::Move(true))
    }
}

/// What the device reports for a stylus event.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reading {
    kind: PointerKind,
    pressure: f32,
    tilt_x: f32,
    tilt_y: f32,
    twist: f32,
}

impl Reading {
    /// A reading from what the system gives: pressure in 0..=1, the lean on
    /// each axis in -1..=1 with positive `y` away from the user, and the
    /// rotation in degrees.
    #[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
    fn from_scaled(pressure: f32, lean_x: f32, lean_y: f32, rotation: f32) -> Self {
        Self {
            kind: PointerKind::Pen,
            pressure,
            tilt_x: lean_x * 90.,
            tilt_y: -lean_y * 90.,
            twist: rotation,
        }
    }

    /// The same reading from another tool.
    #[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
    fn with_kind(mut self, kind: PointerKind) -> Self {
        self.kind = kind;
        self
    }
}

/// What the system event being handled says about a pointer event.
#[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Native {
    /// It is this pointer event, and it comes from a stylus.
    Stylus(Reading),
    /// It is this pointer event, from a device that measures nothing.
    Plain,
    /// It is some other event: the pointer event was made up from an
    /// earlier one, as a repeated move is while a button is held still.
    Other,
}

/// The stylus reading for a pointer event, keeping `stroke` (the reading of
/// the stroke under way) up to date. A move made up while a button is held
/// carries the stroke's last reading, so a stylus held still stays a stylus.
fn resolve(phase: Phase, native: Native, stroke: &Cell<Option<Reading>>) -> Option<Reading> {
    let reading = match native {
        Native::Stylus(reading) => Some(reading),
        Native::Plain => None,
        Native::Other if phase == Phase::Move(true) => stroke.get(),
        Native::Other => None,
    };
    stroke.set(if phase.pressed() { reading } else { None });
    reading
}

fn current_sample(phase: Phase) -> PointerSample {
    let pressed = phase.pressed();
    // A lifted pointer presses on nothing, whatever the reading says.
    let lifted = |mut sample: PointerSample| {
        if !pressed {
            sample.pressure = 0.;
        }
        sample
    };
    if let Some(sample) = OVERRIDE.get() {
        return lifted(sample);
    }
    match STROKE.with(|stroke| resolve(phase, native::read(phase), stroke)) {
        Some(reading) => lifted(
            PointerSample::pen(reading.pressure)
                .with_kind(reading.kind)
                .with_tilt(reading.tilt_x, reading.tilt_y)
                .with_twist(reading.twist),
        ),
        None => PointerSample::mouse(pressed),
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for gpui::MouseDownEvent {}
    impl Sealed for gpui::MouseMoveEvent {}
    impl Sealed for gpui::MouseUpEvent {}
}

/// The device's state for a pointer event.
///
/// Call it inside the listener the event is delivered to: the reading is the
/// one for the event being handled at that moment, so a stored event read
/// later reports the state of a later event.
pub trait PointerEventExt: sealed::Sealed {
    /// The state of the pointing device for this event.
    fn pointer_sample(&self) -> PointerSample;
}

impl PointerEventExt for MouseDownEvent {
    fn pointer_sample(&self) -> PointerSample {
        current_sample(Phase::Down)
    }
}

impl PointerEventExt for MouseMoveEvent {
    fn pointer_sample(&self) -> PointerSample {
        current_sample(Phase::Move(self.pressed_button.is_some()))
    }
}

impl PointerEventExt for MouseUpEvent {
    fn pointer_sample(&self) -> PointerSample {
        current_sample(Phase::Up)
    }
}

/// Turns pressure into the width of a stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressureWidth {
    min: Pixels,
    max: Pixels,
    exponent: f32,
}

impl PressureWidth {
    /// Widths from `min` at no pressure to `max` at full pressure. Given the
    /// wrong way round, the two are swapped.
    pub fn new(min: Pixels, max: Pixels) -> Self {
        let (min, max) = if min <= max { (min, max) } else { (max, min) };
        Self {
            min,
            max,
            exponent: 1.,
        }
    }

    /// Shapes the response: above 1 a light touch stays thin for longer,
    /// below 1 the stroke widens early. Anything that is not a positive,
    /// finite number leaves the response linear.
    pub fn curve(mut self, exponent: f32) -> Self {
        self.exponent = if exponent.is_finite() && exponent > 0. {
            exponent
        } else {
            1.
        };
        self
    }

    /// The width for `sample`. A device that measures no pressure gets the
    /// width at [`DEFAULT_PRESSURE`] while pressed.
    pub fn width(&self, sample: &PointerSample) -> Pixels {
        self.min + (self.max - self.min) * unit(sample.pressure).powf(self.exponent)
    }
}
