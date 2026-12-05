<!-- Copyright 2026 Anud Inc. SPDX-License-Identifier: GPL-3.0-or-later -->
# Research sweep (public copy)

The component research sweep, kept here because this checkout could not
push to the private research repository. It is meant to move there:

| Here | In the research repository |
| --- | --- |
| `ui/components/` | `ui/components/` |
| `ui-parity-harness/` | `ui-parity-harness/`, which `component-qa.yml` checks out |

Because this repository is public, nothing here names another product. The
named originals, and the packages the harness builds them from, go only into
the research repository.

Regenerate after changing a component, a story, a QA script or a spec:

```sh
python3 -I qa/research/gen_features.py          # rewrite the inventory
python3 -I qa/research/gen_features.py --check  # fail if it is out of date
```

Start with `ui/components/architecture.md`.
