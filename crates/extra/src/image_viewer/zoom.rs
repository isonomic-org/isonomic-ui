// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The viewer's zoom and pan, kept over the viewport.

/// The smallest zoom: the image fitted to the window.
pub const MIN_ZOOM: f32 = 1.;
/// The largest zoom, eight times the fitted size.
pub const MAX_ZOOM: f32 = 8.;
/// Each zoom step multiplies or divides by this.
pub const ZOOM_STEP: f32 = 1.5;

/// The zoom and the pan of the image, the pan measured in pixels from the
/// viewport's centre to the image's centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoomPan {
    /// 1 is fitted.
    pub zoom: f32,
    /// Horizontal offset in pixels.
    pub x: f32,
    /// Vertical offset in pixels.
    pub y: f32,
}

impl Default for ZoomPan {
    fn default() -> Self {
        Self {
            zoom: MIN_ZOOM,
            x: 0.,
            y: 0.,
        }
    }
}

impl ZoomPan {
    /// Whether the image is fitted, with nothing to pan.
    pub fn is_fitted(&self) -> bool {
        self.zoom <= MIN_ZOOM + f32::EPSILON
    }

    /// Zoom by `factor`, keeping the point `anchor` (from the viewport's
    /// centre) over the same spot of the image, then keep the image over
    /// the viewport of `size`.
    pub fn zoom_by(self, factor: f32, anchor: (f32, f32), size: (f32, f32)) -> Self {
        let zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let scale = zoom / self.zoom;
        Self {
            zoom,
            x: anchor.0 - (anchor.0 - self.x) * scale,
            y: anchor.1 - (anchor.1 - self.y) * scale,
        }
        .clamped(size)
    }

    /// Move the image by `dx`, `dy` pixels, kept over the viewport.
    pub fn pan_by(self, dx: f32, dy: f32, size: (f32, f32)) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
        .clamped(size)
    }

    /// The pan limited so the zoomed image still covers the viewport's
    /// centre line: at most half the extra size either way. A viewport of
    /// unknown size, zero, leaves the pan as it is.
    pub fn clamped(self, size: (f32, f32)) -> Self {
        let limit = |extent: f32| (self.zoom - 1.) * extent / 2.;
        let clamp = |v: f32, extent: f32| {
            if extent <= 0. {
                v
            } else {
                v.clamp(-limit(extent), limit(extent))
            }
        };
        Self {
            zoom: self.zoom,
            x: clamp(self.x, size.0),
            y: clamp(self.y, size.1),
        }
    }

    /// The zoom as the toolbar shows it: "Fit" or a percentage of fitted.
    pub fn readout(&self) -> String {
        if self.is_fitted() {
            "Fit".into()
        } else {
            format!("{}%", (self.zoom * 100.).round() as i32)
        }
    }
}

/// Where a point of the viewport, from its centre, falls on the image, as
/// a fraction of the fitted image from its centre: used to check that a
/// zoom keeps the point under the pointer.
pub fn image_point(view: ZoomPan, anchor: (f32, f32), size: (f32, f32)) -> (f32, f32) {
    (
        (anchor.0 - view.x) / (view.zoom * size.0),
        (anchor.1 - view.y) / (view.zoom * size.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (800., 600.);

    #[test]
    fn zoom_is_kept_between_fitted_and_eight_times() {
        let mut v = ZoomPan::default();
        for _ in 0..10 {
            v = v.zoom_by(ZOOM_STEP, (0., 0.), SIZE);
        }
        assert_eq!(v.zoom, MAX_ZOOM);
        for _ in 0..10 {
            v = v.zoom_by(1. / ZOOM_STEP, (0., 0.), SIZE);
        }
        assert_eq!(v, ZoomPan::default());
    }

    #[test]
    fn zooming_keeps_the_point_under_the_pointer() {
        let anchor = (200., -100.);
        let before = image_point(ZoomPan::default(), anchor, SIZE);
        let after_view = ZoomPan::default().zoom_by(2., anchor, SIZE);
        let after = image_point(after_view, anchor, SIZE);
        assert!((before.0 - after.0).abs() < 1e-4 && (before.1 - after.1).abs() < 1e-4);
    }

    #[test]
    fn panning_stops_at_the_edges() {
        let v = ZoomPan {
            zoom: 2.,
            x: 0.,
            y: 0.,
        };
        assert_eq!(
            v.pan_by(1000., -1000., SIZE),
            ZoomPan {
                zoom: 2.,
                x: 400.,
                y: -300.
            }
        );
        assert_eq!(
            ZoomPan::default().pan_by(50., 50., SIZE),
            ZoomPan::default()
        );
        // Unknown size: nothing to clamp against.
        assert_eq!(v.pan_by(5., 5., (0., 0.)).x, 5.);
    }

    #[test]
    fn the_readout_names_the_zoom() {
        assert_eq!(ZoomPan::default().readout(), "Fit");
        assert_eq!(
            ZoomPan::default()
                .zoom_by(ZOOM_STEP, (0., 0.), SIZE)
                .readout(),
            "150%"
        );
    }
}
