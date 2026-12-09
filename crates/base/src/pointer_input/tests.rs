// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use gpui::{Modifiers, MouseButton, point, px};

use super::pen_edges::{PenEdges, PenMessage};
use super::tools::Tools;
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
fn an_override_is_reported_until_cleared() {
    let pen = PointerSample::pen(0.8).with_tilt(20., -10.).with_twist(45.);
    set_pointer_sample_override(Some(pen));
    assert_eq!(down().pointer_sample(), pen);
    assert_eq!(moved(true).pointer_sample(), pen);
    // With no button held the pen presses on nothing, and still leans.
    let lifted = PointerSample::pen(0.).with_tilt(20., -10.).with_twist(45.);
    assert_eq!(moved(false).pointer_sample(), lifted);
    assert_eq!(up().pointer_sample(), lifted);
    set_pointer_sample_override(None);
    assert_eq!(down().pointer_sample(), PointerSample::mouse(true));
}

#[test]
fn a_reading_is_scaled_from_what_the_system_gives() {
    let reading = Reading::from_scaled(0.4, 0.5, 0.5, 30.);
    assert_eq!(reading.kind, PointerKind::Pen);
    assert_eq!(reading.pressure, 0.4);
    // Right is positive; away from the user is negative.
    assert_eq!((reading.tilt_x, reading.tilt_y), (45., -45.));
    assert_eq!(reading.twist, 30.);
    assert_eq!(Reading::from_scaled(1., -1., -1., 0.).tilt_x, -90.);
    assert_eq!(Reading::from_scaled(1., -1., -1., 0.).tilt_y, 90.);
}

#[test]
fn a_repeated_move_keeps_the_strokes_reading() {
    let stroke = Cell::new(None);
    let light = Reading::from_scaled(0.2, 0., 0., 0.);
    let hard = Reading::from_scaled(0.9, 0.3, 0., 0.);

    assert_eq!(
        resolve(Phase::Down, Native::Stylus(light), &stroke),
        Some(light)
    );
    assert_eq!(
        resolve(Phase::Move(true), Native::Stylus(hard), &stroke),
        Some(hard)
    );
    // The stylus rests; a move is repeated while another event is current.
    assert_eq!(
        resolve(Phase::Move(true), Native::Other, &stroke),
        Some(hard)
    );
    assert_eq!(
        resolve(Phase::Move(true), Native::Other, &stroke),
        Some(hard)
    );
    // Lifting ends the stroke, and nothing of it is carried further.
    assert_eq!(
        resolve(Phase::Up, Native::Stylus(hard), &stroke),
        Some(hard)
    );
    assert_eq!(stroke.get(), None);
    assert_eq!(resolve(Phase::Move(true), Native::Other, &stroke), None);
}

#[test]
fn a_mouse_stroke_carries_no_stylus_reading() {
    let stroke = Cell::new(None);
    let pen = Reading::from_scaled(0.6, 0., 0., 0.);

    assert_eq!(resolve(Phase::Down, Native::Plain, &stroke), None);
    assert_eq!(resolve(Phase::Move(true), Native::Other, &stroke), None);
    assert_eq!(resolve(Phase::Up, Native::Plain, &stroke), None);

    // A stylus that hovers starts no stroke to carry.
    assert_eq!(
        resolve(Phase::Move(false), Native::Stylus(pen), &stroke),
        Some(pen)
    );
    assert_eq!(resolve(Phase::Move(false), Native::Other, &stroke), None);
    // A mouse taking over mid-stroke ends the stylus's reading.
    assert_eq!(
        resolve(Phase::Down, Native::Stylus(pen), &stroke),
        Some(pen)
    );
    assert_eq!(resolve(Phase::Move(true), Native::Plain, &stroke), None);
    assert_eq!(resolve(Phase::Move(true), Native::Other, &stroke), None);
    // A made-up press or release has no reading of its own.
    assert_eq!(resolve(Phase::Down, Native::Other, &stroke), None);
    assert_eq!(resolve(Phase::Up, Native::Other, &stroke), None);
}

