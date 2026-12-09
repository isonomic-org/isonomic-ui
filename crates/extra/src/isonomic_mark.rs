// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Isonomic mark, still or playing its intro.
//!
//! The mark is four people, each an arm and a head, a quarter turn apart.
//! Its intro, "Converge", swings the four in one after another, locks them
//! together and pulls the whole mark in tight before it settles: 90 frames
//! at 60 a second, a second and a half, ending on the still mark.
//!
//! The geometry is drawn on a canvas 116 units across, centred on the
//! mark. The keyframes below are the mark's own; changing one changes the
//! mark.

use std::time::Duration;

use isonomic_ui::base::animation::cubic_bezier;
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::{
    Animation, AnimationExt as _, App, Bounds, ElementId, Hsla, IntoElement, ParentElement as _,
    PathBuilder, Pixels, Point, Refineable as _, RenderOnce, StyleRefinement, Styled, Window,
    canvas, div, point, px,
};

/// Frames a second.
const FPS: f32 = 60.;
/// The frame the intro ends on: the still mark.
pub const LAST_FRAME: f32 = 90.;

/// The mark spans this many units either side of its centre: 116 across.
const HALF_EXTENT: f32 = 58.;

/// A person's arm: each vertex with its incoming and outgoing tangents.
const ARM: [([f32; 2], [f32; 2], [f32; 2]); 6] = [
    ([-13.643, -58.], [0., 0.], [0., 10.812]),
    ([-1.85, -29.077], [-7.56, -7.729], [7.56, 7.729]),
    ([26.804, -16.647], [-10.809, -0.24], [-4.858, 3.416]),
    ([14.182, -4.242], [3.5, -4.798], [-11.973, -3.015]),
    ([-16.005, -23.921], [7.59, 9.738], [-7.59, -9.738]),
    ([-27.716, -58.], [0., 12.347], [0., 0.]),
];
/// A person's head: a circle.
const HEAD_CENTER: [f32; 2] = [10.239, -40.514];
const HEAD_RADIUS: f32 = 12.3675;
/// Control distance for a quarter circle drawn as one cubic curve.
const KAPPA: f32 = 0.552_284_8;

/// Each person starts this many frames after the one before.
const STAGGER: f32 = 4.8;
/// A person fades in over this many frames, evenly.
const FADE: f32 = 4.104;
/// A person swings and drops into place over this many frames.
const SWING: f32 = 54.;
/// Where the swing starts, relative to the person's place: degrees, and
/// units above the centre.
const SWING_FROM: f32 = -80.;
const DROP_FROM: f32 = -84.;
/// The swing's easing, as a cubic curve's two control points.
const SWING_EASE: [f32; 4] = [0.16, 1., 0.3, 1.];

/// The whole mark's scale once the people have locked: the frame, the
/// scale relative to the still mark, and the easing to the next key.
const PULL: [(f32, f32, [f32; 4]); 4] = [
    (54., 1., [0.3, 0., 0.3, 1.]),
    (67.68, 448.393 / 482.143, [0.3, 0., 0.2, 1.]),
    (81., 489.375 / 482.143, [0.42, 0., 0.58, 1.]),
    (90., 1., [0., 0., 1., 1.]),
];

fn ease([x1, y1, x2, y2]: [f32; 4], x: f32) -> f32 {
    cubic_bezier(x1, y1, x2, y2)(x.clamp(0., 1.))
}

/// How long the intro runs: a second and a half.
pub fn intro_duration() -> Duration {
    Duration::from_secs_f32(LAST_FRAME / FPS)
}

/// The intro's frame `elapsed` after it starts, held on the last one.
pub fn frame_at(elapsed: Duration) -> f32 {
    (elapsed.as_secs_f32() * FPS).min(LAST_FRAME)
}

/// One person at one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// From 0, unseen, to 1.
    pub opacity: f32,
    /// Degrees, clockwise.
    pub rotation: f32,
    /// Units along the person's own axis; negative is away from the centre.
    pub lift: f32,
}

/// Person `index` (0 to 3) at `frame`.
pub fn pose(index: usize, frame: f32) -> Pose {
    let start = STAGGER * index as f32;
    let place = 90. * index as f32;
    let swung = ease(SWING_EASE, (frame - start) / SWING);
    Pose {
        opacity: ((frame - start) / FADE).clamp(0., 1.),
        rotation: place + SWING_FROM * (1. - swung),
        lift: DROP_FROM * (1. - swung),
    }
}

