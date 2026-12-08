// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

// The `fuzzy-match` set: where the typed letters fall in a text, and the
// order a list of matches comes in.

import fuzzy from "fuzzy";

export const area = "fuzzy-match";
export const seed = 20261208;
export const offsetUnit = "utf16";
export const implementation = { package: "fuzzy" };

export const notApplicable = {
  number: "no numbers go in or come out: positions are offsets and order is a list of indexes",
  integer: "offsets stay far below 2^53 and nothing parses numeric text",
  regex: "matching is letter by letter, with no pattern syntax",
  date: "no dates go in or come out",
  order: "no maps go in or come out",
};

// Each case belongs to one group, by what its input holds. A group where
// the picker differs from the reference by design in more than 15 % of
// cases is dropped from a binding rather than its differences listed one
// by one; the manifest says why. Dropped cases are still recorded, tagged
// `dropped`, and the replay checks that they still differ that often.
export const dropped = {
  "positions/query-space":
    "the picker skips spaces in what is typed, so a space is never a matched letter; the reference matches spaces like letters",
  "positions/query-astral":
    "the reference compares UTF-16 code units, so a typed character outside the Basic Multilingual Plane, or a lone surrogate, can match half of a surrogate pair or halves of two different characters; the picker compares whole characters and reads a lone surrogate as U+FFFD",
  "positions/dotted-capital-i":
    "the reference lower-cases the whole text first, and U+0130 becomes two code units, which shifts every later offset; the picker lower-cases character by character",
};

/** The group of a case's input. */
function groupOf(texts, query) {
  if (hasSurrogate(query)) return "query-astral";
  if (/[\s]/u.test(query)) return "query-space";
  if ([...texts, query].some((t) => t.includes("\u0130"))) return "dotted-capital-i";
  if ([...texts, query].some((t) => /[\u03A3\u03C3\u03C2]/u.test(t))) return "sigma";
  return "rest";
}

function hasSurrogate(s) {
  for (let i = 0; i < s.length; i++) {
    const unit = s.charCodeAt(i);
    if (unit >= 0xd800 && unit <= 0xdfff) return true;
  }
  return false;
}

// Two noncharacters mark the matched letters in the reference's rendering;
// no input holds them.
const PRE = "\uFDD0";
const POST = "\uFDD1";

/** Where the reference matched `query` in `text`, in UTF-16 units, or null. */
function positions(text, query) {
  if (text.includes(PRE) || text.includes(POST) || query.includes(PRE) || query.includes(POST)) {
    throw new Error("an input holds a marker");
  }
  const found = fuzzy.match(query, text, { pre: PRE, post: POST });
  if (found === null) return null;
  const out = [];
  const r = found.rendered;
  let unit = 0;
  for (let at = 0; at < r.length; unit++) {
    if (r[at] === PRE) {
      out.push(unit);
      at += PRE.length + 1 + POST.length;
    } else {
      at += 1;
    }
  }
  if (unit !== text.length) throw new Error("the rendering lost track of the text");
  return out;
}

/** The indexes of the options that match `query`, best first. */
function order(query, options) {
  return fuzzy.filter(query, options).map((m) => m.index);
}