#[test]
fn values_are_kept_in_range() {
    assert_eq!(PointerSample::pen(3.).pressure, 1.);
    assert_eq!(PointerSample::pen(-1.).pressure, 0.);
    assert_eq!(PointerSample::pen(f32::NAN).pressure, 0.);
    assert_eq!(PointerSample::pen(f32::INFINITY).pressure, 1.);
    assert!(PointerSample::pen(0.3).has_pressure);

    let leaning = PointerSample::pen(0.5).with_tilt(120., -200.);
    assert_eq!((leaning.tilt_x, leaning.tilt_y), (90., -90.));
    let upright = PointerSample::pen(0.5).with_tilt(f32::NAN, f32::NAN);
    assert_eq!((upright.tilt_x, upright.tilt_y), (0., 0.));

    assert_eq!(PointerSample::pen(0.5).with_twist(370.).twist, 10.);
    assert_eq!(PointerSample::pen(0.5).with_twist(-90.).twist, 270.);
    assert_eq!(PointerSample::pen(0.5).with_twist(f32::NAN).twist, 0.);
    assert_eq!(PointerSample::pen(0.5).with_twist(f32::INFINITY).twist, 0.);
}

#[test]
fn kinds_tell_a_stylus_from_the_rest() {
    assert!(PointerSample::pen(0.5).is_stylus());
    assert!(
        PointerSample::pen(0.5)
            .with_kind(PointerKind::Eraser)
            .is_stylus()
    );
    assert!(
        !PointerSample::pen(0.5)
            .with_kind(PointerKind::Touch)
            .is_stylus()
    );
    assert_eq!(PointerKind::default(), PointerKind::Mouse);
}

#[test]
fn lean_reads_as_altitude_and_azimuth() {
    let right = PointerSample::pen(0.5).with_tilt(30., 0.);
    assert!(close(right.altitude(), 60.));
    assert!(close(right.azimuth(), 0.));

    let toward = PointerSample::pen(0.5).with_tilt(0., 30.);
    assert!(close(toward.altitude(), 60.));
    assert!(close(toward.azimuth(), 90.));

    let left = PointerSample::pen(0.5).with_tilt(-45., 0.);
    assert!(close(left.altitude(), 45.));
    assert!(close(left.azimuth(), 180.));

    let away = PointerSample::pen(0.5).with_tilt(0., -45.);
    assert!(close(away.azimuth(), 270.));

    let flat = PointerSample::pen(0.5).with_tilt(90., 0.);
    assert_eq!(flat.altitude(), 0.);
    assert!(close(flat.azimuth(), 0.));
    let flat_away = PointerSample::pen(0.5).with_tilt(0., -90.);
    assert_eq!(flat_away.altitude(), 0.);
    assert!(close(flat_away.azimuth(), 270.));
}