/// The whole mark's scale at `frame`, relative to the still mark.
pub fn pull(frame: f32) -> f32 {
    for pair in PULL.windows(2) {
        let ((from, a, easing), (to, b, _)) = (pair[0], pair[1]);
        if frame < to {
            let eased = ease(easing, (frame - from) / (to - from));
            return a + (b - a) * eased;
        }
    }
    1.
}

/// Paints the mark at `frame` with its centre at `center`, the still mark
/// `size` across, the whole mark turned `spin` degrees clockwise.
fn paint(
    center: Point<Pixels>,
    size: Pixels,
    spin: f32,
    frame: f32,
    color: Hsla,
    window: &mut Window,
) {
    let (cx, cy) = (f32::from(center.x), f32::from(center.y));
    let unit = f32::from(size) / (2. * HALF_EXTENT) * pull(frame);
    for index in 0..4 {
        let pose = pose(index, frame);
        if pose.opacity <= 0. {
            continue;
        }
        let (sin, cos) = (pose.rotation + spin).to_radians().sin_cos();
        let place = |[x, y]: [f32; 2]| -> Point<Pixels> {
            let y = y + pose.lift;
            point(
                px(cx + (x * cos - y * sin) * unit),
                px(cy + (x * sin + y * cos) * unit),
            )
        };
        let add = |a: [f32; 2], b: [f32; 2]| [a[0] + b[0], a[1] + b[1]];
        let color = color.opacity(pose.opacity);

        let mut arm = PathBuilder::fill();
        arm.move_to(place(ARM[0].0));
        for at in 0..ARM.len() {
            let (from, _, out) = ARM[at];
            let (to, into, _) = ARM[(at + 1) % ARM.len()];
            arm.cubic_bezier_to(place(to), place(add(from, out)), place(add(to, into)));
        }
        arm.close();
        if let Ok(arm) = arm.build() {
            window.paint_path(arm, color);
        }

        let [hx, hy] = HEAD_CENTER;
        let (r, k) = (HEAD_RADIUS, HEAD_RADIUS * KAPPA);
        let mut head = PathBuilder::fill();
        head.move_to(place([hx, hy - r]));
        head.cubic_bezier_to(
            place([hx + r, hy]),
            place([hx + k, hy - r]),
            place([hx + r, hy - k]),
        );
        head.cubic_bezier_to(
            place([hx, hy + r]),
            place([hx + r, hy + k]),
            place([hx + k, hy + r]),
        );
        head.cubic_bezier_to(
            place([hx - r, hy]),
            place([hx - k, hy + r]),
            place([hx - r, hy + k]),
        );
        head.cubic_bezier_to(
            place([hx, hy - r]),
            place([hx - r, hy - k]),
            place([hx - k, hy - r]),
        );
        head.close();
        if let Ok(head) = head.build() {
            window.paint_path(head, color);
        }
    }
}

/// A square box `size` across with the mark painted in it at `frame`,
/// turned `spin` degrees. The mark fits the box's smaller side.
fn mark_box(
    size: Pixels,
    spin: f32,
    frame: f32,
    color: Hsla,
    style: &StyleRefinement,
) -> isonomic_ui::Div {
    let mut el = div().flex_none().size(size).child(
        canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, _, window, _| {
                paint(
                    bounds.center(),
                    bounds.size.width.min(bounds.size.height),
                    spin,
                    frame,
                    color,
                    window,
                )
            },
        )
        .size_full(),
    );
    el.style().refine(style);
    el
}

/// The Isonomic mark, still, or at one frame of its intro.
///
/// It is drawn in the theme's foreground, so it follows the light and dark
/// appearances; [`IsonomicMark::color`] sets another ink. The mark fills a
/// square [`IsonomicMark::size`] across. While the people swing in during
/// the intro they reach outside that square.
///
/// For the intro playing on its own, use [`IsonomicMarkIntro`]. To time the
/// intro yourself, for instance to hold a first screen until it ends or to
/// skip it, show this with [`IsonomicMark::frame`] or
/// [`IsonomicMark::progress`] and drive the value from [`intro_duration`].
#[derive(IntoElement)]
pub struct IsonomicMark {
    style: StyleRefinement,
    size: Pixels,
    color: Option<Hsla>,
    frame: f32,
    rotation: f32,
}

impl IsonomicMark {
    /// The still mark, 32px across.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            size: px(32.),
            color: None,
            frame: LAST_FRAME,
            rotation: 0.,
        }
    }

    /// How wide the still mark is.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// The mark's ink. The default is the theme's foreground.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Shows the intro at `frame`, from 0 to [`LAST_FRAME`]. The last
    /// frame is the still mark.
    pub fn frame(mut self, frame: f32) -> Self {
        self.frame = frame.clamp(0., LAST_FRAME);
        self
    }

    /// Turns the whole mark `degrees` clockwise, for instance while it moves
    /// from the middle of a first screen into a corner.
    pub fn rotation(mut self, degrees: f32) -> Self {
        self.rotation = degrees;
        self
    }

    /// Shows the intro `progress` of the way through, from 0 to 1.
    pub fn progress(self, progress: f32) -> Self {
        self.frame(progress.clamp(0., 1.) * LAST_FRAME)
    }
}

