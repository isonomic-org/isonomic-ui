// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the repo map.

use crate::Story;
use isonomic_ui::component::v_flex;
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
};
use isonomic_ui_extra::repo_map::{RepoAction, RepoAgent, RepoEdit, RepoFile, RepoMap};

/// A made-up token refresh change: one agent editing the session code, one
/// reading the tests, and two writing the same form at once.
pub struct RepoMapStory;

impl RepoMapStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self)
    }
}

impl Story for RepoMapStory {
    fn title() -> &'static str {
        "Repo map"
    }

    fn description() -> &'static str {
        "Where agents work in a codebase: files sized by lines and grouped by folder, tinted by who changed them, with each agent's mark on the file it is in."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

fn files() -> Vec<RepoFile> {
    vec![
        RepoFile::new("src/lib/auth.ts", 420).edits([RepoEdit::new("core", 38, 12)]),
        RepoFile::new("src/lib/session.ts", 310).edits([RepoEdit::new("core", 64, 21)]),
        RepoFile::new("src/lib/tokens.ts", 180).edits([RepoEdit::new("core", 92, 0)]),
        RepoFile::new("src/lib/http.ts", 260),
        RepoFile::new("src/lib/storage.ts", 140),
        RepoFile::new("src/components/LoginForm.tsx", 280)
            .edits([RepoEdit::new("ui", 18, 6), RepoEdit::new("copy", 4, 4)]),
        RepoFile::new("src/components/SessionBanner.tsx", 120).edits([RepoEdit::new("ui", 40, 0)]),
        RepoFile::new("src/components/Avatar.tsx", 90),
        RepoFile::new("src/components/Menu.tsx", 210),
        RepoFile::new("src/pages/settings.tsx", 340),
        RepoFile::new("src/pages/home.tsx", 190),
        RepoFile::new("tests/auth.test.ts", 230).edits([RepoEdit::new("tests", 55, 3)]),
        RepoFile::new("tests/session.test.ts", 160),
        RepoFile::new("docs/auth.md", 110).edits([RepoEdit::new("copy", 12, 2)]),
        RepoFile::new("package.json", 60),
    ]
}

fn agents() -> Vec<RepoAgent> {
    vec![
        RepoAgent::new("core", "Core")
            .at("src/lib/session.ts", RepoAction::Edit)
            .task("Refresh tokens before they expire"),
        RepoAgent::new("tests", "Tests")
            .at("tests/session.test.ts", RepoAction::Read)
            .task("Cover the refresh path"),
        RepoAgent::new("ui", "Interface")
            .at("src/components/LoginForm.tsx", RepoAction::Edit)
            .task("Show a signed-out banner"),
        RepoAgent::new("copy", "Copy")
            .at("src/components/LoginForm.tsx", RepoAction::Edit)
            .task("Reword sign-in errors"),
    ]
}

impl Render for RepoMapStory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_6()
            .child(
                RepoMap::new("repo-live", files(), agents())
                    .title("web-app")
                    .branch("feat/token-refresh"),
            )
            .child(
                RepoMap::new("repo-idle", files(), Vec::<RepoAgent>::new())
                    .title("web-app")
                    .depth(1),
            )
    }
}
