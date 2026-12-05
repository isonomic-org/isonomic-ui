<!-- Copyright 2026 Anud Inc. SPDX-License-Identifier: GPL-3.0-or-later -->
# Component research: architecture

This folder holds the research sweep for every Isonomic UI component: what
each one does, what it is compared with, and how it is tested. It would
normally live in the private research repository under `ui/components/`.
This copy is in the public repository instead (see `../README.md`), so it
names no other product; the named originals belong only to the private
repository.

| File | What it holds |
| --- | --- |
| `features.tsv` | One row per component: interactions, states, keyboard path, motion, edge cases, the cursor audit and the QA plan. |
| `references.md` | The reference original of each component, by harness name and kind. |
| `architecture.md` | This page: how the library is built, and how the inventory and the QA fit it. |
| `../gen_features.py`, `../category_overrides.tsv` | Writes `features.tsv` and `references.md` from the sources; `--check` reports drift. |
| `../ui-parity-harness/` | The public shell of the reference harness that `component-qa.yml` serves. |

## How the library is layered

| Layer | Crate | Role in the sweep |
| --- | --- | --- |
| Headless behaviour | `isonomic-ui-base` (`crates/base`) | Focus, keyboard models, overlays, pressable cursors, motion and reduced motion. Most keyboard paths of the base components live here. |
| Styled components | `isonomic-ui-component` (`crates/component`) | The 94 `base-*` rows. Each story in `crates/gallery/src/stories/*_story.rs` shows one. |
| Assistant components | `isonomic-ui-extra` (`crates/extra`) | The 199 extra rows, one file per component, one story per file in `stories/extra/`. |
| Gallery and QA gallery | `crates/gallery`, `qa/gallery` | Host the stories; `qa-gallery --list` gives the slugs the QA uses. |

The slugs match `qa/runner/driver/qa_driver.py`: `base-` plus the story's
title for the gallery's own stories, the file name for extra stories.
Screens (`stories/screens/`) are compositions and get no row.

## Counts

293 components: 94 styled base components and 199 extra components.

| Category | Components |
| --- | ---: |
| Inputs and forms | 53 |
| Agents and orchestration | 34 |
| Conversation and messages | 30 |
| Navigation and layout | 29 |
| Overlays and feedback | 24 |
| Data display and collections | 22 |
| Tools, approvals and safety | 18 |
| Observability and evaluation | 18 |
| Charts and data visualisation | 17 |
| Settings, usage and billing | 16 |
| Foundations | 12 |
| Planning and progress | 10 |
| Decoration and motion | 8 |
| Gallery pages | 2 |

At the time of the sweep: 47 components have a QA script, 12 a parity spec,
80 a mapped reference and 213 a proposed one.

## What each column means

- **interactions**: what the sources respond to: click, double click, right
  click, drag, hover, scroll, text entry, file drop, resize, copy.
- **states**: rest, hover, pressed and focus-visible for every row, plus the
  states the sources name (disabled, loading, error, empty, selected,
  checked, expanded, read-only, invalid, streaming, done, cancelled,
  indeterminate).
- **keyboard**: the key bindings in the sources, plus Tab, Shift+Tab, Enter
  and Space for anything focusable and pressable.
- **motion**: animations, timers, hover fades, easing, reduced-motion
  handling and pulses found in the sources.
- **edge_cases**: the stress cases for the category (C7).
- **cursor_hover_pressed**: the audit below.
- **qa_plan**: the checks C1 to C11 from `qa/README.md` for this component,
  the cursor check, and the next parity step.

The columns are read from the code, so they say what the code handles, not
what it should. A behaviour that is missing from a row is a candidate gap:
confirm it on screen before filing it.

## Cursor, hover and pressed

The rule is in `docs/design-language.md` ("Cursor"): anything that can be
pressed shows the pointing hand while it can be pressed, and answers both the
hover and the press; disabled shows the arrow and no wash. The
`cursor_rule` test checks press handlers in the sources and keeps a baseline
of known exceptions. The sweep adds a per-component view:

- 28 components set a pointing hand but have no pressed style in their
  sources (most use `look::tracked_hover`, which fades in on hover only), or
  press handlers with no cursor. These are marked `GAP` in the column.
- 4 chart components react to hover with no visible highlight found in the
  source: verify on screen.
- 19 components have nothing to press and must keep the arrow.

Every QA plan for a pressable component adds a cursor step: hover each
target, read the cursor, and screenshot the hover and the held press next to
the rest state.

## How a component moves through the QA

1. The row exists here with its plan.
2. A script in `qa/scripts/<slug>.yaml` covers C4 to C6 step by step from
   the row's interactions, states and keyboard path.
3. The reference is added to the harness and to `qa/parity/references.yaml`,
   and `qa/parity/scaffold.py` drafts `qa/parity/specs/<slug>.yaml`.
4. `component-qa.yml` runs it nightly on every CI machine, and on pull
   requests that change the component.

## The reference harness

`qa/parity/parity.py` loads `PARITY_REF_URL/?c=<name>&theme=<theme>`, with
`v=<variant>` and `autoplay=0` when the spec asks, waits for
`window.__ready`, and reads the reference from `#stage > *`. The public shell
in `../ui-parity-harness/` implements that page and the `setup.sh` and
`serve.sh` that `qa/ci/reference.sh` runs. The references themselves, built
from the originals' public source, are added in the private repository; until
then `setup.sh` fails and parity is skipped, never faked.