// A small, seeded generator, so the same seed gives the same cases.
function mulberry32(a) {
  return function () {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const POOLS = {
  ascii: [..."abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-. "],
  latin: [..."éèêëÉàâäÄöÖüÜçÇñÑøØåÅßẞ"],
  decomposed: ["e\u0301", "a\u0308", "o\u0302", "n\u0303", "u\u0308"],
  greek: [..."αβγδεσςΣΩωΟοΔδ"],
  turkish: [..."İıIiĞğŞş"],
  cyrillic: [..."абвгдмскМСКЖж"],
  cjk: [..."東京都大阪日本語中文漢字"],
  bidi: [..."שלוםמרחבا", "\u200F", "\u200E"],
  emoji: ["👍", "👍🏽", "❤\uFE0F", "👨\u200D👩\u200D👧", "🇯🇵", "🇫🇷", "😀", "🦀"],
  control: ["\t", "\u0007", "\u2028", "\u2029", "\u00A0"],
};
const POOL_NAMES = Object.keys(POOLS);

function generator() {
  const rand = mulberry32(seed);
  const pick = (list) => list[Math.floor(rand() * list.length)];
  const text = (max) => {
    const pools = [pick(POOL_NAMES), "ascii", pick(POOL_NAMES)];
    const n = Math.floor(rand() * (max + 1));
    let out = "";
    for (let i = 0; i < n; i++) out += pick(POOLS[pick(pools)]);
    return out;
  };
  // Letters of `t` in order, some in the other case: a query that usually
  // matches.
  const subsequence = (t) => {
    const chars = [...t];
    let out = "";
    for (const ch of chars) {
      if (rand() < 0.35) out += rand() < 0.3 ? ch.toUpperCase() : ch;
    }
    return out;
  };
  return { rand, pick, text, subsequence };
}

function tagsFor(text, query) {
  const all = text + query;
  const tags = new Set();
  if (/[\u{10000}-\u{10FFFF}]/u.test(all) || /\p{M}/u.test(all)) tags.add("trap:index");
  if (/[\p{Lu}]/u.test(all) || /[ßẞİıςΣ]/u.test(all)) tags.add("trap:case");
  if (/\p{M}/u.test(all) || all.normalize("NFC") !== all) tags.add("trap:normalisation");
  if (/[İıIi]/u.test(all) && /[İı]/u.test(all)) tags.add("trap:locale");
  if (/[\p{Zs}\t\u2028\u2029]/u.test(all)) tags.add("trap:whitespace");
  if (/[\u0590-\u08FF\u200E\u200F]/u.test(all)) tags.add("bidi");
  if (/\p{Cc}/u.test(all)) tags.add("control");
  return tags;
}

// Hand-written edges: [text, query, extra tags].
const EDGES = [
  ["Kestrel", "", ["empty"]],
  ["", "", ["empty"]],
  ["", "a", ["empty"]],
  ["abc", "abcd", ["longer"]],
  ["Northwind Dental", "nwd", []],
  ["Northwind Dental", "zx", []],
  ["Kestrel", "KES", ["trap:case"]],
  ["KESTREL", "kes", ["trap:case"]],
  ["Café", "cafe", ["trap:collation"]],
  ["Café", "café", ["trap:collation"]],
  ["CAFÉ", "café", ["trap:case", "trap:collation"]],
  ["Cafe\u0301", "café", ["trap:normalisation"]],
  ["Café", "cafe\u0301", ["trap:normalisation"]],
  ["Straße", "strasse", ["trap:case"]],
  ["STRASSE", "ß", ["trap:case"]],
  ["Straße", "ß", ["trap:case"]],
  ["ẞ", "ß", ["trap:case"]],
  ["İstanbul", "istanbul", ["trap:case", "trap:locale"]],
  ["istanbul", "İ", ["trap:case", "trap:locale"]],
  ["ISTANBUL", "ı", ["trap:case", "trap:locale"]],
  ["Iğdır", "ığdır", ["trap:case", "trap:locale"]],
  ["ΟΔΟΣ", "οδοσ", ["trap:case"]],
  ["ΟΔΟΣ", "ς", ["trap:case"]],
  ["οδός", "ΟΔΌΣ", ["trap:case"]],
  ["getElementById", "gebi", ["boundary"]],
  ["search_picker", "sp", ["boundary"]],
  ["SearchPicker", "sp", ["boundary"]],
  ["aaaa", "aa", ["repeat"]],
  ["banana", "ana", ["repeat"]],
  ["mississippi", "ssi", ["repeat"]],
  ["item10", "i1", ["trap:collation"]],
  ["item 2 of 10", "210", ["trap:collation"]],
  ["東京都", "京都", ["script"]],
  ["Москва", "мск", ["script"]],
  ["שלום", "של", ["script", "bidi"]],
  ["مرحبا", "رح", ["script", "bidi"]],
  ["I ❤\uFE0F Rust", "❤", ["trap:index"]],
  ["I ❤\uFE0F Rust", "❤\uFE0Fr", ["trap:index"]],
  ["👍🏽 ok", "👍", ["trap:index"]],
  ["👍🏽 ok", "👍🏽k", ["trap:index"]],
  ["family 👨\u200D👩\u200D👧", "👩", ["trap:index"]],
  ["🇯🇵🇫🇷", "🇫", ["trap:index"]],
  ["🦀 crab", "🦀c", ["trap:index"]],
  ["e\u0301e", "e", ["trap:index", "trap:normalisation"]],
  ["a\u0308b", "\u0308b", ["trap:index"]],
  ["Northwind Dental", "north dental", ["trap:whitespace"]],
  ["Northwind Dental", " ", ["trap:whitespace"]],
  ["line\u2028break", "lb", ["trap:whitespace"]],
  ["tab\there", "th", ["trap:whitespace"]],
  ["no\u00A0break", "nb", ["trap:whitespace"]],
  ["a\u0007b", "ab", ["control"]],
  ["a\uD800b", "ab", ["trap:surrogate"]],
  ["a\uDC00b", "b", ["trap:surrogate"]],
  ["👍", "\uDC4D", ["trap:surrogate", "trap:index"]],
  ["x👍", "\uD83D", ["trap:surrogate", "trap:index"]],
  ["ab".repeat(1000), "ba".repeat(50), ["trap:errors", "long"]],
  ["a".repeat(2000), "b", ["trap:errors", "long"]],
];

// Hand-written lists: [query, options, extra tags].
const ORDER_EDGES = [
  ["ab", ["xab", "yab", "zab"], ["trap:sort", "tie"]],
  ["ab", ["zab", "yab", "xab"], ["trap:sort", "tie"]],
  ["", ["b", "a", "c"], ["trap:sort", "empty"]],
  ["abc", ["abcd", "abc", "xabc"], ["exact"]],
  ["sp", ["SearchPicker", "search_picker", "suspend", "sp"], ["boundary"]],
  ["nd", ["Northwind Dental", "Nord", "and", "Wind"], []],
  ["ab", ["", "a", "ab", "ba"], ["trap:sort", "empty"]],
  ["a", ["b", "c"], ["none"]],
  ["e", ["é", "e\u0301", "E", "e"], ["trap:normalisation", "trap:case"]],
  ["i", ["İ", "ı", "I", "i"], ["trap:case", "trap:locale"]],
];

export function cases() {
  return allCases().map((c) => {
    const group = [...c.tags].find((t) => t.startsWith("group:")).slice(6);
    if (`${c.fn}/${group}` in dropped) c.tags.add("dropped");
    return c;
  });
}

function allCases() {
  const out = [];
  const pad = (n) => String(n).padStart(4, "0");

  EDGES.forEach(([text, query, extra], i) => {
    const tags = new Set([...tagsFor(text, query), ...extra]);
    out.push({
      id: `positions/edge-${pad(i)}`,
      fn: "positions",
      input: { text, query },
      ok: positions(text, query),
      tags: new Set([...tags, `group:${groupOf([text], query)}`]),
    });
  });

  const g = generator();
  for (let i = 0; i < 400; i++) {
    const text = g.text(24);
    const query = g.rand() < 0.7 ? g.subsequence(text) : g.text(4);
    out.push({
      id: `positions/gen-${pad(i)}`,
      fn: "positions",
      input: { text, query },
      ok: positions(text, query),
      tags: new Set([...tagsFor(text, query), "generated", `group:${groupOf([text], query)}`]),
    });
  }

  ORDER_EDGES.forEach(([query, options, extra], i) => {
    out.push({
      id: `order/edge-${pad(i)}`,
      fn: "order",
      input: { query, options },
      ok: order(query, options),
      tags: new Set([...extra, `group:${groupOf(options, query)}`]),
    });
  });

  for (let i = 0; i < 150; i++) {
    const n = 3 + Math.floor(g.rand() * 6);
    const options = Array.from({ length: n }, () => g.text(16));
    // At most four characters, cut between code points.
    const query = [...g.subsequence(g.pick(options))].slice(0, 4).join("");
    const tags = new Set(["generated", `group:${groupOf(options, query)}`]);
    for (const o of options) for (const t of tagsFor(o, query)) tags.add(t);
    out.push({
      id: `order/gen-${pad(i)}`,
      fn: "order",
      input: { query, options },
      ok: order(query, options),
      tags,
    });
  }
  return out;
}
