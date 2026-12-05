<!-- Copyright 2026 Anud Inc. SPDX-License-Identifier: GPL-3.0-or-later -->
# Parity reference harness (public shell)

`component-qa.yml` checks out `ui-parity-harness/` from the private research
repository and runs it through `qa/ci/reference.sh`. This folder is the part
of that harness that names nothing: the page contract, the scripts the
workflow calls, and a coverage check. Copy it to the research repository as
`ui-parity-harness/` and add the private part there.

| File | What it does |
| --- | --- |
| `setup.sh` | Installs the dependencies. Exits non-zero, so parity is skipped, when the private part is absent. |
| `serve.sh <port>` | Serves the page on `127.0.0.1:<port>` until killed. |
| `index.html`, `src/main.js` | The page: `/?c=<name>&theme=<light/dark>[&v=<variant>][&autoplay=0]` mounts one reference in `#stage` and sets `window.__ready`. |
| `coverage.py` | Lists the references `qa/parity/references.yaml` and the research inventory ask for that `src/refs/` does not hold. |

## Private part (research repository only)

- `package.json` and its lock file: a module dev server, its config, and
  the originals' packages pinned to exact versions. Its `serve` script takes
  `--host`, `--port` and `--strictPort`.
- `src/refs/index.js`, exporting `refs`: harness name to a function that
  imports that reference's module.
- `src/refs/<name>/index.js` (or `.jsx`, `.ts`, `.tsx`) for every harness
  name in `qa/research/ui/components/references.md`, exporting
  `mount(stage, { theme, variant, autoplay })`. Each one renders the original
  from its public source, at its documented defaults, with the same content
  as our gallery story, and holds any scripted sequence while `autoplay` is
  false.
- `sources.md`: for each harness name, the product, package, version and
  licence of the original. Names of other products stay in that repository.

## Rules for a reference

- Render the original, never a copy drawn to look like ours. A missing
  reference must stay missing: `main.js` then never sets `__ready`, so the
  run fails instead of passing against an empty page.
- Fonts: load the same family the original documents and wait for
  `document.fonts.ready` (done by `main.js`).
- Themes: honour `theme`. If the original has one theme only, say so in
  `sources.md`, and the parity spec compares that theme only.
- Every pressable part keeps the original's cursor, hover and pressed styles,
  so the parity report can compare ours with them state by state.
