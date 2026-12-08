// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

// Records the reference outputs that `crates/replay` plays back in
// `cargo test`. Only outputs are written; the inputs are ours.
//
//   npm ci && npm run record            # writes the sets
//   npm ci && npm run check             # fails on any difference
//
// Recording fixes the time zone, the locale and the random seed, reads no
// clock and opens no network connection, so recording again with the same
// pins gives the same bytes.

import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

import * as fuzzyMatch from "./sets/fuzzy-match.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
const require = createRequire(import.meta.url);

/** The pins every set is recorded under. */
const PINS = {
  node: "22.23.5",
  unicode: "17.0",
  icu: "78.3",
  timeZone: "UTC",
  locale: "en-US",
};

function checkPins() {
  const found = {
    node: process.versions.node,
    unicode: process.versions.unicode,
    icu: process.versions.icu,
    timeZone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    locale: Intl.DateTimeFormat().resolvedOptions().locale,
  };
  const wrong = Object.keys(PINS).filter((key) => found[key] !== PINS[key]);
  if (wrong.length > 0) {
    for (const key of wrong) {
      console.error(`pin ${key}: want ${PINS[key]}, found ${found[key]}`);
    }
    process.exit(2);
  }
}

/** The installed version and integrity of a package, from the lockfile. */
function locked(name) {
  const lock = JSON.parse(readFileSync(join(here, "package-lock.json"), "utf8"));
  const entry = lock.packages[`node_modules/${name}`];
  const pkg = require(`${name}/package.json`);
  if (entry.version !== pkg.version) {
    console.error(`${name}: lockfile has ${entry.version}, installed is ${pkg.version}`);
    process.exit(2);
  }
  return { version: entry.version, integrity: entry.integrity, licence: pkg.license ?? (pkg.licenses ?? []).map((l) => l.type).join(" OR ") };
}

/** True when `s` holds a surrogate code unit without its partner. */
function hasLoneSurrogate(s) {
  for (let i = 0; i < s.length; i++) {
    const unit = s.charCodeAt(i);
    if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = s.charCodeAt(i + 1);
      if (next >= 0xdc00 && next <= 0xdfff) {
        i++;
        continue;
      }
      return true;
    }
    if (unit >= 0xdc00 && unit <= 0xdfff) return true;
  }
  return false;
}

/** A value as the case files carry it: strings JSON cannot hold are tagged. */
function encode(value) {
  if (typeof value === "string") {
    if (!hasLoneSurrogate(value)) return value;
    return { $utf16: Array.from({ length: value.length }, (_, i) => value.charCodeAt(i)) };
  }
  if (Array.isArray(value)) return value.map(encode);
  if (value === null) return null;
  if (typeof value === "number") {
    if (Number.isNaN(value)) return { $num: "NaN" };
    if (Object.is(value, -0)) return { $num: "-0" };
    if (!Number.isFinite(value)) return { $num: value > 0 ? "Infinity" : "-Infinity" };
    return value;
  }
  if (typeof value === "object") {
    const out = {};
    for (const key of Object.keys(value)) out[key] = encode(value[key]);
    return out;
  }
  return value;
}

function line(c) {
  const out = { id: c.id, fn: c.fn, input: encode(c.input) };
  if ("throws" in c) out.throws = c.throws;
  else out.ok = encode(c.ok);
  out.tags = [...c.tags].sort();
  return JSON.stringify(out);
}

const sha256 = (text) => createHash("sha256").update(text, "utf8").digest("hex");

function render(set) {
  const cases = set.cases().sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
  const ids = new Set();
  for (const c of cases) {
    if (ids.has(c.id)) throw new Error(`duplicate case id ${c.id}`);
    ids.add(c.id);
  }
  const casesText = cases.map(line).join("\n") + "\n";
  const counts = {};
  for (const c of cases) counts[c.fn] = (counts[c.fn] ?? 0) + 1;
  const impl = locked(set.implementation.package);
  const manifest = [
    "# Written by tools/reference-recorder; do not edit by hand.",
    "schema_version = 1",
    `area = "${set.area}"`,
    `offset_unit = "${set.offsetUnit}"`,
    `generator_seed = ${set.seed}`,
    "",
    "[runtime]",
    `name = "node"`,
    `version = "${PINS.node}"`,
    `unicode = "${PINS.unicode}"`,
    `icu = "${PINS.icu}"`,
    `time_zone = "${PINS.timeZone}"`,
    `default_locale = "${PINS.locale}"`,
    "",
    "[[implementation]]",
    `name = "${set.implementation.package}"`,
    `version = "${impl.version}"`,
    `integrity = "${impl.integrity}"`,
    `licence = "${impl.licence}"`,
    "",
    "[[file]]",
    `name = "cases.jsonl"`,
    `sha256 = "${sha256(casesText)}"`,
    `cases = ${cases.length}`,
    "",
    "[cases_by_fn]",
    ...Object.keys(counts)
      .sort()
      .map((fn) => `${fn} = ${counts[fn]}`),
    "",
    "# Groups left out of a binding, and why.",
    "[dropped]",
    ...Object.keys(set.dropped ?? {})
      .sort()
      .map((group) => `${JSON.stringify(group)} = ${JSON.stringify(set.dropped[group])}`),
    "",
    "# Rows of the checklist that cannot apply to this set, and why.",
    "[not_applicable]",
    ...Object.keys(set.notApplicable)
      .sort()
      .map((row) => `${row} = ${JSON.stringify(set.notApplicable[row])}`),
    "",
  ].join("\n");
  return { "cases.jsonl": casesText, "manifest.toml": manifest };
}

checkPins();
const check = process.argv.includes("--check");
let differs = false;
for (const set of [fuzzyMatch]) {
  const dir = join(root, "fixtures", "reference", set.area);
  const files = render(set);
  for (const [name, text] of Object.entries(files)) {
    const path = join(dir, name);
    if (check) {
      let old = null;
      try {
        old = readFileSync(path, "utf8");
      } catch {}
      if (old !== text) {
        console.error(`${set.area}/${name} differs from a new recording`);
        differs = true;
      }
    } else {
      mkdirSync(dir, { recursive: true });
      writeFileSync(path, text);
      console.log(`wrote ${set.area}/${name}`);
    }
  }
}
process.exit(differs ? 1 : 0);
