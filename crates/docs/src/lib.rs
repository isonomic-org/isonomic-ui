// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Rust examples of the component pages in `docs/components`.
//!
//! Every `rust` code block of a page is a self-contained piece of a module:
//! its own `use` lines and items. The build script gathers them here, one
//! module per page and one per block, named after the line it opens on
//! (`accordion::line_21`), so building
//! this crate proves that every example compiles against the kit.

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

include!(concat!(env!("OUT_DIR"), "/pages/examples.rs"));
