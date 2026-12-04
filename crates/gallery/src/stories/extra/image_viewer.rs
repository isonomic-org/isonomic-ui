// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the image viewer.

use std::sync::Arc;

use crate::Story;
use isonomic_ui::component::{
    ActiveTheme as _,
    button::Button,
    image_grid::{ImageGrid, ImageGridItem},
    v_flex,
};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, Image, ImageFormat, ImageSource, IntoElement,
    ParentElement as _, Render, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use isonomic_ui_extra::image_viewer::{ImageViewer, ViewerImage};

/// Receipts attached to an expense claim, opened full size to read them.
pub struct ImageViewerStory {
    open: Option<usize>,
}

impl ImageViewerStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { open: None })
    }
}

impl Story for ImageViewerStory {
    fn title() -> &'static str {
        "Image viewer"
    }

    fn description() -> &'static str {
        "One image over the whole window, zoomed and dragged to look closer, stepping through a set with the arrows."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

/// A receipt drawn as a small picture, so the story needs no files.
fn receipt(title: &str, lines: &[(&str, &str)], total: &str) -> ImageSource {
    let mut rows = String::new();
    for (i, (item, amount)) in lines.iter().enumerate() {
        let y = 120 + i * 28;
        rows.push_str(&format!(
            r##"<text x="24" y="{y}" font-size="16" fill="#333">{item}</text><text x="296" y="{y}" font-size="16" fill="#333" text-anchor="end">{amount}</text>"##
        ));
    }
    let total_y = 140 + lines.len() * 28;
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="320" height="420" viewBox="0 0 320 420"><rect width="320" height="420" fill="#fbfaf6"/><rect x="0" y="0" width="320" height="64" fill="#2f5d8a"/><text x="24" y="40" font-size="22" fill="#fff" font-family="sans-serif">{title}</text><g font-family="monospace">{rows}<line x1="24" y1="{line}" x2="296" y2="{line}" stroke="#999" stroke-dasharray="4 3"/><text x="24" y="{total_y}" font-size="18" fill="#111">Total</text><text x="296" y="{total_y}" font-size="18" fill="#111" text-anchor="end">{total}</text></g><text x="160" y="390" font-size="12" fill="#888" text-anchor="middle" font-family="sans-serif">Thank you</text></svg>"##,
        line = total_y - 22,
    );
    Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes())).into()
}

fn images() -> Vec<ViewerImage> {
    vec![
        ViewerImage::new(
            receipt("City Taxi", &[("Fare", "12.00"), ("Tip", "2.00")], "14.00"),
            "Taxi receipt, 14 euros",
        ),
        ViewerImage::new(
            receipt(
                "Harbour Hotel",
                &[
                    ("Room, 2 nights", "238.00"),
                    ("Breakfast", "36.00"),
                    ("City tax", "6.00"),
                ],
                "280.00",
            ),
            "Hotel invoice, two nights",
        ),
        ViewerImage::new(
            receipt(
                "Corner Bistro",
                &[
                    ("Soup x3", "21.00"),
                    ("Mains x3", "54.00"),
                    ("Water", "4.50"),
                ],
                "79.50",
            ),
            "Lunch receipt, 3 people",
        ),
    ]
}

impl Render for ImageViewerStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let (tiles, open, close, step) = (cx.entity(), cx.entity(), cx.entity(), cx.entity());
        let grid = ImageGrid::new("receipts")
            .items(
                images()
                    .into_iter()
                    .map(|i| ImageGridItem::image(i.source, i.alt)),
            )
            .columns(3)
            .ratio(320. / 420.)
            .on_click(move |ix, _, cx| {
                tiles.update(cx, |this, cx| {
                    this.open = Some(*ix);
                    cx.notify();
                })
            });
        v_flex()
            .relative()
            .gap_3()
            .min_h(px(420.))
            .child(div().text_xs().text_color(quiet).child(
                "Open a receipt. Plus, minus or the wheel zoom; drag to pan; Escape closes.",
            ))
            .child(div().w(px(420.)).child(grid))
            .child(
                Button::new("open-viewer")
                    .outline()
                    .label("Open the first receipt")
                    .on_click(move |_, _, cx| {
                        open.update(cx, |this, cx| {
                            this.open = Some(0);
                            cx.notify();
                        })
                    }),
            )
            .when_some(self.open, |this, ix| {
                this.child(
                    ImageViewer::new("receipt-viewer", images(), ix)
                        .on_close(move |_, cx| {
                            close.update(cx, |this, cx| {
                                this.open = None;
                                cx.notify();
                            })
                        })
                        .on_index_change(move |ix, _, cx| {
                            step.update(cx, |this, cx| {
                                this.open = Some(ix);
                                cx.notify();
                            })
                        }),
                )
            })
    }
}
