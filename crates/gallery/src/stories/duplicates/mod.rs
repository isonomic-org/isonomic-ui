// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One gallery page per duplicate set of
//! `docs/review/duplicates-for-approval.md`: the members of a row side by
//! side, each under its component name, so they can be compared without
//! going from page to page. Each member is drawn by its own story.
//!
//! The pages add nothing to press: a column's heading is a label, and what
//! can be pressed inside a column belongs to the member's story.

mod sets;

use crate::StoryContainer;
use isonomic_ui::component::{
    ActiveTheme as _, StyledExt as _, dock::PanelControl, h_flex, scroll::ScrollableElement as _,
    tag::Tag, v_flex,
};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::{
    AnyElement, AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};
use isonomic_ui_extra::common::{panel, shell};
pub(crate) use sets::{DuplicateSet, Kind, Member, SETS, Shown, set_for};

/// What every duplicate-set page says under its name.
const DESCRIPTION: &str = "One row of the duplicates list: its members side by side, each under \
     its component name. Nothing is merged or removed, and each member keeps its own page.";

/// The narrowest a member's column gets; a row with more members than fit
/// scrolls sideways.
const COLUMN_MIN_WIDTH: f32 = 400.;

/// The narrowest a member's story is laid out. Stories centre rows of a fixed
/// width, which a narrower column would cut at both ends; below this width
/// the column scrolls sideways instead.
const STORY_MIN_WIDTH: f32 = 600.;

/// Whether `klass` is the story type name of a duplicate-set page.
pub(crate) fn is_page(klass: &str) -> bool {
    set_for(klass).is_some()
}

/// A gallery panel for every duplicate set, in the list's order.
pub(crate) fn panels(window: &mut Window, cx: &mut App) -> Vec<Entity<StoryContainer>> {
    SETS.iter()
        .map(|set| {
            let page: AnyView = DuplicateSetPage::view(set, cx).into();
            cx.new(|cx| {
                let mut container = StoryContainer::new(window, cx).story(page, set.klass);
                container.name = set.title.into();
                let names: Vec<_> = set.members.iter().map(|member| member.name).collect();
                container.description = format!(
                    "Row {} of the duplicates list, side by side: {}. Nothing is merged or \
                     removed, and each member keeps its own page.",
                    set.id,
                    names.join(", ")
                )
                .into();
                // The columns run to the page's edges and scroll on their own.
                container.paddings = px(0.);
                container
            })
        })
        .collect()
}

/// What `StoryState::to_story` needs for the duplicate-set page named `klass`.
#[allow(clippy::type_complexity)]
pub(crate) fn story_for(
    klass: &str,
    _: &mut Window,
    cx: &mut App,
) -> Option<(
    &'static str,
    &'static str,
    bool,
    Option<PanelControl>,
    AnyView,
    fn(AnyView, bool, &mut Window, &mut App),
)> {
    let set = set_for(klass)?;
    Some((
        set.title,
        DESCRIPTION,
        true,
        Some(PanelControl::default()),
        DuplicateSetPage::view(set, cx).into(),
        |_, _, _, _| {},
    ))
}

/// The page of one duplicate set.
pub(crate) struct DuplicateSetPage {
    set: &'static DuplicateSet,
    /// The members' story views, built the first time the page is drawn so
    /// the gallery does not start every member a second time at launch.
    views: Option<Vec<Option<AnyView>>>,
}

impl DuplicateSetPage {
    fn view(set: &'static DuplicateSet, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { set, views: None })
    }

    /// The heading of a member's column: its name, its crate, where its code
    /// is and which story draws it.
    fn heading(member: &Member, cx: &App) -> impl IntoElement {
        let (crate_label, shown) = match (member.crate_kind, member.shown_by) {
            (Kind::Kit, Shown::Story(title, _)) => ("Kit", Some(title())),
            (Kind::Extra, Shown::Story(title, _)) => ("Extra", Some(title())),
            (Kind::Kit, Shown::Sample(_)) => ("Kit", None),
            (Kind::Extra, Shown::Sample(_)) => ("Extra", None),
        };
        let detail: SharedString = match shown {
            Some(title) => format!("{} · story \"{title}\"", member.source).into(),
            None => format!("{} · a sample drawn here", member.source).into(),
        };
        v_flex()
            .flex_shrink_0()
            .gap_1()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().muted)
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_base()
                            .font_semibold()
                            .child(member.name),
                    )
                    .child(Tag::secondary().child(crate_label)),
            )
            .child(
                div()
                    .truncate()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(detail),
            )
    }
}

impl Render for DuplicateSetPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let set = self.set;
        let views = self
            .views
            .get_or_insert_with(|| {
                set.members
                    .iter()
                    .map(|member| match member.shown_by {
                        Shown::Story(_, build) => Some(build(window, cx)),
                        Shown::Sample(_) => None,
                    })
                    .collect()
            })
            .clone();

        let last = set.members.len().saturating_sub(1);
        let columns = set
            .members
            .iter()
            .zip(views)
            .enumerate()
            .map(|(ix, (member, view))| {
                let body: AnyElement = match (view, member.shown_by) {
                    (Some(view), _) => view.into_any_element(),
                    (None, Shown::Sample(sample)) => sample(cx),
                    (None, Shown::Story(..)) => div().into_any_element(),
                };
                v_flex()
                    .h_full()
                    .flex_1()
                    .min_w(px(COLUMN_MIN_WIDTH))
                    .when(ix < last, |this| {
                        this.border_r_1().border_color(cx.theme().border)
                    })
                    .child(Self::heading(member, cx))
                    .child(
                        div().flex_1().min_h_0().child(
                            div()
                                .id(("duplicate-member", ix))
                                .size_full()
                                .overflow_scrollbar()
                                .child(
                                    div()
                                        .size_full()
                                        .min_w(px(STORY_MIN_WIDTH))
                                        .p_4()
                                        .child(body),
                                ),
                        ),
                    )
            })
            .collect::<Vec<_>>();

        div().size_full().child(
            h_flex()
                .id("duplicate-set")
                .size_full()
                .items_start()
                .overflow_x_scroll()
                .children(columns),
        )
    }
}

/// K28's third member: the `shell` and `panel` surfaces of the extra crate's
/// `common` module, which no story shows by themselves.
pub(crate) fn shell_sample(cx: &App) -> AnyElement {
    let quiet = cx.theme().muted_foreground;
    shell(cx)
        .child(
            div()
                .px_3()
                .pt_2()
                .pb_3()
                .text_sm()
                .text_color(quiet)
                .child("shell: the outer frame, with a header in its padding"),
        )
        .child(
            panel(cx)
                .p_4()
                .text_sm()
                .child("panel: the content area inside the shell"),
        )
        .into_any_element()
}
