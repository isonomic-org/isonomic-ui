# Component QA in CI

`.github/workflows/component-qa.yml` runs the QA checks (C1 to C12) for
every story and the parity checks for every story that has a spec in
`qa/parity/specs/`. It runs nightly, by hand, and on pull requests for the
components they change.

| File | What it does |
| --- | --- |
| `machines.json` | The cloud Mac runners by their labels, one entry per Mac generation. When the repository variable `QA_RUNNERS` is unset, only the entries marked `"registered": true` run (none yet). |
| `runners.py` | Prints the machine list for the plan, and `check` fails if a QA workflow would use GitHub's macOS machines or a listed machine is not self-hosted. |
| `plan.py` | Picks the stories: the ones a pull request changed, one shard of all of them, or the ones with a parity spec. |
| `run.sh` | Builds the QA gallery and runs one shard: the QA checks, then the parity checks at each scale in `QA_SCALES`. The same on Linux and macOS. |
| `reference.sh` | Sets up, serves and afterwards deletes the private reference harness. |
| `store.sh` | Copies a job's output to the private results bucket. |
| `bucket-lifecycle.json` | The bucket rule that deletes runs after 90 days. |
| `store-role-trust.json`, `store-role-policy.json` | The role the workflow assumes to write results: this repository's jobs only, write only, `runs/` only. |

## Set-up

Nothing here holds a key. Everything below is a repository setting or
belongs to the cloud account.

1. **Results bucket.** Create `isonomic-ui-parity`, private, with public
   access blocked, and apply `bucket-lifecycle.json`.
2. **Write role.** Add the CI identity provider for
   `token.actions.githubusercontent.com` (audience `sts.amazonaws.com`) to the
   account, create a role with `store-role-trust.json` (put in the account
   number; it accepts both the plain and the ID-based subject formats of
   the CI identity token) and `store-role-policy.json`, and set its ARN as the repository
   variable `QA_STORE_ROLE`. Set `QA_STORE_REGION` if the bucket is not in
   `us-east-1`. The CI machines' own instance role can instead carry the same
   policy; then `QA_STORE_ROLE` can stay unset for jobs on them.
3. **Machines.** Register each cloud Mac as a self-hosted runner for this
   repository with the labels in `machines.json`, then mark its entry
   `"registered": true`. With `QA_RUNNERS` unset the workflow targets only
   the registered entries (none, until one is marked), because a job for a
   machine that is not registered waits in the queue. `QA_RUNNERS`, when set,
   replaces the list; `[]` runs no self-hosted machine:

   ```json
   [
     {"name": "mac1-intel", "os": "macos", "scales": "1 2",
      "labels": ["self-hosted", "macOS", "X64", "isonomic-parity", "mac1"]},
     {"name": "mac2-m2pro", "os": "macos", "scales": "1 2",
      "labels": ["self-hosted", "macOS", "ARM64", "isonomic-parity", "mac2-m2pro"]}
   ]
   ```

   The first entry is the one pull requests use. Linux runs on GitHub's
   Linux machines in ten shards on every run, and Windows on GitHub's
   Windows machines on the nightly and manual runs, both free for a public
   repository. No QA job runs on GitHub's macOS machines.
4. **Reference harness.** Put the harness in the private research repository
   under `ui-parity-harness/`, with an executable `setup.sh` and
   `serve.sh <port>` (see `reference.sh`). Add a read-only token for that
   repository as the secret `PARITY_REF_TOKEN`. The variable `PARITY_REF_BRANCH`
   picks a branch other than `main`. Without both, parity checks
   are skipped and the QA checks still run. A token that cannot read the
   repository (a 403 on checkout) is treated the same way: the checkout step
   is allowed to fail and parity is skipped.

## What each machine needs

- **macOS:** everything in the "macOS" section of `qa/README.md` (with
  `pyobjc-framework-Cocoa` for the cursor probe), plus
  `rustup`, Node and the cloud command line (for `store.sh`). Auto-login, with
  Accessibility and Screen Recording granted to the runner process.
- **Windows:** Visual Studio Build Tools (C++ workload, Windows SDK), `rustup`
  with the MSVC toolchain, Git for Windows (the steps run in its bash), Python
  3.12 as `python` with `uiautomation`, `comtypes`, `numpy`, `pillow`, `pyyaml`
  and `playwright` (plus its Chromium), Node, `ffmpeg`, Tesseract and the cloud
  command line. The runner must run in a logged-on desktop session, not as a
  service, with display scaling at 100% and no screen lock.
- **Linux (self-hosted):** the packages the workflow's Linux job installs
  (Xvfb included: the job starts its own virtual display),
  `rustup`, Node, Python 3 with `playwright`, and the cloud command line.

## Machines to cover

Every Mac generation offered as a CI host: Intel (`mac1`), M1 (`mac2`), M1
Ultra (`mac2-m1ultra`), M2 (`mac2-m2`), M2 Pro (`mac2-m2pro`), M4 (`mac-m4`)
and M4 Pro (`mac-m4pro`); Linux on x86-64 and on ARM64, one Linux machine
with a GPU so rendering is not only the software path, and Windows on x86-64.
Until a Windows machine is listed, GitHub's Windows machines run the nightly
and manual runs. On Windows the driver captures the window's client area,
drives input through the gallery's own commands, reads the tree through UI
Automation (`runner/probe/uia_probe.py`) and records motion with the desktop
capture device.

## What results look like

Each job writes `runs/<date>/<run>-<attempt>/<machine>/` in the bucket:
`qa/` (per-story results, screenshots, contact sheets, `status.md`) and
`parity-1x/`, `parity-2x/` (side-by-side report pages). The report job adds
`index.md`, the status tables of every machine together, and `coverage.md`,
every component and data grid piece with each check's and each C12 facet's
verdict on every machine (`qa/report/coverage.py --results`), shows both in
the run's summary and keeps the coverage as the `qa-coverage` artifact. Our own screenshots are also a run artifact for 7 days; parity
output stays in the bucket only, because it holds reference screenshots.
