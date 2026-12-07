// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::component::{
    ActiveTheme, IconName, Sizable as _, Size, StyledExt,
    avatar::{Avatar, AvatarGroup},
    dock::PanelControl,
    v_flex,
};
use isonomic_ui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window, px,
};

use crate::{ChangeStorySize, section, story_toolbar};

const AVATARS: [&str; 11] = [
    "https://github.com/identicons/aster.png",
    "https://github.com/identicons/birch.png",
    "https://github.com/identicons/cedar.png",
    "https://github.com/identicons/dune.png",
    "https://github.com/identicons/ember.png",
    "https://github.com/identicons/fern.png",
    "https://github.com/identicons/grove.png",
    "https://github.com/identicons/heath.png",
    "https://github.com/identicons/iris.png",
    "https://github.com/identicons/juniper.png",
    "https://github.com/identicons/kestrel.png",
];

pub struct AvatarStory {
    focus_handle: isonomic_ui::FocusHandle,
    size: Size,
}

impl AvatarStory {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            size: Size::Medium,
        }
    }

    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }
}

impl super::Story for AvatarStory {
    fn title() -> &'static str {
        "Avatar"
    }

    fn description() -> &'static str {
        "Represent a person or organization with an image or fallback."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }

    fn zoomable() -> Option<PanelControl> {
        None
    }
}

impl Focusable for AvatarStory {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for AvatarStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .on_action(cx.listener(|this, action: &ChangeStorySize, _, cx| {
                this.size = action.0;
                cx.notify();
            }))
            .child(story_toolbar(self.size))
            .child(
                section("Image")
                    .description("Use an image when one is available.")
                    .w_128()
                    .child(
                        Avatar::new()
                            .name("Aster Vale")
                            .src(AVATARS[0])
                            .with_size(self.size),
                    )
                    .child(Avatar::new().src(AVATARS[1]).with_size(self.size)),
            )
            .child(
                section("Fallback")
                    .description("Show initials or an icon when no image is available.")
                    .w_128()
                    .child(Avatar::new().name("Aster Vale").with_size(self.size))
                    .child(Avatar::new().with_size(self.size))
                    .child(
                        Avatar::new()
                            .placeholder(IconName::Building2)
                            .with_size(self.size),
                    ),
            )
            .child(
                section("Group")
                    .description("Groups can limit visible avatars and show overflow.")
                    .v_flex()
                    .w_128()
                    .items_center()
                    .gap_5()
                    .child(
                        AvatarGroup::new()
                            .with_size(self.size)
                            .children(AVATARS[..6].iter().map(|src| Avatar::new().src(*src))),
                    )
                    .child(
                        AvatarGroup::new()
                            .with_size(self.size)
                            .limit(5)
                            .ellipsis()
                            .children(AVATARS.iter().map(|src| Avatar::new().src(*src))),
                    ),
            )
            .child(
                section("Custom shape")
                    .description("Set an explicit size and corner radius.")
                    .child(
                        Avatar::new()
                            .src(AVATARS[0])
                            .with_size(px(100.))
                            .rounded(px(20.)),
                    ),
            )
            .child(
                section("Custom style")
                    .description("Add borders and shadows to the image.")
                    .child(
                        Avatar::new()
                            .src(AVATARS[2])
                            .with_size(px(100.))
                            .border_3()
                            .border_color(cx.theme().foreground)
                            .shadow_sm(),
                    ),
            )
    }
}