impl Default for IsonomicMark {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for IsonomicMark {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for IsonomicMark {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().foreground);
        mark_box(self.size, self.rotation, self.frame, color, &self.style)
    }
}

/// The mark playing its intro once, then resting as the still mark.
///
/// It plays once each time it is mounted, over [`intro_duration`]; give it
/// a new id to play it again while it stays on screen. Under reduced motion it shows the still mark at
/// once. To read or set the intro's progress, drive an [`IsonomicMark`]
/// instead.
#[derive(IntoElement)]
pub struct IsonomicMarkIntro {
    id: ElementId,
    mark: IsonomicMark,
}

impl IsonomicMarkIntro {
    /// The intro, 32px across once still.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            mark: IsonomicMark::new(),
        }
    }

    /// How wide the still mark is.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.mark = self.mark.size(size);
        self
    }

    /// The mark's ink. The default is the theme's foreground.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.mark = self.mark.color(color);
        self
    }

    /// Turns the whole mark `degrees` clockwise.
    pub fn rotation(mut self, degrees: f32) -> Self {
        self.mark = self.mark.rotation(degrees);
        self
    }
}

impl Styled for IsonomicMarkIntro {
    fn style(&mut self) -> &mut StyleRefinement {
        self.mark.style()
    }
}

impl RenderOnce for IsonomicMarkIntro {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let IsonomicMark {
            style,
            size,
            color,
            rotation,
            ..
        } = self.mark;
        let color = color.unwrap_or(cx.theme().foreground);
        if cx.reduce_motion() {
            return mark_box(size, rotation, LAST_FRAME, color, &style).into_any_element();
        }
        let mut host = div().flex_none().size(size);
        host.style().refine(&style);
        host.with_animation(
            self.id,
            Animation::new(intro_duration()),
            move |this, delta| {
                this.child(mark_box(
                    size,
                    rotation,
                    delta * LAST_FRAME,
                    color,
                    &StyleRefinement::default(),
                ))
            },
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn it_runs_a_second_and_a_half_and_holds_the_last_frame() {
        assert_eq!(intro_duration(), Duration::from_millis(1500));
        assert!(close(frame_at(Duration::from_millis(500)), 30.));
        assert_eq!(frame_at(Duration::from_secs(9)), LAST_FRAME);
    }

    #[test]
    fn each_person_starts_unseen_up_and_turned_back() {
        for index in 0..4 {
            let start = STAGGER * index as f32;
            let first = pose(index, start);
            assert_eq!(first.opacity, 0.);
            assert!(close(first.rotation, 90. * index as f32 - 80.));
            assert!(close(first.lift, -84.));
            assert_eq!(pose(index, start - 1.).opacity.max(0.), 0.);
            assert!(close(pose(index, start + FADE).opacity, 1.));
        }
    }

    #[test]
    fn it_ends_on_the_still_mark() {
        for index in 0..4 {
            let last = pose(index, LAST_FRAME);
            assert_eq!(last.opacity, 1.);
            assert!(close(last.rotation, 90. * index as f32));
            assert!(close(last.lift, 0.));
        }
        assert!(close(pull(LAST_FRAME), 1.));
    }

    #[test]
    fn the_last_person_lands_before_the_end() {
        let landed = STAGGER * 3. + SWING;
        assert!(landed < LAST_FRAME);
        assert!(close(pose(3, landed).lift, 0.));
    }

    #[test]
    fn the_mark_pulls_in_then_settles() {
        assert!(close(pull(0.), 1.));
        assert!(close(pull(54.), 1.));
        assert!(close(pull(67.68), 448.393 / 482.143));
        assert!(close(pull(81.), 489.375 / 482.143));
        assert!(pull(60.) < 1. && pull(75.) > pull(67.68));
    }

    #[test]
    fn progress_maps_onto_the_intro_and_stays_inside_it() {
        assert!(close(IsonomicMark::new().progress(0.5).frame, 45.));
        assert_eq!(IsonomicMark::new().progress(2.).frame, LAST_FRAME);
        assert_eq!(IsonomicMark::new().frame(-3.).frame, 0.);
        assert_eq!(IsonomicMark::new().frame, LAST_FRAME, "still by default");
    }
}
