// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Image viewer: one image over the whole window, zoomed and dragged to look closer, stepping through a set with the arrows.
//!
//! Render it as the last child of the window's root while it is open; it
//! covers the window with a dim backdrop and takes keyboard focus. The
//! image opens fitted to the window. Plus and minus, the toolbar buttons or
//! the scroll wheel zoom in and out, up to eight times, towards the
//! pointer; 0 or the percentage button fits it again. Zoomed in, the image
//! shows the open hand and is dragged to pan, and the arrow keys pan it;
//! fitted, Left and Right step through the set. Escape or the close button
//! closes it.

use std::cell::Cell;
use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
};
use isonomic_ui::{
    App, Bounds, ElementId, FocusHandle, ImageSource, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit,
    ParentElement as _, Pixels, Point, RenderOnce, Role, ScrollEvent, SharedString, Size,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _, TestSupportExt as _, Window,
    black, canvas, div, img, prelude::FluentBuilder as _, px, relative, white,
};

/// One image in the viewer.
#[derive(Clone)]
pub struct ViewerImage {
    /// Where the image comes from.
    pub source: ImageSource,
    /// What the image shows, for screen readers and the caption.
    pub alt: SharedString,
}

impl ViewerImage {
    /// An image with its description.
    pub fn new(source: impl Into<ImageSource>, alt: impl Into<SharedString>) -> Self {
        Self {
            source: source.into(),
            alt: alt.into(),
        }
    }
}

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

struct ViewerState {
    focus: FocusHandle,
    focused_once: bool,
    shown: Option<usize>,
    view: ZoomPan,
    drag: Option<Point<Pixels>>,
    viewport: Rc<Cell<Bounds<Pixels>>>,
}

impl ViewerState {
    fn size(&self) -> (f32, f32) {
        let s: Size<Pixels> = self.viewport.get().size;
        (f32::from(s.width), f32::from(s.height))
    }

    /// The pointer's position from the viewport's centre.
    fn from_centre(&self, position: Point<Pixels>) -> (f32, f32) {
        let b = self.viewport.get();
        let c = b.center();
        (f32::from(position.x - c.x), f32::from(position.y - c.y))
    }
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// An image over the whole window, with zoom and pan.
#[derive(IntoElement)]
pub struct ImageViewer {
    id: ElementId,
    images: Vec<ViewerImage>,
    index: usize,
    on_close: Option<CloseHandler>,
    on_index: Option<IndexHandler>,
}

impl ImageViewer {
    /// Show `images[index]`.
    pub fn new(id: impl Into<ElementId>, images: Vec<ViewerImage>, index: usize) -> Self {
        let index = index.min(images.len().saturating_sub(1));
        Self {
            id: id.into(),
            images,
            index,
            on_close: None,
            on_index: None,
        }
    }

    /// Run when the viewer is closed; stop rendering it then.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Run with the index of the image to show next.
    pub fn on_index_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_index = Some(Rc::new(handler));
        self
    }

    fn part(&self, part: &str) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), part.into())
    }
}

