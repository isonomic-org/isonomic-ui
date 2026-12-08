# Reference recorder

Records the outputs of pinned, permissively licensed implementations for
the fixture sets under `fixtures/reference/`, which `crates/replay` plays
back against the library in `cargo test`. Only outputs are recorded; the
inputs are ours, and no source or test suite is copied. The implementations
are listed in `THIRD_PARTY_NOTICES.md`.

The recorder is never part of `cargo test` or of the required checks.

## Running

With the Node.js version in `.node-version`:

```sh
cd tools/reference-recorder
npm ci
npm run record   # writes every set
npm run check    # fails on any difference from the committed sets
```

Recording checks its pins first (Node.js, Unicode and ICU versions, time
zone, default locale) and stops if one differs. It reads no clock, opens no
network connection and seeds its generator from the set, so recording again
with the same pins gives the same bytes.

## A set

Each set is a module under `sets/` that exports its `area`, its generator
`seed`, the `offsetUnit` of its cases, the `implementation` it records, the
checklist rows that cannot apply (`notApplicable`), the groups it leaves out
and why (`dropped`), and `cases()`. The recorder writes the set's
`cases.jsonl` and `manifest.toml`; `known-diffs.toml` is written by hand.

## Rules

1. A change of any pin is its own pull request: record again, read the
   whole diff, and follow or declare each changed answer.
2. `cases.jsonl` is never edited by hand.
3. A mismatch is fixed in the code or declared in `known-diffs.toml`, with
   the rule it follows, and the pull request says which.
4. A bug found in a covered area adds an input tagged `regression:<issue>`.
5. At each minor release, run `npm run check`.
6. A group of cases more than 15 % of which would be known differences is
   left out of its binding (`dropped`), not listed case by case.
