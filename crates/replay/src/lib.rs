// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Replays recorded reference outputs against the library's own functions.
//!
//! A fixture set is a folder under `fixtures/reference/` holding
//! `manifest.toml`, `cases.jsonl` and `known-diffs.toml`. Each case names a
//! binding (`fn`), its input and the output recorded for it. The
//! [`replay_fixtures!`] macro turns a set and a table of bindings into tests:
//! one per binding, one that the manifest matches the files, and one that
//! every case is bound.
//!
//! Verdicts: a case that gives the recorded output matches; one listed in
//! `known-diffs.toml` that differs is a known difference. A listed case that
//! matches is stale, and stale cases, mismatches, unbound cases and panics
//! fail. More than [`MAX_KNOWN_SHARE`] of a group's cases under known
//! differences fails too: such a group is dropped from the set by the
//! recorder, not the list grown. A case's group is its `group:<name>` tag;
//! cases without one form the group `all` of their binding. The cases of a
//! dropped group are still recorded, tagged `dropped`: they are only checked
//! to differ more often than that, so a drop no longer needed shows.
//!
//! Nothing here writes a fixture; only the recorder does.

mod value;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
};

use serde::Deserialize;
use sha2::{Digest, Sha256};

pub use serde_json::{Value, json};
pub use value::{Text, same};

/// The largest share of a group's cases that may be known differences. A
/// dropped group must differ in more than this share.
pub const MAX_KNOWN_SHARE: f64 = 0.15;

/// One recorded case.
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub binding: String,
    pub input: Value,
    pub expected: Expected,
    pub tags: Vec<String>,
}

/// What the reference gave for a case.
#[derive(Clone, Debug, PartialEq)]
pub enum Expected {
    /// A value, compared exactly after decoding.
    Ok(Value),
    /// An error, by name only.
    Throws(String),
}

/// What a binding gives for a case: a value in the recorded shape, or the
/// name of an error.
pub type Outcome = Result<Value, String>;

/// A binding from a case's `fn` to the library's function.
pub type Binding<'a> = &'a dyn Fn(&Case) -> Outcome;

impl Case {
    /// Whether the case's group is dropped from its binding: recorded, but
    /// only checked to still differ from the reference often enough.
    pub fn is_dropped(&self) -> bool {
        self.tags.iter().any(|tag| tag == "dropped")
    }

    /// The case's group, from its `group:<name>` tag, or `all`.
    pub fn group(&self) -> &str {
        self.tags
            .iter()
            .find_map(|tag| tag.strip_prefix("group:"))
            .unwrap_or("all")
    }

    /// The input's string field `name`, decoded.
    ///
    /// # Panics
    ///
    /// When the field is missing or not a string; the case file is then
    /// broken.
    pub fn text(&self, name: &str) -> Text {
        Text::decode(&self.input[name])
            .unwrap_or_else(|| panic!("{}: input `{name}` is not a string", self.id))
    }

    /// The input's list-of-strings field `name`, decoded.
    pub fn texts(&self, name: &str) -> Vec<Text> {
        self.input[name]
            .as_array()
            .unwrap_or_else(|| panic!("{}: input `{name}` is not a list", self.id))
            .iter()
            .map(|item| {
                Text::decode(item)
                    .unwrap_or_else(|| panic!("{}: `{name}` holds a non-string", self.id))
            })
            .collect()
    }
}

#[derive(Deserialize)]
struct Manifest {
    schema_version: u32,
    area: String,
    offset_unit: String,
    cases_by_fn: BTreeMap<String, usize>,
    file: Vec<ManifestFile>,
    implementation: Vec<Implementation>,
}

