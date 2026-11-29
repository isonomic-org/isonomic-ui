// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The level strip: columns of dots mirrored about a centre line. Your voice
//! scrolls in from the right; another speaker's is a spectrum tallest in the
//! middle; thinking is a small hump sweeping along the line. Empty slots stay
//! faintly drawn so the scale reads in silence.

use isonomic_ui::{
    AnyElement, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Styled as _, Window, canvas, point,
    px,
};

use super::bar_heights;

/// Dots on each side of the centre line.
pub(super) const HALF: usize = 5;
/// Spacing between dots in a column, and between columns.
const ROW: f32 = 8.;
const COL: f32 = 10.;
/// A lit dot's width; an empty slot is a little smaller.
const DOT: f32 = 4.;
const SLOT: f32 = 2.5;
/// The strip's height: every row plus a dot of room at each end.
pub(super) const HEIGHT: f32 = HALF as f32 * 2. * ROW + DOT * 2.;

/// Who has the floor, which sets the strip's shape and colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// The microphone is open and nobody talks.
    Idle,
    /// Your microphone is off.
    Muted,
    /// You are talking.
    User,
    /// Another speaker is talking.
    Agent,
    /// The other side is working out a reply.
    Thinking,
    /// The call is on hold or over.
    Hold,
}

/// A steady pseudo-random 0 to 1 per column.
fn hash(n: f32) -> f32 {
    let x = (n * 127.1 + 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// How many columns fit across `width`, never fewer than twelve.
pub(super) fn columns(width: f32) -> usize {
    ((width / COL).floor() as usize).max(12)
}

/// The spectrum's outline: tallest in the middle column, low at the ends.
fn envelope(column: usize, columns: usize) -> f32 {
    let d = (column as f32 + 0.5) / columns as f32 - 0.5;
    0.06 + 0.94 * (-(d * d) / 0.05).exp()
}

/// How many dots each column lights on each side of the line, 0 to
/// [`HALF`]. `history` is your recent loudness, oldest first; `level` the
/// other speaker's current loudness; `ms` the time the strip has run.
pub(super) fn dot_rows(
    mode: Mode,
    columns: usize,
    history: &[f32],
    level: f32,
    ms: f32,
    still: bool,
) -> Vec<usize> {
    let heights: Vec<f32> = match mode {
        Mode::User | Mode::Idle => {
            let damp = if mode == Mode::Idle { 0.35 } else { 1. };
            bar_heights(history, columns, 0.)
                .into_iter()
                .enumerate()
                .map(|(c, h)| h * damp * (0.55 + 0.45 * hash(c as f32)))
                .collect()
        }
        Mode::Agent => (0..columns)
            .map(|c| {
                if still {
                    envelope(c, columns) * 0.7
                } else {
                    let speed = 0.004 + 0.006 * hash(c as f32);
                    let wobble = 0.45 + 0.55 * (ms * speed + hash(c as f32 + 99.) * 6.).sin().abs();
                    envelope(c, columns) * level.clamp(0., 1.) * wobble * 1.6
                }
            })
            .collect(),
        Mode::Thinking if !still => {
            let span = columns as f32 + 10.;
            let at = (ms / 1500.).fract() * span - 5.;
            (0..columns)
                .map(|c| (1. - (c as f32 - at).abs() / 3.2).max(0.) * 0.42)
                .collect()
        }
        _ => vec![0.; columns],
    };
    heights
        .into_iter()
        .map(|h| ((h * HALF as f32).round().max(0.) as usize).min(HALF))
        .collect()
}

/// A filled dot of diameter `d` centred at (`x`, `y`).
fn dot(window: &mut Window, x: f32, y: f32, d: f32, color: Hsla) {
    let ring: Vec<_> = (0..12)
        .map(|step| {
            let angle = step as f32 / 12. * std::f32::consts::TAU;
            point(px(x + d / 2. * angle.cos()), px(y + d / 2. * angle.sin()))
        })
        .collect();
    let mut shape = PathBuilder::fill();
    shape.add_polygon(&ring, true);
    if let Ok(path) = shape.build() {
        window.paint_path(path, color);
    }
}

/// Paint the strip into `bounds`: faint slots, then the lit dots in `color`,
/// strongest at the centre line and fading to a third toward the ends.
fn paint(bounds: Bounds<Pixels>, rows: &[usize], color: Hsla, slot: Hsla, window: &mut Window) {
    let width = f32::from(bounds.size.width);
    let cols = rows.len();
    let x0 = f32::from(bounds.left()) + (width - cols as f32 * COL) / 2. + COL / 2.;
    let cy = f32::from(bounds.top()) + HEIGHT / 2.;
    for (c, lit) in rows.iter().enumerate() {
        let x = x0 + c as f32 * COL;
        for r in -(HALF as i32)..=(HALF as i32) {
            let y = cy + r as f32 * ROW;
            let on = r.unsigned_abs() as usize <= *lit;
            if on {
                let strength = 1. - 0.65 * ((y - cy).abs() / (HEIGHT / 2.));
                dot(window, x, y, DOT, color.alpha(color.a * strength));
            } else {
                dot(window, x, y, SLOT, slot);
            }
        }
    }
}

/// The strip as an element, filling the width at [`HEIGHT`].
pub(super) fn strip(
    mode: Mode,
    color: Hsla,
    slot: Hsla,
    history: Vec<f32>,
    level: f32,
    ms: f32,
    still: bool,
) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cols = columns(f32::from(bounds.size.width));
            let rows = dot_rows(mode, cols, &history, level, ms, still);
            paint(bounds, &rows, color, slot, window);
        },
    )
    .w_full()
    .h(px(HEIGHT))
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_has_room_for_every_row() {
        assert_eq!(HEIGHT, 88.);
        assert_eq!(columns(50.), 12);
        assert_eq!(columns(500.), 50);
    }

    #[test]
    fn silence_and_hold_light_only_the_centre() {
        for mode in [Mode::Muted, Mode::Hold] {
            assert!(
                dot_rows(mode, 20, &[1.; 20], 1., 0., false)
                    .iter()
                    .all(|n| *n == 0)
            );
        }
    }

    #[test]
    fn your_voice_arrives_from_the_right() {
        let rows = dot_rows(Mode::User, 20, &[1., 1.], 0., 0., false);
        assert_eq!(rows.len(), 20);
        assert!(rows[..18].iter().all(|n| *n == 0));
        assert!(rows[18..].iter().all(|n| *n > 0));
    }

    #[test]
    fn the_spectrum_is_tallest_in_the_middle() {
        let rows = dot_rows(Mode::Agent, 31, &[], 1., 0., true);
        let middle = rows[15];
        assert!(rows.iter().all(|n| *n <= middle));
        assert!(rows[0] < middle);
    }

    #[test]
    fn thinking_sweeps_a_small_hump() {
        let rows = dot_rows(Mode::Thinking, 30, &[], 0., 750., false);
        let lit: Vec<_> = rows.iter().enumerate().filter(|(_, n)| **n > 0).collect();
        assert!(!lit.is_empty() && lit.len() < 8);
        assert!(rows.iter().all(|n| *n <= 2));
    }
}