#[test]
fn altitude_and_azimuth_round_trip() {
    for (altitude, azimuth) in [(60., 0.), (45., 135.), (20., 250.), (75., 315.), (10., 90.)] {
        let sample = PointerSample::pen(0.5).with_altitude_azimuth(altitude, azimuth);
        assert!(close(sample.altitude(), altitude), "{altitude} {azimuth}");
        assert!(close(sample.azimuth(), azimuth), "{altitude} {azimuth}");
    }

    let upright = PointerSample::pen(0.5).with_altitude_azimuth(90., 200.);
    assert_eq!((upright.tilt_x, upright.tilt_y), (0., 0.));
    let flat = PointerSample::pen(0.5).with_altitude_azimuth(0., 180.);
    assert_eq!((flat.tilt_x, flat.tilt_y), (-90., 0.));
    // Lying flat on a diagonal leans all the way on both axes.
    let diagonal = PointerSample::pen(0.5).with_altitude_azimuth(0., 30.);
    assert_eq!((diagonal.tilt_x, diagonal.tilt_y), (90., 90.));
    assert!(close(diagonal.azimuth(), 45.));

    let leaning = PointerSample::pen(0.5).with_tilt(10., 10.);
    for (altitude, azimuth) in [(f32::NAN, 0.), (45., f32::NAN), (45., f32::INFINITY)] {
        let upright = leaning.with_altitude_azimuth(altitude, azimuth);
        assert_eq!((upright.tilt_x, upright.tilt_y), (0., 0.));
    }
    // An altitude out of range is clamped, as a tilt is.
    let below = leaning.with_altitude_azimuth(f32::NEG_INFINITY, 0.);
    assert_eq!((below.tilt_x, below.tilt_y), (90., 0.));
    let above = leaning.with_altitude_azimuth(f32::INFINITY, 0.);
    assert_eq!((above.tilt_x, above.tilt_y), (0., 0.));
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

#[test]
fn a_pen_reading_is_scaled_from_what_windows_gives() {
    // Pressure, rotation and both tilts measured.
    let all = 0x1 | 0x2 | 0x4 | 0x8;
    let reading = Reading::from_pen(PenInfo {
        flags: 0,
        mask: all,
        pressure: 512,
        rotation: 90,
        tilt_x: 30,
        tilt_y: -20,
    });
    assert_eq!(reading.kind, PointerKind::Pen);
    assert!(reading.has_pressure);
    assert!(close(reading.pressure, 0.5));
    assert_eq!(
        (reading.tilt_x, reading.tilt_y, reading.twist),
        (30., -20., 90.)
    );
    let sample = reading.sample(true);
    assert_eq!(
        sample,
        PointerSample::pen(0.5).with_tilt(30., -20.).with_twist(90.)
    );

    // Full pressure is 1024.
    let full = Reading::from_pen(PenInfo {
        mask: all,
        pressure: 1024,
        ..PenInfo::default()
    });
    assert_eq!(full.sample(true).pressure, 1.);

    // The eraser touching, and the pen turned over near the surface.
    for flags in [0x4, 0x2] {
        let eraser = Reading::from_pen(PenInfo {
            flags,
            mask: all,
            ..PenInfo::default()
        });
        assert_eq!(eraser.kind, PointerKind::Eraser);
    }
    // The barrel button alone leaves the writing tip.
    let barrel = Reading::from_pen(PenInfo {
        flags: 0x1,
        ..PenInfo::default()
    });
    assert_eq!(barrel.kind, PointerKind::Pen);
}

#[test]
fn a_pen_that_measures_nothing_reads_as_upright_without_pressure() {
    let reading = Reading::from_pen(PenInfo {
        mask: 0,
        pressure: 900,
        rotation: 45,
        tilt_x: 40,
        tilt_y: 40,
        ..PenInfo::default()
    });
    assert!(!reading.has_pressure);
    assert_eq!(
        (reading.tilt_x, reading.tilt_y, reading.twist),
        (0., 0., 0.)
    );
    let pressed = reading.sample(true);
    assert_eq!(pressed.kind, PointerKind::Pen);
    assert!(!pressed.has_pressure);
    assert_eq!(pressed.pressure, DEFAULT_PRESSURE);
    assert_eq!(reading.sample(false).pressure, 0.);
}

#[test]
fn proximity_says_which_tool_is_near() {
    let mut tools = Tools::default();
    // Nothing seen yet: a tablet reading comes from the pen.
    assert_eq!(tools.kind(7), PointerKind::Pen);

    tools.proximity(7, PointerKind::Eraser, true);
    tools.proximity(9, PointerKind::Pen, true);
    assert_eq!(tools.kind(7), PointerKind::Eraser);
    assert_eq!(tools.kind(9), PointerKind::Pen);

    // Turned over: the eraser leaves, the pen comes into range.
    tools.proximity(7, PointerKind::Eraser, false);
    assert_eq!(tools.kind(7), PointerKind::Pen);
    tools.proximity(7, PointerKind::Pen, true);
    assert_eq!(tools.kind(7), PointerKind::Pen);

    // A later report for a device replaces the earlier one.
    tools.proximity(9, PointerKind::Mouse, true);
    assert_eq!(tools.kind(9), PointerKind::Mouse);
    assert_eq!(tools.near.len(), 2);
}

#[test]
fn a_reading_carries_its_tool() {
    let reading = Reading::from_scaled(0.4, 0., 0., 0.).with_kind(PointerKind::Eraser);
    assert_eq!(reading.kind, PointerKind::Eraser);
    let stroke = Cell::new(None);
    let read = resolve(Phase::Down, Native::Stylus(reading), &stroke);
    assert_eq!(read.map(|reading| reading.kind), Some(PointerKind::Eraser));
}

/// A pen reading at `pressure` from the tip, or from the eraser.
fn pen_at(pressure: f32, eraser: bool) -> Reading {
    let reading = Reading::from_scaled(pressure, 0., 0., 0.);
    if eraser {
        reading.with_kind(PointerKind::Eraser)
    } else {
        reading
    }
}

#[test]
fn pen_edges_read_a_tap_in_order() {
    let mut edges = PenEdges::new();
    let (hover, press, lift) = (pen_at(0., false), pen_at(0.5, false), pen_at(0., false));
    assert_eq!(edges.pick(Phase::Move(false)), None);

    edges.note(PenMessage::Update, false, Some(hover));
    assert_eq!(edges.pick(Phase::Move(false)), Some(hover));
    edges.note(PenMessage::Down, true, Some(press));
    assert_eq!(edges.pick(Phase::Down), Some(press));
    edges.note(PenMessage::Up, false, Some(lift));
    assert_eq!(edges.pick(Phase::Up), Some(lift));
}

#[test]
fn pen_edges_give_a_late_press_and_drag_their_own_readings() {
    // The mouse messages come after the whole stroke's pen messages.
    let mut edges = PenEdges::new();
    let press = pen_at(0.5, false);
    let drag = pen_at(0.75, false);
    let lift = Reading::from_scaled(0., 0.1, 0., 0.);
    let away = Reading::from_scaled(0., 0.3, 0., 0.);
    edges.note(PenMessage::Down, true, Some(press));
    // A pressed move before any update takes the press itself.
    assert_eq!(edges.pick(Phase::Move(true)), Some(press));
    edges.note(PenMessage::Update, true, Some(drag));
    edges.note(PenMessage::Up, false, Some(lift));
    edges.note(PenMessage::Update, false, Some(away));

    assert_eq!(edges.pick(Phase::Down), Some(press));
    assert_eq!(edges.pick(Phase::Move(true)), Some(drag));
    assert_eq!(edges.pick(Phase::Up), Some(lift));
    assert_eq!(edges.pick(Phase::Move(false)), Some(away));
}

#[test]
fn pen_edges_read_a_lift_that_comes_before_its_pen_up() {
    let mut edges = PenEdges::new();
    let first = pen_at(0.4, false);
    edges.note(PenMessage::Down, true, Some(first));
    edges.note(PenMessage::Up, false, Some(pen_at(0., false)));

    // A second press: the first lift no longer applies, so a lift before
    // the second pen up takes the pen as it is.
    let second = pen_at(0.9, true);
    let pressing = pen_at(0.8, true);
    edges.note(PenMessage::Down, true, Some(second));
    edges.note(PenMessage::Update, true, Some(pressing));
    assert_eq!(edges.pick(Phase::Down), Some(second));
    assert_eq!(edges.pick(Phase::Up), Some(pressing));
}

#[test]
fn pen_edges_fall_back_when_nothing_was_in_contact() {
    let mut edges = PenEdges::new();
    let hover = pen_at(0., false);
    edges.note(PenMessage::Update, false, Some(hover));
    // A pressed move with no pen message in contact takes the pen as it is.
    assert_eq!(edges.pick(Phase::Move(true)), Some(hover));
    // No pen down seen yet: a press has no pen reading.
    assert_eq!(edges.pick(Phase::Down), None);
}

#[test]
fn pen_edges_forget_the_pen_after_another_device() {
    let mut edges = PenEdges::new();
    edges.note(PenMessage::Down, true, Some(pen_at(0.6, false)));
    edges.note(PenMessage::Update, true, Some(pen_at(0.7, false)));
    assert!(edges.pick(Phase::Move(true)).is_some());
    // A message from a finger, say, in contact.
    edges.note(PenMessage::Update, true, None);
    assert_eq!(edges.pick(Phase::Move(false)), None);
    assert_eq!(edges.pick(Phase::Move(true)), None);
    assert_eq!(edges.pick(Phase::Up), None);
}

#[test]
fn pen_edges_count_a_pen_down_as_contact() {
    let mut edges = PenEdges::new();
    let press = pen_at(0.5, false);
    let hover = Reading::from_scaled(0., 0.2, 0., 0.);
    edges.note(PenMessage::Down, true, Some(press));
    // A message out of contact comes before the pressed move is handled.
    edges.note(PenMessage::Update, false, Some(hover));
    assert_eq!(edges.pick(Phase::Move(true)), Some(press));
}
