# isonomic-ui

Shared GPUI component library and design system for Isonomic apps. See
[README.md](README.md) for the layout and how to build, and
[docs/design-language.md](docs/design-language.md) for the design.

## Standing rules

- This repository is public: everything pushed is visible to anyone. It holds the library, its tests and the documents a user of the library needs, and nothing else. Never commit secrets, keys, tokens or working notes. `crates/ui/tests/public_tree.rs` lists the documents `docs/` may hold and fails on anything else.
- Describe a change by what it does in the library. In code, comments, commits, branches, issues and pull requests, never name a third-party product or company, another AI system, or an older product name, and never say how the work was planned, assigned or reviewed.
- That rule covers attribution too: no assistant or tool attribution lines, session links or "generated with" lines in commit messages or pull request descriptions.
- This repository is licensed GPL-3.0-or-later: keep LICENSE at the root unmodified, keep `license = "GPL-3.0-or-later"` in every Cargo.toml, and start every new source file with `Copyright 2026 Anud Inc.` and `SPDX-License-Identifier: GPL-3.0-or-later`. The code under `vendor/` keeps its upstream Apache-2.0 licence and headers: do not change them. Never remove an existing copyright or licence notice.
- Commit as Omar Qadmiri <omar@isonomic.com>; check `git config user.email` first.
- Branch from main and open a pull request. Only collaborators can open pull requests. Required checks: "rust / fmt, clippy, test (ubuntu-latest)" and "rust / file sizes and names". macOS runs after merge; do not trigger extra macOS runs.
