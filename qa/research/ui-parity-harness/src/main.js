// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later
//
// The page contract qa/parity/parity.py relies on:
//   /?c=<reference>&theme=light|dark[&v=<variant>][&autoplay=0]
// renders one reference into #stage, waits for its fonts, then sets
// window.__ready = true. An unknown reference never becomes ready, so the
// parity run fails loudly instead of comparing against an empty page.
//
// src/refs/index.js exports `refs`, harness name -> () => import(module);
// each module exports
//   mount(stage, { theme, variant, autoplay }) -> Promise | void
// That folder holds code built on the originals and lives only in the
// private research repository.

import { refs } from "./refs/index.js";

async function main() {
  const q = new URLSearchParams(location.search);
  const name = q.get("c");
  const theme = q.get("theme") === "dark" ? "dark" : "light";
  document.documentElement.dataset.theme = theme;
  document.documentElement.style.colorScheme = theme;
  const all = refs;
  const stage = document.getElementById("stage");
  if (!name) {
    stage.textContent = Object.keys(all).sort().join("\n") || "no references";
    stage.style.whiteSpace = "pre";
    return;
  }
  const load = all[name];
  if (!load) {
    window.__missing = name;
    stage.id = "missing";
    stage.textContent = `no reference named ${name}`;
    return;
  }
  const mod = await load();
  await mod.mount(stage, {
    theme,
    variant: q.get("v") || undefined,
    autoplay: q.get("autoplay") !== "0",
  });
  await document.fonts.ready;
  // Two frames so the first layout and paint are done before the screenshot.
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  window.__ready = true;
}

main().catch((e) => {
  window.__error = String(e);
  console.error(e);
});
