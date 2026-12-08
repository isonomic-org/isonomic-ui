// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

use isonomic_ui::component::{
    ActiveTheme as _, IconName,
    button::Button,
    dock::PanelControl,
    h_flex,
    label::Label,
    list::ListItem,
    tree::{TreeItem, TreeState, tree},
    v_flex,
};
use rand::seq::SliceRandom as _;

use crate::{Story, section};

actions!(story, [Rename, OpenFile, Delete]);

const CONTEXT: &str = "TreeStory";
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("enter", Rename, Some(CONTEXT))]);
}

pub struct TreeStory {
    tree_state: Entity<TreeState>,
    items: Vec<TreeItem>,
}

/// A folder in the sample tree: `path` is its id, the last part its label.
fn folder(path: &str, children: impl IntoIterator<Item = TreeItem>) -> TreeItem {
    TreeItem::new(path.to_string(), label_of(path)).children(children)
}

/// A file in the sample tree.
fn file(path: &str) -> TreeItem {
    TreeItem::new(path.to_string(), label_of(path))
}

fn label_of(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

/// The files the demo shows: a made-up project, built into the app. The story
/// never lists a real folder, so opening the Playground reads nothing from the
/// disk of the machine it runs on.
fn sample_file_items() -> Vec<TreeItem> {
    vec![
        folder(
            "acme-app/crates",
            [
                folder(
                    "acme-app/crates/core",
                    [
                        folder(
                            "acme-app/crates/core/src",
                            [
                                file("acme-app/crates/core/src/lib.rs"),
                                file("acme-app/crates/core/src/model.rs"),
                                file("acme-app/crates/core/src/store.rs"),
                            ],
                        ),
                        file("acme-app/crates/core/Cargo.toml"),
                    ],
                )
                .expanded(true),
                folder(
                    "acme-app/crates/app",
                    [
                        folder(
                            "acme-app/crates/app/src",
                            [
                                file("acme-app/crates/app/src/main.rs"),
                                file("acme-app/crates/app/src/window.rs"),
                                file("acme-app/crates/app/src/sidebar.rs"),
                            ],
                        ),
                        file("acme-app/crates/app/Cargo.toml"),
                    ],
                ),
            ],
        )
        .expanded(true),
        folder(
            "acme-app/docs",
            [
                file("acme-app/docs/getting-started.md"),
                file("acme-app/docs/architecture.md"),
            ],
        ),
        folder(
            "acme-app/assets",
            [
                folder(
                    "acme-app/assets/icons",
                    [
                        file("acme-app/assets/icons/app.svg"),
                        file("acme-app/assets/icons/folder.svg"),
                    ],
                ),
                file("acme-app/assets/logo.png"),
            ],
        ),
        file("acme-app/.gitignore"),
        file("acme-app/Cargo.toml"),
        file("acme-app/LICENSE"),
        file("acme-app/README.md"),
    ]
}

impl TreeStory {
    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }

    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = sample_file_items();
        let tree_state = cx.new(|cx| {
            let mut state = TreeState::new(cx);
            state.set_items(items.clone(), cx);
            state
        });

        Self { tree_state, items }
    }

    fn on_action_rename(
        &mut self,
        _: &Rename,
        _: &mut Window,
        cx: &mut isonomic_ui::Context<Self>,
    ) {
        if let Some(entry) = self.tree_state.read(cx).selected_entry() {
            let item = entry.item();
            println!("Renaming item: {} ({})", item.label, item.id);
        }
    }

    fn on_action_open(
        &mut self,
        _: &OpenFile,
        _: &mut Window,
        cx: &mut isonomic_ui::Context<Self>,
    ) {
        if let Some(entry) = self.tree_state.read(cx).selected_entry() {
            let item = entry.item();
            println!("Opening item: {} ({})", item.label, item.id);
        }
    }

    fn on_action_delete(
        &mut self,
        _: &Delete,
        _: &mut Window,
        cx: &mut isonomic_ui::Context<Self>,
    ) {
        if let Some(entry) = self.tree_state.read(cx).selected_entry() {
            let item = entry.item();
            println!("Deleting item: {} ({})", item.label, item.id);
        }
    }
}

impl Story for TreeStory {
    fn title() -> &'static str {
        "Tree"
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }

    fn zoomable() -> Option<PanelControl> {
        None
    }
}

impl Render for TreeStory {
    fn render(
        &mut self,
        _: &mut isonomic_ui::Window,
        cx: &mut isonomic_ui::Context<Self>,
    ) -> impl isonomic_ui::IntoElement {
        let view = cx.entity();
        v_flex()
            .w_full()
            .gap_3()
            .id("tree-story")
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::on_action_rename))
            .on_action(cx.listener(Self::on_action_open))
            .on_action(cx.listener(Self::on_action_delete))
            .child(
                h_flex().gap_3().child(
                    Button::new("select-item")
                        .outline()
                        .label("Select Item")
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(random_item) = this.items.choose(&mut rand::thread_rng()) {
                                this.tree_state.update(cx, |state, cx| {
                                    state.set_selected_item(Some(random_item), cx);
                                });
                            }
                        })),
                ),
            )
            .child(
                section("File tree")
                    .sub_title("Press `enter` to rename. Right-click for context menu.")
                    .w(px(480.))
                    .child(
                        v_flex()
                            .w_full()
                            .gap_4()
                            .child(
                                tree(
                                    &self.tree_state,
                                    move |ix, entry, _selected, _window, cx| {
                                        view.update(cx, |_, cx| {
                                            let item = entry.item();
                                            let icon = if !entry.is_folder() {
                                                IconName::File
                                            } else if entry.is_expanded() {
                                                IconName::FolderOpen
                                            } else {
                                                IconName::Folder
                                            };

                                            ListItem::new(ix)
                                                .w_full()
                                                .rounded(cx.theme().radius)
                                                .px_3()
                                                .pl(px(16.) * entry.depth() + px(12.))
                                                .child(
                                                    h_flex()
                                                        .gap_2()
                                                        .child(icon)
                                                        .child(item.label.clone()),
                                                )
                                                .on_click(cx.listener({
                                                    let item = item.clone();
                                                    move |_, _, _window, _| {
                                                        println!(
                                                            "Clicked on item: {} ({})",
                                                            item.label, item.id
                                                        );
                                                    }
                                                }))
                                        })
                                    },
                                )
                                .context_menu(|_ix, entry, menu, _window, _cx| {
                                    let is_folder = entry.is_folder();
                                    menu.when(!is_folder, |m| m.menu("Open", Box::new(OpenFile)))
                                        .menu("Rename", Box::new(Rename))
                                        .separator()
                                        .menu("Delete", Box::new(Delete))
                                })
                                .p_1()
                                .border_1()
                                .border_color(cx.theme().border)
                                .rounded(cx.theme().radius)
                                .h(px(540.)),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .justify_between()
                                    .gap_3()
                                    .children(
                                        self.tree_state
                                            .read(cx)
                                            .selected_index()
                                            .map(|ix| format!("Selected Index: {}", ix)),
                                    )
                                    .children(self.tree_state.read(cx).selected_item().map(
                                        |item| Label::new("Selected:").secondary(item.id.clone()),
                                    )),
                            ),
                    ),
            )
    }
}
