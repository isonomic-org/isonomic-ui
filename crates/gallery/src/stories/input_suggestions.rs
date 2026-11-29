// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A field that suggests cities as the person types, built from `ListInput`.
//!
//! The delegate filters a fixed table on each search and, when an item is
//! picked, puts its name in the field. The field keeps whatever was typed
//! until then.

use isonomic_ui::component::{
    ActiveTheme as _, IndexPath, h_flex,
    input::{Input, InputState, ListInput},
    list::{ListDelegate, ListItem, ListState},
    v_flex,
};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Task, Window, div,
};

const CITIES: &[(&str, &str)] = &[
    ("Amsterdam", "Netherlands"),
    ("Athens", "Greece"),
    ("Auckland", "New Zealand"),
    ("Barcelona", "Spain"),
    ("Berlin", "Germany"),
    ("Bogotá", "Colombia"),
    ("Cairo", "Egypt"),
    ("Cape Town", "South Africa"),
    ("Copenhagen", "Denmark"),
    ("Dublin", "Ireland"),
    ("Helsinki", "Finland"),
    ("Kyoto", "Japan"),
    ("Lagos", "Nigeria"),
    ("Lima", "Peru"),
    ("Lisbon", "Portugal"),
    ("Marrakesh", "Morocco"),
    ("Montreal", "Canada"),
    ("Nairobi", "Kenya"),
    ("Oslo", "Norway"),
    ("Porto", "Portugal"),
    ("Prague", "Czechia"),
    ("Reykjavík", "Iceland"),
    ("Seoul", "South Korea"),
    ("Tunis", "Tunisia"),
    ("Valparaíso", "Chile"),
    ("Vienna", "Austria"),
];

/// The cities whose name or country contains `query`, names starting with
/// it first.
pub fn matching(query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut found: Vec<(bool, usize)> = CITIES
        .iter()
        .enumerate()
        .filter_map(|(ix, (city, country))| {
            let city = city.to_lowercase();
            let starts = city.starts_with(&query);
            (starts || city.contains(&query) || country.to_lowercase().contains(&query))
                .then_some((!starts, ix))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, ix)| ix).collect()
}

pub struct Cities {
    field: Entity<InputState>,
    shown: Vec<usize>,
    selected: Option<usize>,
}

impl ListDelegate for Cities {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.shown = matching(query);
        self.selected = None;
        cx.notify();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.shown.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let (city, country) = CITIES[*self.shown.get(ix.row)?];
        Some(
            ListItem::new(ix).child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .gap_2()
                    .child(city)
                    .child(div().text_color(cx.theme().muted_foreground).child(country)),
            ),
        )
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix.map(|ix| ix.row);
    }

    fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let Some(&city) = self.selected.and_then(|row| self.shown.get(row)) else {
            return;
        };
        self.field.update(cx, |field, cx| {
            field.set_value(CITIES[city].0, window, cx);
        });
    }
}

pub struct SuggestionsExample {
    field: Entity<InputState>,
    list: Entity<ListState<Cities>>,
}

impl SuggestionsExample {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let field = cx.new(|cx| InputState::new(window, cx).placeholder("Search for a city"));
            let list = cx.new(|cx| {
                ListState::new(
                    Cities {
                        field: field.clone(),
                        shown: Vec::new(),
                        selected: None,
                    },
                    window,
                    cx,
                )
            });
            cx.observe(&field, |_, _, cx| cx.notify()).detach();
            Self { field, list }
        })
    }
}

impl Render for SuggestionsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let value = self.field.read(cx).value().to_string();
        v_flex()
            .gap_2()
            .child(ListInput::new(
                "city-suggestions",
                Input::new(&self.field).cleanable(true),
                &self.field,
                &self.list,
            ))
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(if value.is_empty() {
                        "Nothing typed yet.".to_string()
                    } else {
                        format!("Field: {value}")
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_start_with_the_query_come_first() {
        let names: Vec<&str> = matching("po").iter().map(|&ix| CITIES[ix].0).collect();
        assert_eq!(names, vec!["Porto", "Lisbon"]);
        assert!(matching("zzz").is_empty());
    }
}
