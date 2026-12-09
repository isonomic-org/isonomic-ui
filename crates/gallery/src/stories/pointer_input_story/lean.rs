// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lean of the stylus as a dial and in words, to check by hand that a
//! system reports the direction and the size of the lean the right way.

use isonomic_ui::base::PointerSample;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::*;

/// A lean smaller than this, in degrees from upright, does not count as
/// leaning, and an axis leaning less than this is not named.
const UPRIGHT: f32 = 5.;

const DIAL: f32 = 56.;

/// Which way the top of the stylus leans, as a reader holding it would say
/// it.
pub(super) fn lean_words(sample: &PointerSample) -> String {
    let across = if sample.tilt_x >= UPRIGHT {
        Some("right")
    } else if sample.tilt_x <= -UPRIGHT {
        Some("left")
    } else {
        None
    };
    let along = if sample.tilt_y >= UPRIGHT {
        Some("toward you")
    } else if sample.tilt_y <= -UPRIGHT {
        Some("away from you")
    } else {
        None
    };
    if 90. - sample.altitude() < UPRIGHT {
        return "upright".into();
    }
    match (across, along) {
        // Leaning, but less than the threshold on each axis: name the
        // larger one.
        (None, None) if sample.tilt_x.abs() >= sample.tilt_y.abs() => {
            if sample.tilt_x > 0. { "right" } else { "left" }.into()
        }
        (None, None) => if sample.tilt_y > 0. {
            "toward you"
        } else {
            "away from you"
        }
        .into(),
        (Some(one), None) | (None, Some(one)) => one.into(),
        (Some(across), Some(along)) => format!("{across}, {along}"),
    }
}

/// The end of the dial's hand, from its centre: the top of the stylus seen
/// from above, so the hand points the way it leans (down is toward the user)
/// and grows as it leans further.
pub(super) fn hand(sample: &PointerSample, radius: f32) -> Point<Pixels> {
    let reach = radius * sample.altitude().to_radians().cos();
    let (sin, cos) = sample.azimuth().to_radians().sin_cos();
    point(px(reach * cos), px(reach * sin))
}

/// The dial, with the lean in words and in degrees beside it.
pub(super) fn lean_readout(sample: PointerSample, cx: &App) -> impl IntoElement {
    let ring = cx.theme().border;
    let ink = cx.theme().foreground;
    h_flex()
        .gap_2()
        .child(
            div()
                .size(px(DIAL))
                .flex_none()
                .rounded_full()
                .border_1()
                .border_color(ring)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let centre = bounds.center();
                            let tip = centre + hand(&sample, DIAL / 2. - 4.);
                            let mut builder = PathBuilder::stroke(px(2.));
                            builder.move_to(centre);
                            builder.line_to(tip);
                            if let Ok(path) = builder.build() {
                                window.paint_path(path, ink);
                            }
                            let dot = px(6.);
                            let corner = tip - point(dot / 2., dot / 2.);
                            window.paint_quad(
                                fill(Bounds::new(corner, size(dot, dot)), ink)
                                    .corner_radii(dot / 2.),
                            );
                        },
                    )
                    .size_full(),
                ),
        )
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("Leans"),
                )
                .child(div().text_sm().child(lean_words(&sample)))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("{:.0}° from upright", 90. - sample.altitude())),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use core::prelude::v1::test;

    #[test]
    fn the_lean_is_put_in_words() {
        let pen = PointerSample::pen(0.5);
        assert_eq!(lean_words(&pen), "upright");
        assert_eq!(lean_words(&pen.with_tilt(3., -4.)), "upright");
        // About 5.6° from upright, though under 5° on each axis.
        assert_eq!(lean_words(&pen.with_tilt(4., -4.5)), "away from you");
        assert_eq!(lean_words(&pen.with_tilt(30., 0.)), "right");
        assert_eq!(lean_words(&pen.with_tilt(-30., 0.)), "left");
        assert_eq!(lean_words(&pen.with_tilt(0., 20.)), "toward you");
        assert_eq!(
            lean_words(&pen.with_tilt(-30., -20.)),
            "left, away from you"
        );
    }

    #[test]
    fn the_hand_points_the_way_the_stylus_leans() {
        let pen = PointerSample::pen(0.5);
        let close = |a: Pixels, b: f32| (f32::from(a) - b).abs() < 1e-3;

        let upright = hand(&pen, 20.);
        assert!(close(upright.x, 0.) && close(upright.y, 0.));

        // Toward the user is down the screen.
        let toward = hand(&pen.with_tilt(0., 90.), 20.);
        assert!(close(toward.x, 0.) && close(toward.y, 20.));

        let right = hand(&pen.with_tilt(45., 0.), 20.);
        assert!(close(right.x, 20. * 45f32.to_radians().sin()));
        assert!(close(right.y, 0.));
    }
}