#[derive(Deserialize)]
struct ManifestFile {
    name: String,
    sha256: String,
    cases: usize,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Implementation {
    name: String,
    version: String,
    integrity: String,
    licence: String,
}

#[derive(Deserialize, Default)]
struct KnownDiffs {
    #[serde(default)]
    diff: Vec<KnownDiff>,
}

/// A case where the library differs from the reference on purpose.
#[derive(Deserialize, Clone, Debug)]
pub struct KnownDiff {
    pub id: String,
    pub reason: String,
    pub decided_in: String,
}

/// A fixture set, read from its folder.
pub struct FixtureSet {
    dir: PathBuf,
    pub cases: Vec<Case>,
    pub known: BTreeMap<String, KnownDiff>,
}

impl FixtureSet {
    /// Reads the set in `dir`.
    ///
    /// # Panics
    ///
    /// When a file is missing or malformed.
    pub fn open(dir: impl AsRef<Path>) -> Self {
        let dir = dir.as_ref().to_path_buf();
        let read = |name: &str| {
            fs::read_to_string(dir.join(name))
                .unwrap_or_else(|err| panic!("{}: {err}", dir.join(name).display()))
        };
        let cases = read("cases.jsonl")
            .lines()
            .enumerate()
            .map(|(ix, line)| {
                let at = || format!("cases.jsonl:{}", ix + 1);
                let raw: serde_json::Map<String, Value> =
                    serde_json::from_str(line).unwrap_or_else(|err| panic!("{}: {err}", at()));
                let field = |name: &str| {
                    raw.get(name)
                        .and_then(Value::as_str)
                        .unwrap_or_else(|| panic!("{}: `{name}` is not a string", at()))
                        .to_string()
                };
                let id = field("id");
                // `ok` may hold `null`, so presence is what counts.
                let expected = match (raw.get("ok"), raw.get("throws")) {
                    (Some(ok), None) => Expected::Ok(ok.clone()),
                    (None, Some(Value::String(name))) => Expected::Throws(name.clone()),
                    _ => panic!("{id}: needs exactly one of `ok` and `throws`"),
                };
                let tags = raw
                    .get("tags")
                    .and_then(Value::as_array)
                    .map(|tags| {
                        tags.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                Case {
                    binding: field("fn"),
                    input: raw.get("input").cloned().unwrap_or(Value::Null),
                    expected,
                    tags,
                    id,
                }
            })
            .collect();
        let known: KnownDiffs = toml::from_str(&read("known-diffs.toml"))
            .unwrap_or_else(|err| panic!("known-diffs.toml: {err}"));
        let mut by_id = BTreeMap::new();
        for diff in known.diff {
            assert!(
                !diff.reason.trim().is_empty(),
                "{}: a known difference needs a reason",
                diff.id
            );
            assert!(
                !diff.decided_in.trim().is_empty(),
                "{}: a known difference needs `decided_in`",
                diff.id
            );
            let id = diff.id.clone();
            assert!(
                by_id.insert(id.clone(), diff).is_none(),
                "{id} is listed twice"
            );
        }
        Self {
            dir,
            cases,
            known: by_id,
        }
    }

    /// Checks the manifest against the files: the schema, the area, every
    /// case file's SHA-256 and count, ids sorted and unique, and no known
    /// difference for a case that does not exist.
    pub fn check_manifest(&self, area: &str) {
        let text = fs::read_to_string(self.dir.join("manifest.toml")).expect("manifest.toml");
        let manifest: Manifest =
            toml::from_str(&text).unwrap_or_else(|err| panic!("manifest.toml: {err}"));
        assert_eq!(manifest.schema_version, 1, "manifest schema");
        assert_eq!(manifest.area, area, "manifest area");
        assert!(
            !manifest.implementation.is_empty(),
            "the manifest names an implementation"
        );
        assert!(
            ["utf16", "utf8", "scalar"].contains(&manifest.offset_unit.as_str()),
            "manifest offset_unit: {}",
            manifest.offset_unit
        );
        assert!(
            manifest.file.iter().any(|file| file.name == "cases.jsonl"),
            "the manifest lists cases.jsonl"
        );
        let mut by_fn: BTreeMap<String, usize> = BTreeMap::new();
        for case in &self.cases {
            *by_fn.entry(case.binding.clone()).or_default() += 1;
        }
        assert_eq!(by_fn, manifest.cases_by_fn, "manifest cases_by_fn");
        for file in &manifest.file {
            let bytes = fs::read(self.dir.join(&file.name)).expect("a listed case file");
            let digest: String = Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            assert_eq!(digest, file.sha256, "{}: SHA-256", file.name);
            let lines = bytes.iter().filter(|byte| **byte == b'\n').count();
            assert_eq!(lines, file.cases, "{}: case count", file.name);
        }
        let ids: Vec<&str> = self.cases.iter().map(|case| case.id.as_str()).collect();
        assert!(
            ids.windows(2).all(|pair| pair[0] < pair[1]),
            "case ids are sorted and unique"
        );
        let all: BTreeSet<&str> = ids.iter().copied().collect();
        for id in self.known.keys() {
            assert!(
                all.contains(id.as_str()),
                "known difference {id} names no case"
            );
            let dropped = self
                .cases
                .iter()
                .any(|case| case.id == *id && case.is_dropped());
            assert!(!dropped, "known difference {id} is in a dropped group");
        }
    }

    /// Fails when a case names a binding not in `bound`.
    pub fn check_bound(&self, bound: &[&str]) {
        let unbound: BTreeSet<&str> = self
            .cases
            .iter()
            .map(|case| case.binding.as_str())
            .filter(|binding| !bound.contains(binding))
            .collect();
        assert!(unbound.is_empty(), "unbound: {unbound:?}");
    }

    /// Replays every case of `binding` and fails with a report on any
    /// mismatch, stale known difference or panic, or when known differences
    /// pass [`MAX_KNOWN_SHARE`] of the group.
    pub fn replay(&self, binding: &str, run: Binding) {
        let mut report = Vec::new();
        // Cases and known differences by group; for a dropped group, cases
        // and the ones that differ.
        let mut groups: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        let mut dropped: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for case in self.cases.iter().filter(|case| case.binding == binding) {
            let group = if case.is_dropped() {
                dropped.entry(case.group()).or_default()
            } else {
                groups.entry(case.group()).or_default()
            };
            group.0 += 1;
            let outcome = catch_unwind(AssertUnwindSafe(|| run(case)));
            let matched = match &outcome {
                Err(_) => {
                    report.push(format!("{}: panicked", case.id));
                    continue;
                }
                Ok(got) => match (&case.expected, got) {
                    (Expected::Ok(want), Ok(got)) => same(want, got),
                    (Expected::Throws(want), Err(got)) => want == got,
                    _ => false,
                },
            };
            if case.is_dropped() {
                // Only how often the group differs counts.
                if !matched {
                    group.1 += 1;
                }
                continue;
            }
            match (self.known.get(&case.id), matched) {
                (None, true) => {}
                (Some(_), false) => group.1 += 1,
                (Some(_), true) => report.push(format!(
                    "{}: listed as a known difference but matches; remove it",
                    case.id
                )),
                (None, false) => report.push(format!(
                    "{}: mismatch\n  input: {}\n  want:  {:?}\n  got:   {:?}",
                    case.id,
                    case.input,
                    case.expected,
                    outcome.unwrap()
                )),
            }
        }
        assert!(!groups.is_empty(), "no case binds `{binding}`");
        for (group, (total, known)) in groups {
            if known as f64 / total as f64 > MAX_KNOWN_SHARE {
                report.push(format!(
                    "{binding}/{group}: {known} of {total} cases are known differences, over {:.0} %: drop the group",
                    MAX_KNOWN_SHARE * 100.
                ));
            }
        }
        for (group, (total, differ)) in dropped {
            if differ as f64 / total as f64 <= MAX_KNOWN_SHARE {
                report.push(format!(
                    "{binding}/{group}: dropped, but only {differ} of {total} cases differ: record it again without the drop"
                ));
            }
        }
        assert!(report.is_empty(), "{binding}:\n{}", report.join("\n"));
    }
}

/// Expands to tests that replay a fixture set.
///
/// ```ignore
/// isonomic_ui_replay::replay_fixtures! {
///     set: "fuzzy-match",
///     dir: concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/reference/fuzzy-match"),
///     bindings: {
///         positions => |case| { /* ... */ },
///         order => |case| { /* ... */ },
///     }
/// }
/// ```
#[macro_export]
macro_rules! replay_fixtures {
    (set: $area:literal, dir: $dir:expr, bindings: { $($name:ident => $run:expr),+ $(,)? }) => {
        fn __replay_set() -> $crate::FixtureSet {
            $crate::FixtureSet::open($dir)
        }

        #[test]
        fn manifest_matches_the_files() {
            __replay_set().check_manifest($area);
        }

        #[test]
        fn every_case_is_bound() {
            __replay_set().check_bound(&[$(stringify!($name)),+]);
        }

        $(
            #[test]
            fn $name() {
                let run: &dyn Fn(&$crate::Case) -> $crate::Outcome = &$run;
                __replay_set().replay(stringify!($name), run);
            }
        )+
    };
}
