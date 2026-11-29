// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cursor rule, checked in the sources.
//!
//! GPUI sets no cursor on its own: an element a person can press shows the
//! arrow unless it asks for something else. So every press handler on a
//! plain element (`div()`, `h_flex()`, `v_flex()` and the like) must sit in a
//! function that also sets a cursor, through `.pressable(enabled)`,
//! `.grabbable(dragging)` or a `cursor*` call. A plain element that shows the
//! pointing hand must also answer the hover or the press, through
//! `.press_tint(cx)` (the shared wash), `.hover`, `.active`, `group_hover`,
//! `on_hover` or a tracked hover.
//!
//! Handlers on library controls (`Button::new(..)`, `Checkbox::new(..)`, ...)
//! are left alone: those controls apply the rule themselves.
//!
//! The check reads text, not types, so it is coarse. Functions that break the
//! rule on purpose (a press that only stops propagation, a background that
//! takes focus, a test view) are listed with their count in
//! `cursor_rule_baseline.txt`. The count can only go down: a new handler
//! without a cursor fails, and so does a fixed one left in the list.
//! `UPDATE_CURSOR_BASELINE=1 cargo test -p isonomic-ui --test cursor_rule`
//! rewrites the list; review what it adds.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const CRATES: &[&str] = &["base", "component", "extra", "gallery", "fps"];
const BASELINE: &str = "tests/cursor_rule_baseline.txt";

/// What a function is missing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Gap {
    Cursor,
    Hover,
}

impl Gap {
    fn name(self) -> &'static str {
        match self {
            Gap::Cursor => "cursor",
            Gap::Hover => "hover",
        }
    }
}

type Found = BTreeMap<(Gap, String), usize>;

#[test]
fn every_press_handler_sets_a_cursor_and_a_hover_state() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = manifest.join("..");
    let mut found = Found::new();
    for name in CRATES {
        let src = crates.join(name).join("src");
        let mut files = Vec::new();
        collect(&src, &mut files);
        files.sort();
        for file in files {
            let text = fs::read_to_string(&file).expect("read a source file");
            let rel = file
                .strip_prefix(&crates)
                .expect("under crates")
                .to_string_lossy()
                .replace('\\', "/");
            scan(&rel, &text, &mut found);
        }
    }

    let path = manifest.join(BASELINE);
    if std::env::var_os("UPDATE_CURSOR_BASELINE").is_some() {
        fs::write(&path, render(&found)).expect("write the baseline");
        return;
    }
    let baseline = parse(&fs::read_to_string(&path).unwrap_or_default());
    let mut problems = Vec::new();
    for (key, count) in &found {
        let allowed = baseline.get(key).copied().unwrap_or(0);
        if *count > allowed {
            problems.push(format!(
                "{} has {count} press handler(s) with no {} state (baseline {allowed}). \
                 Add .pressable(enabled) and a .hover/.active style.",
                key.1,
                key.0.name()
            ));
        }
    }
    for (key, allowed) in &baseline {
        let count = found.get(key).copied().unwrap_or(0);
        if count < *allowed {
            problems.push(format!(
                "{} now has {count} press handler(s) with no {} state, below its baseline of \
                 {allowed}: lower the count in {BASELINE}.",
                key.1,
                key.0.name()
            ));
        }
    }
    assert!(problems.is_empty(), "cursor rule:\n{}", problems.join("\n"));
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" {
                collect(&path, out);
            }
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
            out.push(path);
        }
    }
}

/// The source without line comments and without a trailing test module.
fn clean(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut iter = text.lines().peekable();
    while let Some(line) = iter.next() {
        if line.trim() == "#[cfg(test)]"
            && iter
                .peek()
                .is_some_and(|next| next.trim_start().starts_with("mod "))
        {
            break;
        }
        lines.push(strip_comment(line).to_string());
    }
    lines
}

fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_str = false;
    let mut i = 0;
    while i + 1 < bytes.len() {
        match bytes[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'/' if !in_str && bytes[i + 1] == b'/' => return &line[..i],
            _ => {}
        }
        i += 1;
    }
    line
}

fn is_fn_start(line: &str) -> bool {
    let t = line.trim_start();
    let t = t.strip_prefix("pub(crate) ").unwrap_or(t);
    let t = t.strip_prefix("pub(super) ").unwrap_or(t);
    let t = t.strip_prefix("pub ").unwrap_or(t);
    t.starts_with("fn ")
}

