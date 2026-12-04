// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the cascading picker.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px,
};
use isonomic_ui_extra::cascading_picker::{CascadeOption, CascadingPicker};

/// Picking the office a new hire works from, and an expense category.
pub struct CascadingPickerStory {
    office: Vec<SharedString>,
    category: Vec<SharedString>,
}

impl CascadingPickerStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            office: vec!["eu".into(), "de".into(), "ber".into()],
            category: Vec::new(),
        })
    }
}

impl Story for CascadingPickerStory {
    fn title() -> &'static str {
        "Cascading picker"
    }

    fn description() -> &'static str {
        "A field that chooses through nested levels, such as region, country and city, one column per level."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

fn offices() -> Vec<CascadeOption> {
    vec![
        CascadeOption::new("eu", "Europe").children(vec![
            CascadeOption::new("de", "Germany").children(vec![
                CascadeOption::new("ber", "Berlin"),
                CascadeOption::new("muc", "Munich"),
            ]),
            CascadeOption::new("fr", "France").children(vec![
                CascadeOption::new("par", "Paris"),
                CascadeOption::new("lyo", "Lyon").disabled(true),
            ]),
            CascadeOption::new("ie", "Ireland").children(vec![CascadeOption::new("dub", "Dublin")]),
        ]),
        CascadeOption::new("na", "North America").children(vec![
            CascadeOption::new("us", "United States").children(vec![
                CascadeOption::new("nyc", "New York"),
                CascadeOption::new("aus", "Austin"),
            ]),
            CascadeOption::new("ca", "Canada").children(vec![CascadeOption::new("tor", "Toronto")]),
        ]),
        CascadeOption::new("remote", "Remote"),
    ]
}

fn categories() -> Vec<CascadeOption> {
    vec![
        CascadeOption::new("travel", "Travel").children(vec![
            CascadeOption::new("air", "Air fare"),
            CascadeOption::new("hotel", "Hotel"),
            CascadeOption::new("ground", "Ground transport"),
        ]),
        CascadeOption::new("office", "Office").children(vec![
            CascadeOption::new("supplies", "Supplies"),
            CascadeOption::new("software", "Software"),
        ]),
        CascadeOption::new("meals", "Meals"),
    ]
}

impl Render for CascadingPickerStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let (a, b) = (cx.entity(), cx.entity());
        let row = |label: &'static str, field| {
            h_flex()
                .gap_3()
                .child(div().w(px(120.)).text_sm().child(label))
                .child(field)
        };
        v_flex()
            .gap_3()
            .child(div().text_xs().text_color(quiet).child(
                "Press a field, then pick with the pointer or the arrow keys. Enter picks a leaf.",
            ))
            .child(row(
                "Office",
                CascadingPicker::new("office", offices(), self.office.clone())
                    .label("Office")
                    .on_change(move |path, _, cx| {
                        a.update(cx, |this, cx| {
                            this.office = path;
                            cx.notify();
                        })
                    }),
            ))
            .child(row(
                "Category",
                CascadingPicker::new("category", categories(), self.category.clone())
                    .label("Expense category")
                    .placeholder("Choose a category")
                    .on_change(move |path, _, cx| {
                        b.update(cx, |this, cx| {
                            this.category = path;
                            cx.notify();
                        })
                    }),
            ))
            .child(row(
                "Cost centre",
                CascadingPicker::new(
                    "locked",
                    categories(),
                    vec!["office".into(), "software".into()],
                )
                .label("Cost centre")
                .disabled(true),
            ))
    }
}