impl RenderOnce for ImageViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.part("state"), cx, |_, cx| ViewerState {
            focus: cx.focus_handle(),
            focused_once: false,
            shown: None,
            view: ZoomPan::default(),
            drag: None,
            viewport: Rc::new(Cell::new(Bounds::default())),
        });
        // A new image opens fitted; the viewer takes focus once, when it opens.
        let index = self.index;
        let (focus, take_focus) = state.update(cx, |s, _| {
            if s.shown != Some(index) {
                s.shown = Some(index);
                s.view = ZoomPan::default();
                s.drag = None;
            }
            let take = !s.focused_once;
            s.focused_once = true;
            (s.focus.clone(), take)
        });
        if take_focus {
            window.focus(&focus, cx);
        }
        let view = state.read(cx).view;
        let dragging = state.read(cx).drag.is_some();
        let viewport = state.read(cx).viewport.clone();
        let count = self.images.len();
        let current = self.images.get(index).cloned();
        let theme = cx.theme();
        let radius = theme.radius;

        let step = {
            let on_index = self.on_index.clone();
            move |delta: isize, window: &mut Window, cx: &mut App| {
                let next = index as isize + delta;
                if (0..count as isize).contains(&next)
                    && let Some(on_index) = &on_index
                {
                    on_index(next as usize, window, cx);
                }
            }
        };
        let zoom_button =
            |part: &str, icon: IconName, label: &'static str, factor: f32, enabled: bool| {
                let state = state.clone();
                Button::new(self.part(part))
                    .icon(icon)
                    .ghost()
                    .small()
                    .disabled(!enabled)
                    .accessibility_label(label)
                    .tooltip(label)
                    .on_click(move |_, _, cx| {
                        state.update(cx, |s, cx| {
                            s.view = s.view.zoom_by(factor, (0., 0.), s.size());
                            cx.notify();
                        })
                    })
            };
        let fit = state.clone();
        let close = self.on_close.clone();
        let close_key = self.on_close.clone();
        let (prev, next, keys_step) = (step.clone(), step.clone(), step);
        let position = format!("{} of {}", index + 1, count.max(1));
        let caption = current.as_ref().map(|c| c.alt.clone()).unwrap_or_default();

        let toolbar = h_flex()
            .id(self.part("toolbar"))
            .role(Role::Toolbar)
            .aria_label("Image controls")
            .gap_1()
            .p_1()
            .rounded(radius)
            .bg(black().opacity(0.6))
            .text_color(white())
            .child(
                Button::new(self.part("previous"))
                    .icon(IconName::ChevronLeft)
                    .ghost()
                    .small()
                    .disabled(index == 0)
                    .accessibility_label("Previous image")
                    .tooltip("Previous image")
                    .on_click(move |_, window, cx| prev(-1, window, cx)),
            )
            .child(
                div()
                    .id(self.part("position"))
                    .test_support()
                    .px_2()
                    .text_caption()
                    .aria_label(position.clone())
                    .child(position),
            )
            .child(
                Button::new(self.part("next"))
                    .icon(IconName::ChevronRight)
                    .ghost()
                    .small()
                    .disabled(index + 1 >= count)
                    .accessibility_label("Next image")
                    .tooltip("Next image")
                    .on_click(move |_, window, cx| next(1, window, cx)),
            )
            .child(div().w(px(1.)).h(px(16.)).bg(white().opacity(0.3)))
            .child(zoom_button(
                "zoom-out",
                IconName::Minus,
                "Zoom out",
                1. / ZOOM_STEP,
                !view.is_fitted(),
            ))
            .child(
                Button::new(self.part("fit"))
                    .ghost()
                    .small()
                    .label(view.readout())
                    .accessibility_label(format!("Zoom {}. Fit to window", view.readout()))
                    .tooltip("Fit to window")
                    .on_click(move |_, _, cx| {
                        fit.update(cx, |s, cx| {
                            s.view = ZoomPan::default();
                            cx.notify();
                        })
                    }),
            )
            .child(zoom_button(
                "zoom-in",
                IconName::Plus,
                "Zoom in",
                ZOOM_STEP,
                view.zoom < MAX_ZOOM,
            ))
            .child(div().w(px(1.)).h(px(16.)).bg(white().opacity(0.3)))
            .child(
                Button::new(self.part("close"))
                    .icon(IconName::Close)
                    .ghost()
                    .small()
                    .accessibility_label("Close")
                    .tooltip("Close")
                    .on_click(move |_, window, cx| {
                        if let Some(close) = &close {
                            close(window, cx);
                        }
                    }),
            );

        let (down, moved, up, wheel) = (state.clone(), state.clone(), state.clone(), state.clone());
        let measure = canvas(move |bounds, _, _| viewport.set(bounds), |_, _, _, _| {})
            .absolute()
            .inset_0()
            .size_full();
        let stage = div()
            .id(self.part("stage"))
            .test_support()
            .role(Role::Image)
            .aria_label(caption.clone())
            .relative()
            .flex_1()
            .w_full()
            .overflow_hidden()
            .map(|this| {
                if view.is_fitted() {
                    this.cursor_default()
                } else {
                    this.grabbable(dragging)
                }
            })
            .child(measure)
            .when_some(current, |this, image| {
                this.child(
                    img(image.source)
                        .absolute()
                        .w(relative(view.zoom))
                        .h(relative(view.zoom))
                        .left(relative((1. - view.zoom) / 2.))
                        .top(relative((1. - view.zoom) / 2.))
                        .ml(px(view.x))
                        .mt(px(view.y))
                        .object_fit(ObjectFit::Contain),
                )
            })
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
                down.update(cx, |s, cx| {
                    if !s.view.is_fitted() {
                        s.drag = Some(event.position);
                        cx.notify();
                    }
                })
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                moved.update(cx, |s, cx| {
                    let Some(from) = s.drag else { return };
                    if !event.dragging() {
                        s.drag = None;
                        cx.notify();
                        return;
                    }
                    let delta = event.position - from;
                    s.view = s
                        .view
                        .pan_by(f32::from(delta.x), f32::from(delta.y), s.size());
                    s.drag = Some(event.position);
                    cx.notify();
                })
            })
            .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, _, cx| {
                up.update(cx, |s, cx| {
                    if s.drag.take().is_some() {
                        cx.notify();
                    }
                })
            })
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let dy = f32::from(event.delta.pixel_delta(window.line_height()).y);
                if dy == 0. {
                    return;
                }
                cx.stop_propagation();
                wheel.update(cx, |s, cx| {
                    let factor = if dy > 0. {
                        ZOOM_STEP.sqrt()
                    } else {
                        1. / ZOOM_STEP.sqrt()
                    };
                    let anchor = s.from_centre(event.position);
                    s.view = s.view.zoom_by(factor, anchor, s.size());
                    cx.notify();
                })
            });

        let keys = state.clone();
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Dialog)
            .aria_label(format!("Image viewer: {caption}"))
            .track_focus(&focus)
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .p_4()
            .bg(black().opacity(0.88))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let fitted = keys.read(cx).view.is_fitted();
                const PAN: f32 = 48.;
                let change = |s: &mut ViewerState| -> bool {
                    let size = s.size();
                    s.view = match key {
                        "+" | "=" => s.view.zoom_by(ZOOM_STEP, (0., 0.), size),
                        "-" => s.view.zoom_by(1. / ZOOM_STEP, (0., 0.), size),
                        "0" => ZoomPan::default(),
                        "left" if !fitted => s.view.pan_by(PAN, 0., size),
                        "right" if !fitted => s.view.pan_by(-PAN, 0., size),
                        "up" if !fitted => s.view.pan_by(0., PAN, size),
                        "down" if !fitted => s.view.pan_by(0., -PAN, size),
                        _ => return false,
                    };
                    true
                };
                if keys.update(cx, |s, cx| {
                    let handled = change(s);
                    if handled {
                        cx.notify();
                    }
                    handled
                }) {
                    cx.stop_propagation();
                    return;
                }
                match key {
                    "escape" => {
                        cx.stop_propagation();
                        if let Some(close) = &close_key {
                            close(window, cx);
                        }
                    }
                    "left" => {
                        cx.stop_propagation();
                        keys_step(-1, window, cx);
                    }
                    "right" => {
                        cx.stop_propagation();
                        keys_step(1, window, cx);
                    }
                    _ => {}
                }
            })
            .child(stage)
            .child(
                div()
                    .text_body()
                    .text_color(white().opacity(0.85))
                    .child(caption),
            )
            .child(toolbar)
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
