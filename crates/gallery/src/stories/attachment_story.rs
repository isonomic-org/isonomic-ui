// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, WindowExt as _,
    attachment::{
        Attachment, AttachmentActions, AttachmentContent, AttachmentDescription, AttachmentGroup,
        AttachmentMedia, AttachmentStatus, AttachmentTitle,
    },
    button::{Button, ButtonVariants as _},
    h_flex,
    shimmer::ShimmerStyle,
    v_flex,
};
use isonomic_ui::{
    App, AppContext as _, Axis, Context, Entity, FocusHandle, Focusable, IntoElement,
    ParentElement as _, Render, Styled as _, Window, rems,
};

use crate::{Story, section};

pub struct AttachmentStory {
    focus_handle: FocusHandle,
}

impl AttachmentStory {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }
}

impl Story for AttachmentStory {
    fn title() -> &'static str {
        "Attachment"
    }

    fn description() -> &'static str {
        "Files and media added to a message, while they upload and once they are in."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Focusable for AttachmentStory {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for AttachmentStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        const PREVIEW: &str = "https://raw.githubusercontent.com/isonomic-org/isonomic-ui-kit/main/crates/assets/assets/icons/data-vis-1.svg";
        let image_tile = |id: &'static str, status: AttachmentStatus| {
            Attachment::new()
                .id(id)
                .axis(Axis::Vertical)
                .status(status)
                .on_remove(|_, _, _| {})
                .media(AttachmentMedia::new().src(PREVIEW))
        };
        let file_chip = |id: &'static str,
                         status: AttachmentStatus,
                         name: &'static str,
                         description: &'static str| {
            Attachment::new()
                .id(id)
                .status(status)
                .on_remove(|_, _, _| {})
                .media(AttachmentMedia::new().child(Icon::new(IconName::FileText)))
                .content(
                    AttachmentContent::new()
                        .title(AttachmentTitle::new(name))
                        .description(AttachmentDescription::new(description)),
                )
        };

        // A file chip built only from a name, a byte count and a state: the
        // glyph, the type and the size line all come from the helpers.
        let typed_chip =
            |id: &'static str, name: &'static str, bytes: u64, status: AttachmentStatus| {
                Attachment::new()
                    .id(id)
                    .label(name)
                    .status(status)
                    .on_remove(|_, _, _| {})
                    .media(AttachmentMedia::file(name))
                    .content(
                        AttachmentContent::new()
                            .title(AttachmentTitle::new(name))
                            .description(AttachmentDescription::file(name, bytes)),
                    )
            };

        v_flex()
            .gap_4()
            .child(
                section("Type and size")
                    .description(
                        "The glyph, the type and the size come from the file name and its byte \
                         count. Each card is announced with its name and state in words, the \
                         percentage while it uploads.",
                    )
                    .max_w(rems(42.5))
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap_3()
                            .child(typed_chip(
                                "typed-pdf",
                                "site-survey.pdf",
                                2_516_582,
                                AttachmentStatus::Complete,
                            ))
                            .child(
                                typed_chip(
                                    "typed-zip",
                                    "drone-photos.zip",
                                    48_234_496,
                                    AttachmentStatus::Uploading,
                                )
                                .progress(28.),
                            )
                            .child(
                                typed_chip(
                                    "typed-drawer",
                                    "crew-hours.xlsx",
                                    86_016,
                                    AttachmentStatus::Failed,
                                )
                                .tooltip("Connection dropped · Retry to send")
                                .on_retry(|_, window, cx| {
                                    window.push_notification("Retrying crew-hours.xlsx…", cx);
                                }),
                            )
                            .child(typed_chip(
                                "typed-audio",
                                "standup.m4a",
                                3_250_585,
                                AttachmentStatus::Processing,
                            ))
                            .child(typed_chip(
                                "typed-code",
                                "pump_schedule.rs",
                                4_300,
                                AttachmentStatus::Pending,
                            ))
                            .child(
                                typed_chip(
                                    "typed-image",
                                    "north-wall.png",
                                    812_000,
                                    AttachmentStatus::Complete,
                                )
                                .on_click(|_, window, cx| {
                                    window.push_notification("Opening north-wall.png…", cx);
                                }),
                            ),
                    ),
            )
            .child(
                section("Composer")
                    .description(
                        "Image tiles and file chips in a scrolling row, with the built-in remove, \
                         retry, progress and tooltip controls. Hover a card for its remove control.",
                    )
                    .max_w(rems(42.5))
                    .child(
                        AttachmentGroup::new("attachment-story-composer")
                            .with_edge_fade(cx.theme().background)
                            .child(image_tile("composer-image", AttachmentStatus::Complete))
                            .child(
                                image_tile("composer-image-uploading", AttachmentStatus::Uploading)
                                    .progress(62.),
                            )
                            .child(
                                image_tile("composer-image-failed", AttachmentStatus::Failed)
                                    .tooltip("Network error · Click to retry")
                                    .on_retry(|_, window, cx| {
                                        window.push_notification("Retrying photo.png…", cx);
                                    }),
                            )
                            .child(
                                image_tile("composer-image-rejected", AttachmentStatus::Failed)
                                    .tooltip("Image exceeds 20 MB limit · Remove to send"),
                            )
                            .child(file_chip(
                                "composer-file",
                                AttachmentStatus::Complete,
                                "Q3 statement.pdf",
                                "PDF · 1.2 MB",
                            ))
                            .child(
                                file_chip(
                                    "composer-file-uploading",
                                    AttachmentStatus::Uploading,
                                    "Q3 statement.pdf",
                                    "Uploading",
                                )
                                .progress(62.),
                            )
                            .child(
                                file_chip(
                                    "composer-file-failed",
                                    AttachmentStatus::Failed,
                                    "Q3 statement.pdf",
                                    "Upload failed",
                                )
                                .tooltip("Network error · Click to retry")
                                .on_retry(|_, window, cx| {
                                    window.push_notification("Retrying Q3 statement.pdf…", cx);
                                }),
                            )
                            .child(
                                file_chip(
                                    "composer-file-rejected",
                                    AttachmentStatus::Failed,
                                    "accessibility-review-and-keyboard-navigation-findings.xlsx",
                                    "Exceeds 20 MB limit",
                                )
                                .tooltip("Max file size is 20 MB · Remove to send"),
                            ),
                    ),
            )
            .child(
                section("Lifecycle")
                    .description(
                        "The states the composer row does not show: pending, an upload without a \
                         known percentage, processing with a custom shimmer, and a completed file.",
                    )
                    .max_w(rems(42.5))
                    .v_flex()
                    .gap_3()
                    .child(file_chip(
                        "lifecycle-pending",
                        AttachmentStatus::Pending,
                        "meeting-notes.pdf",
                        "Ready to upload",
                    ))
                    .child(file_chip(
                        "lifecycle-uploading",
                        AttachmentStatus::Uploading,
                        "design-assets.zip",
                        "Uploading",
                    ))
                    .child(
                        Attachment::new()
                            .id("lifecycle-processing")
                            .status(AttachmentStatus::Processing)
                            .media(AttachmentMedia::new().child(Icon::new(IconName::FileText)))
                            .content(
                                AttachmentContent::new()
                                    .title(
                                        AttachmentTitle::new("transcript.pdf").with_shimmer_style(
                                            ShimmerStyle::new()
                                                .highlight_color(cx.theme().primary)
                                                .spread(0.45)
                                                .reverse(true),
                                        ),
                                    )
                                    .description(AttachmentDescription::new("Processing document")),
                            ),
                    )
                    .child(
                        Attachment::new()
                            .id("lifecycle-complete")
                            .media(
                                AttachmentMedia::new()
                                    .text_color(cx.theme().success)
                                    .child(Icon::new(IconName::CircleCheck)),
                            )
                            .content(
                                AttachmentContent::new()
                                    .title(AttachmentTitle::new("published-report.pdf"))
                                    .description(AttachmentDescription::new("Uploaded · 1.8 MB")),
                            ),
                    ),
            )
            .child(
                section("Preview card")
                    .description(
                        "A vertical card puts the preview above the metadata; actions sit over its \
                         upper trailing corner and stay clickable above the whole-card click.",
                    )
                    .max_w(rems(42.5))
                    .child(
                        Attachment::new()
                            .id("preview-card")
                            .axis(Axis::Vertical)
                            .on_click(|_, window, cx| {
                                window.push_notification("Opening sdk-preview.svg…", cx);
                            })
                            .media(AttachmentMedia::new().src(PREVIEW))
                            .content(
                                AttachmentContent::new()
                                    .title(AttachmentTitle::new("sdk-preview.svg"))
                                    .description(AttachmentDescription::new("SVG · 1280 × 720")),
                            )
                            .actions(
                                AttachmentActions::new().child(
                                    Button::new("preview-card-open")
                                        .ghost()
                                        .xsmall()
                                        .label("Open")
                                        .on_click(|_, window, cx| {
                                            window.push_notification("Opened sdk-preview.svg", cx);
                                        }),
                                ),
                            ),
                    ),
            )
            .child(
                section("Sizes")
                    .description("One geometry scale per named size: card, media box and type move together.")
                    .max_w(rems(42.5))
                    .v_flex()
                    .gap_3()
                    .child(
                        file_chip("size-large", AttachmentStatus::Complete, "large.pdf", "Large · PDF · 3.1 MB")
                            .large(),
                    )
                    .child(file_chip(
                        "size-medium",
                        AttachmentStatus::Complete,
                        "medium.pdf",
                        "Medium · PDF · 2.4 MB",
                    ))
                    .child(
                        file_chip("size-small", AttachmentStatus::Complete, "small.csv", "Small · CSV · 840 KB")
                            .small(),
                    )
                    .child(
                        file_chip("size-xsmall", AttachmentStatus::Complete, "xsmall.txt", "XSmall · TXT · 4 KB")
                            .xsmall(),
                    ),
            )
            .child(
                section("Custom style")
                    .description(
                        "Every public part takes style refinements, and an overlay is painted above \
                         the preview and any status scrim.",
                    )
                    .max_w(rems(42.5))
                    .v_flex()
                    .gap_3()
                    .child(
                        Attachment::new()
                            .w_full()
                            .rounded(cx.theme().radius)
                            .bg(cx.theme().accent)
                            .border_color(cx.theme().accent.opacity(0.5))
                            .media(
                                AttachmentMedia::new()
                                    .rounded(cx.theme().radius)
                                    .bg(cx.theme().primary.opacity(0.12))
                                    .text_color(cx.theme().primary)
                                    .child(Icon::new(IconName::FileText)),
                            )
                            .content(
                                AttachmentContent::new()
                                    .title(
                                        AttachmentTitle::new("custom-theme.json")
                                            .text_color(cx.theme().primary),
                                    )
                                    .description(AttachmentDescription::new("JSON · 16 KB")),
                            ),
                    )
                    .child(
                        Attachment::new()
                            .axis(Axis::Vertical)
                            .media(
                                AttachmentMedia::new().src(PREVIEW).overlay(
                                    Icon::new(IconName::Play).text_color(cx.theme().foreground),
                                ),
                            ),
                    ),
            )
    }
}
