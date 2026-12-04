// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Back to top: a round button that appears in the corner of a long scrolling page once it has scrolled down, and takes it back to the top.
//!
//! Place it as the last child of a relatively positioned box that holds the
//! scrolling area, and give it the area's [`ScrollHandle`]. It stays hidden
//! until the area has scrolled past a threshold (one screen, 480 px, by
//! default) and is then a Tab stop like any button.

use std::rc::Rc;

use isonomic_ui::component::{IconName, Sizable as _, button::Button};
use isonomic_ui::{
    App, ElementId, IntoElement, ParentElement as _, Pixels, RenderOnce, ScrollHandle, Styled as _,
    Window, div, point, prelude::FluentBuilder as _, px,
};

/// Whether an area scrolled `offset_y` (zero at the top, negative further
/// down, the way a scroll handle reports it) is past `threshold`.
pub fn past_threshold(offset_y: Pixels, threshold: Pixels) -> bool {
    -f32::from(offset_y) > f32::from(threshold)
}

type TopHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A button that scrolls an area back to its top.
#[derive(IntoElement)]
pub struct BackToTop {
    id: ElementId,
    handle: ScrollHandle,
    threshold: Pixels,
    label: Option<&'static str>,
    on_top: Option<TopHandler>,
}

impl BackToTop {
    /// Watch the area scrolled by `handle`.
    pub fn new(id: impl Into<ElementId>, handle: &ScrollHandle) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            threshold: px(480.),
            label: None,
            on_top: None,
        }
    }

    /// Show the button once the area has scrolled this far.
    pub fn threshold(mut self, threshold: impl Into<Pixels>) -> Self {
        self.threshold = threshold.into();
        self
    }

    /// Show this text beside the arrow, such as "Top". Icon only by default.
    pub fn label(mut self, label: &'static str) -> Self {
        self.label = Some(label);
        self
    }

    /// Run after the area has been scrolled to the top, to move focus or
    /// load the newest items.
    pub fn on_top(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_top = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for BackToTop {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let offset = self.handle.offset();
        let shown = past_threshold(offset.y, self.threshold);
        let handle = self.handle.clone();
        let on_top = self.on_top.clone();
        div().absolute().bottom_4().right_4().when(shown, |this| {
            this.child(
                Button::new(self.id.clone())
                    .icon(IconName::ArrowUp)
                    .when_some(self.label, |this, label| this.label(label))
                    .when(self.label.is_none(), |this| this.rounded_full())
                    .outline()
                    .small()
                    .shadow_md()
                    .accessibility_label("Back to top")
                    .tooltip("Back to top")
                    .on_click(move |_, window, cx| {
                        let x = handle.offset().x;
                        handle.set_offset(point(x, px(0.)));
                        window.refresh();
                        if let Some(on_top) = &on_top {
                            on_top(window, cx);
                        }
                    }),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_only_past_the_threshold() {
        assert!(!past_threshold(px(0.), px(480.)));
        assert!(!past_threshold(px(-480.), px(480.)));
        assert!(past_threshold(px(-481.), px(480.)));
        assert!(!past_threshold(px(20.), px(0.)));
    }
}
