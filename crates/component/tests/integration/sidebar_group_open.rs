// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

use gpui::{
    Context, IntoElement, Modifiers, Render, Styled, TestAppContext, Window, div, prelude::*, px,
};
use isonomic_ui_component::sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem};

/// Keeps a sidebar group's open state and records each press of its label.
struct Owner {
    open: bool,
    requests: Vec<bool>,
}

impl Render for Owner {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Sidebar::new("sidebar").child(
                SidebarGroup::new("Section")
                    .open(self.open)
                    .on_toggle(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        this.requests.push(*open);
                        cx.notify();
                    }))
                    .child(SidebarMenu::new().child(SidebarMenuItem::new("Item"))),
            ),
        )
    }
}

#[gpui::test]
fn a_held_group_asks_its_owner_to_fold_and_to_open(cx: &mut TestAppContext) {
    cx.update(isonomic_ui_component::init);
    let (owner, visual) = cx.add_window_view(|_, _| Owner {
        open: true,
        requests: vec![],
    });
    // The label is the first row of the content, under its 12 px padding.
    let label = gpui::point(px(40.), px(28.));
    for _ in 0..2 {
        visual.update(|window, cx| window.draw(cx).clear(cx));
        visual.simulate_click(label, Modifiers::default());
        visual.run_until_parked();
    }
    owner.read_with(visual, |owner, _| {
        assert_eq!(owner.requests, vec![false, true]);
        assert!(owner.open);
    });
}