fn fn_name(line: &str) -> String {
    let at = line.find("fn ").map_or(0, |at| at + 3);
    line[at..]
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

fn scan(rel: &str, text: &str, found: &mut Found) {
    let lines = clean(text);
    let src = lines.join("\n");
    let starts: Vec<usize> = std::iter::once(0)
        .chain(src.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    let line_of = |at: usize| starts.partition_point(|&s| s <= at) - 1;
    let mut at = 0;
    while let Some(hit) = next_handler(&src, at) {
        at = hit + 1;
        let root = chain_root(&src, hit);
        if is_component(&root) {
            continue;
        }
        let line = line_of(hit);
        let Some(first) = (0..=line).rev().find(|&l| is_fn_start(&lines[l])) else {
            continue;
        };
        let last = (line + 1..lines.len())
            .find(|&l| is_fn_start(&lines[l]) || lines[l].starts_with('}'))
            .unwrap_or(lines.len());
        let body = lines[first..last].join("\n");
        let key = format!("{rel}::{}", fn_name(&lines[first]));
        let has_cursor = [".pressable(", ".grabbable(", ".cursor", "cursor("]
            .iter()
            .any(|needle| body.contains(needle));
        if !has_cursor {
            *found.entry((Gap::Cursor, key)).or_default() += 1;
            continue;
        }
        // Resize and grab cursors carry their own feedback; a pointing hand
        // promises a press, so the surface must answer the hover too.
        let pointing = [".pressable(", "cursor_pointer", "PointingHand"]
            .iter()
            .any(|needle| body.contains(needle));
        let plain = ["div", "h_flex", "v_flex"].contains(&root.as_str());
        let has_hover = [
            "press_tint",
            ".hover(",
            ".active(",
            "group_hover(",
            "on_hover(",
            "tracked_hover",
            "hovered",
        ]
        .iter()
        .any(|needle| body.contains(needle));
        if plain && pointing && !has_hover {
            *found.entry((Gap::Hover, key)).or_default() += 1;
        }
    }
}

/// The next `.on_click(` or left-button `.on_mouse_down(` at or after `from`.
fn next_handler(src: &str, from: usize) -> Option<usize> {
    let mut at = from;
    loop {
        let rest = src.get(at..)?;
        let click = rest.find(".on_click(");
        let down = rest.find(".on_mouse_down(");
        let (offset, is_down) = match (click, down) {
            (None, None) => return None,
            (Some(c), None) => (c, false),
            (None, Some(d)) => (d, true),
            (Some(c), Some(d)) => (c.min(d), d < c),
        };
        let hit = at + offset;
        if !is_down {
            return Some(hit);
        }
        let window = &src[hit..(hit + 80).min(src.len())];
        if window.contains("MouseButton::Left") {
            return Some(hit);
        }
        at = hit + 1;
    }
}

/// The first word of the method chain the handler at `hit` belongs to.
fn chain_root(src: &str, hit: usize) -> String {
    let bytes = src.as_bytes();
    let mut depth = 0usize;
    let mut i = hit;
    while i > 0 {
        let c = bytes[i - 1];
        match c {
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            b';' | b',' if depth == 0 => break,
            b'=' if depth == 0 => {
                let next = bytes.get(i).copied().unwrap_or(b' ');
                let prev = if i >= 2 { bytes[i - 2] } else { b' ' };
                if next != b'=' && !matches!(prev, b'=' | b'!' | b'<' | b'>') {
                    break;
                }
            }
            _ => {}
        }
        i -= 1;
    }
    let chain = src[i..hit].trim_start();
    let chain = chain.strip_prefix("move").unwrap_or(chain).trim_start();
    let chain = match chain.strip_prefix('|') {
        Some(rest) => rest
            .split_once('|')
            .map_or(rest, |(_, body)| body)
            .trim_start(),
        None => chain,
    };
    chain
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
        .collect()
}

/// Whether a chain starts at a library control, which applies the rule.
fn is_component(root: &str) -> bool {
    root.split("::")
        .any(|segment| segment.chars().next().is_some_and(char::is_uppercase))
}

fn render(found: &Found) -> String {
    let mut out = String::from(
        "# Functions with press handlers that set no cursor or hover state on purpose,\n\
         # or have not been fixed yet. See tests/cursor_rule.rs. Counts only go down.\n",
    );
    for ((gap, key), count) in found {
        out.push_str(&format!("{} {count} {key}\n", gap.name()));
    }
    out
}

fn parse(text: &str) -> BTreeMap<(Gap, String), usize> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let mut parts = line.split_whitespace();
        let (Some(gap), Some(count), Some(key)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let gap = match gap {
            "cursor" => Gap::Cursor,
            "hover" => Gap::Hover,
            _ => continue,
        };
        out.insert((gap, key.to_string()), count.parse().unwrap_or(0));
    }
    out
}

#[test]
fn the_check_finds_a_plain_press_with_no_cursor() {
    let mut found = Found::new();
    scan(
        "x.rs",
        "fn bad() -> Div {\n    div().id(\"a\").on_click(|_, _, _| {})\n}\n\
         fn good() -> Div {\n    div().id(\"b\").pressable(true).hover(|s| s).on_click(|_, _, _| {})\n}\n\
         fn bare() -> Div {\n    div().id(\"c\").pressable(true).on_click(|_, _, _| {})\n}\n\
         fn control() -> Button {\n    Button::new(\"d\").on_click(|_, _, _| {})\n}\n",
        &mut found,
    );
    assert_eq!(found.get(&(Gap::Cursor, "x.rs::bad".into())), Some(&1));
    assert_eq!(found.get(&(Gap::Hover, "x.rs::bare".into())), Some(&1));
    assert_eq!(found.len(), 2, "{found:?}");
}
