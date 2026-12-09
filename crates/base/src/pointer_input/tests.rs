// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use gpui::{Modifiers, MouseButton, point, px};

use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn down() -> MouseDownEvent {
    MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(4.), px(4.)),
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    }
}

fn moved(pressed: bool) -> MouseMoveEvent {
    MouseMoveEvent {
        position: point(px(4.), px(4.)),
        pressed_button: pressed.then_some(MouseButton::Left),
        modifiers: Modifiers::default(),
    }
}

fn up() -> MouseUpEvent {
    MouseUpEvent {
        button: MouseButton::Left,
        position: point(px(4.), px(4.)),
        modifiers: Modifiers::default(),
        click_count: 1,
    }
}

#[test]
fn a_mouse_gets_the_defaults() {
    let held = PointerSample::mouse(true);
    assert_eq!(held.kind, PointerKind::Mouse);
    assert_eq!(held.pressure, DEFAULT_PRESSURE);
    assert!(!held.has_pressure);
    assert_eq!((held.tilt_x, held.tilt_y, held.twist), (0., 0., 0.));
    assert_eq!(held.altitude(), 90.);
    assert_eq!(held.azimuth(), 0.);
    assert!(!held.is_stylus());

    assert_eq!(PointerSample::mouse(false).pressure, 0.);
    assert_eq!(PointerSample::default(), PointerSample::mouse(false));
}

#[test]
fn events_without_a_stylus_read_as_a_mouse() {
    set_pointer_sample_override(None);
    assert_eq!(down().pointer_sample(), PointerSample::mouse(true));
    assert_eq!(moved(true).pointer_sample(), PointerSample::mouse(true));
    assert_eq!(moved(false).pointer_sample(), PointerSample::mouse(false));
    assert_eq!(up().pointer_sample(), PointerSample::mouse(false));
}

#[test]
fn an_override_is_returned_as_it_is_until_cleared() {
    let pen = PointerSample::pen(0.8).tilt(20., -10.).twist(45.);
    set_pointer_sample_override(Some(pen));
    assert_eq!(down().pointer_sample(), pen);
    assert_eq!(moved(false).pointer_sample(), pen);
    assert_eq!(up().pointer_sample(), pen);
    set_pointer_sample_override(None);
    assert_eq!(down().pointer_sample(), PointerSample::mouse(true));
}

#[test]
fn values_are_kept_in_range() {
    assert_eq!(PointerSample::pen(3.).pressure, 1.);
    assert_eq!(PointerSample::pen(-1.).pressure, 0.);
    assert_eq!(PointerSample::pen(f32::NAN).pressure, 0.);
    assert_eq!(PointerSample::pen(f32::INFINITY).pressure, 1.);
    assert!(PointerSample::pen(0.3).has_pressure);

    let leaning = PointerSample::pen(0.5).tilt(120., -200.);
    assert_eq!((leaning.tilt_x, leaning.tilt_y), (90., -90.));
    let upright = PointerSample::pen(0.5).tilt(f32::NAN, f32::NAN);
    assert_eq!((upright.tilt_x, upright.tilt_y), (0., 0.));

    assert_eq!(PointerSample::pen(0.5).twist(370.).twist, 10.);
    assert_eq!(PointerSample::pen(0.5).twist(-90.).twist, 270.);
    assert_eq!(PointerSample::pen(0.5).twist(f32::NAN).twist, 0.);
    assert_eq!(PointerSample::pen(0.5).twist(f32::INFINITY).twist, 0.);
}

#[test]
fn kinds_tell_a_stylus_from_the_rest() {
    assert!(PointerSample::pen(0.5).is_stylus());
    assert!(
        PointerSample::pen(0.5)
            .kind(PointerKind::Eraser)
            .is_stylus()
    );
    assert!(!PointerSample::pen(0.5).kind(PointerKind::Touch).is_stylus());
    assert_eq!(PointerKind::default(), PointerKind::Mouse);
}

#[test]
fn lean_reads_as_altitude_and_azimuth() {
    let right = PointerSample::pen(0.5).tilt(30., 0.);
    assert!(close(right.altitude(), 60.));
    assert!(close(right.azimuth(), 0.));

    let toward = PointerSample::pen(0.5).tilt(0., 30.);
    assert!(close(toward.altitude(), 60.));
    assert!(close(toward.azimuth(), 90.));

    let left = PointerSample::pen(0.5).tilt(-45., 0.);
    assert!(close(left.altitude(), 45.));
    assert!(close(left.azimuth(), 180.));

    let away = PointerSample::pen(0.5).tilt(0., -45.);
    assert!(close(away.azimuth(), 270.));

    let flat = PointerSample::pen(0.5).tilt(90., 0.);
    assert_eq!(flat.altitude(), 0.);
    assert!(close(flat.azimuth(), 0.));
    let flat_away = PointerSample::pen(0.5).tilt(0., -90.);
    assert_eq!(flat_away.altitude(), 0.);
    assert!(close(flat_away.azimuth(), 270.));
}

#[test]
fn altitude_and_azimuth_round_trip() {
    for (altitude, azimuth) in [(60., 0.), (45., 135.), (20., 250.), (75., 315.), (10., 90.)] {
        let sample = PointerSample::pen(0.5).from_altitude_azimuth(altitude, azimuth);
        assert!(close(sample.altitude(), altitude), "{altitude} {azimuth}");
        assert!(close(sample.azimuth(), azimuth), "{altitude} {azimuth}");
    }

    let upright = PointerSample::pen(0.5).from_altitude_azimuth(90., 200.);
    assert_eq!((upright.tilt_x, upright.tilt_y), (0., 0.));
    let flat = PointerSample::pen(0.5).from_altitude_azimuth(0., 180.);
    assert_eq!((flat.tilt_x, flat.tilt_y), (-90., 0.));
    let not_a_number = PointerSample::pen(0.5)
        .tilt(10., 10.)
        .from_altitude_azimuth(f32::NAN, 0.);
    assert_eq!((not_a_number.tilt_x, not_a_number.tilt_y), (0., 0.));
}

#[test]
fn pressure_sets_the_width() {
    let width = PressureWidth::new(px(2.), px(10.));
    assert_eq!(width.width(&PointerSample::pen(0.)), px(2.));
    assert_eq!(width.width(&PointerSample::pen(1.)), px(10.));
    assert_eq!(width.width(&PointerSample::pen(0.5)), px(6.));
    // A mouse lands in the middle while pressed.
    assert_eq!(width.width(&PointerSample::mouse(true)), px(6.));
    assert_eq!(width.width(&PointerSample::mouse(false)), px(2.));
    // The wrong way round is swapped.
    assert_eq!(PressureWidth::new(px(10.), px(2.)), width);
}

#[test]
fn a_curve_shapes_the_width() {
    let linear = PressureWidth::new(px(0.), px(8.));
    let firm = linear.curve(2.);
    let soft = linear.curve(0.5);
    let light = PointerSample::pen(0.25);
    assert_eq!(firm.width(&light), px(0.5));
    assert_eq!(soft.width(&light), px(4.));
    assert_eq!(linear.curve(0.), linear);
    assert_eq!(linear.curve(f32::NAN), linear);
    assert_eq!(linear.curve(-2.), linear);
}
