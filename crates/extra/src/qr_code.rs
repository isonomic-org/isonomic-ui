// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! QR code: a square code a phone camera reads, for sharing a link, pairing a device or a sign-in code.
//!
//! [`encode`] builds the code itself, following the QR model 2 standard:
//! numeric, alphanumeric or byte mode chosen from the text, the smallest
//! version (1 to 40) that holds it at the chosen error correction level,
//! Reed-Solomon error correction, and the mask with the lowest penalty.
//! [`QrCode`] draws it with its four-module quiet zone, dark on light in
//! both themes, since many readers cannot read a light-on-dark code.
//!
//! A screen reader hears the code's label, "QR code" by default, and the
//! text it holds. With [`QrCode::on_click`] the code becomes pressable, for
//! "copy the link" or "show larger".

use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::{PressTintExt as _, TextRole as _};
use isonomic_ui::{
    App, Bounds, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, size, white,
};

mod codewords;
mod matrix;
#[cfg(test)]
mod tests;

pub use codewords::*;
pub use matrix::*;

const QUIET_ZONE: usize = 4;

/// The last matrix built, with the text and level it was built from.
#[derive(Default)]
struct Encoded {
    key: Option<(SharedString, EcLevel)>,
    matrix: Option<Rc<QrMatrix>>,
}

impl Encoded {
    fn get(&mut self, text: &SharedString, level: EcLevel) -> Option<Rc<QrMatrix>> {
        if self.key.as_ref() != Some(&(text.clone(), level)) {
            self.matrix = encode(text, level).ok().map(Rc::new);
            self.key = Some((text.clone(), level));
        }
        self.matrix.clone()
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A drawn QR code.
#[derive(IntoElement)]
pub struct QrCode {
    id: ElementId,
    text: SharedString,
    level: EcLevel,
    side: Pixels,
    label: SharedString,
    on_click: Option<ClickHandler>,
}

impl QrCode {
    /// A code holding `text`, such as a link.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            level: EcLevel::Medium,
            side: px(160.),
            label: "QR code".into(),
            on_click: None,
        }
    }

    /// The error correction level. Defaults to [`EcLevel::Medium`].
    pub fn level(mut self, level: EcLevel) -> Self {
        self.level = level;
        self
    }

    /// The side of the code, quiet zone included. Defaults to 160 px.
    pub fn side(mut self, side: impl Into<Pixels>) -> Self {
        self.side = side.into();
        self
    }

    /// What the code is for, read before its text, such as "Pairing code".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Make the code pressable, to copy its text or show it larger.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for QrCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Encoding tries eight masks over up to 177 by 177 modules, so the
        // matrix is kept between frames and built again only when the text
        // or the level changes.
        let cache = window.use_keyed_state(
            ElementId::NamedChild(self.id.clone().into(), "matrix".into()),
            cx,
            |_, _| Encoded::default(),
        );
        let matrix = cache.update(cx, |c, _| c.get(&self.text, self.level));
        let failed = matrix.is_none();
        let spoken = match &matrix {
            Some(_) => format!("{}: {}", self.label, self.text),
            None => format!("{}: too long to show", self.label),
        };
        // A code is always dark on light: many readers cannot read it inverted.
        let ink: Hsla = isonomic_ui::black();
        let paper = white();
        let side = self.side;
        let drawing = canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, _, window, _| {
                let Some(matrix) = &matrix else { return };
                let modules = matrix.size() + QUIET_ZONE * 2;
                let unit = f32::from(bounds.size.width.min(bounds.size.height)) / modules as f32;
                for y in 0..matrix.size() {
                    for (x, len) in matrix.dark_runs(y) {
                        let origin = point(
                            bounds.origin.x + px((x + QUIET_ZONE) as f32 * unit),
                            bounds.origin.y + px((y + QUIET_ZONE) as f32 * unit),
                        );
                        // A hair of overlap so neighbouring rows do not leave seams.
                        let extent = size(px(len as f32 * unit + 0.25), px(unit + 0.25));
                        window.paint_quad(fill(Bounds::new(origin, extent), ink));
                    }
                }
            },
        )
        .size_full();
        let pressable = self.on_click.is_some();
        div()
            .id(self.id)
            .test_support()
            .role(if pressable { Role::Button } else { Role::Image })
            .aria_label(spoken)
            .size(side)
            .flex_none()
            .rounded(px(6.))
            .overflow_hidden()
            .bg(paper)
            .child(drawing)
            .when(failed, |this| {
                this.flex()
                    .items_center()
                    .justify_center()
                    .p_2()
                    .text_caption()
                    .text_center()
                    .text_color(ink)
                    .child("Too long for a QR code")
            })
            .when_some(self.on_click, |this, handler| {
                this.pressable(true)
                    .press_tint_on(paper, cx)
                    .on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
