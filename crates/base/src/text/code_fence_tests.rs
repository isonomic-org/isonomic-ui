// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fenced code blocks drawn by the host, while a stream appends to them.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use gpui::{AppContext as _, ParentElement as _, TestAppContext, div};

use super::{
    CODE_FENCE_NODE, CodeFence, MarkdownExtensions, TextViewState, markdown_ast, node::BlockNode,
};

/// Three fences, the last still open.
const DOC: &str = "```rust\nfn a() {}\n```\n\n```rust\nfn b() {}\n```\n\n```rust\nfn c() {";

#[gpui::test]
fn host_fences_keep_the_streaming_reparse_to_the_tail(cx: &mut TestAppContext) {
    // Counts every fence the parser reads; it hands each on to the host's
    // fence renderer.
    let read = Arc::new(AtomicUsize::new(0));
    let counter = read.clone();
    let extensions = MarkdownExtensions::default()
        .block_parser(move |node, _| {
            if matches!(node, markdown_ast::Node::Code(_)) {
                counter.fetch_add(1, Ordering::SeqCst);
            }
            None
        })
        .code_fence_renderer(|fence, _, _| div().child(fence.code.clone()));
    let state = cx.new(|cx| {
        let mut state = TextViewState::markdown("", cx);
        state.set_markdown_extensions(Arc::new(extensions), cx);
        state
    });
    state.update(cx, |state, cx| state.set_text(DOC, cx));
    cx.run_until_parked();
    let after_first = read.load(Ordering::SeqCst);
    // Read once by the parse on the spot, and once more by the background
    // parser, which keeps its own copy to append to.
    assert_eq!(after_first, 6, "every fence is read twice at first");

    // Each append re-reads the last block alone: the open fence.
    let mut first_blocks = None;
    for (ix, chunk) in ["\n    one();", "\n    two();", "\n}\n```\n"]
        .into_iter()
        .enumerate()
    {
        state.update(cx, |state, cx| state.push_str(chunk, cx));
        cx.run_until_parked();
        if ix == 0 {
            first_blocks =
                Some(state.read_with(cx, |state, _| state.parsed_content.document.blocks.clone()));
        }
        assert_eq!(
            read.load(Ordering::SeqCst),
            after_first + ix + 1,
            "append {ix} re-read more than the last block"
        );
    }

    state.read_with(cx, |state, _| {
        let blocks = &state.parsed_content.document.blocks;
        assert_eq!(blocks.len(), 3);
        let fences: Vec<&CodeFence> = blocks
            .iter()
            .map(|block| match block {
                BlockNode::Custom { node, .. } => {
                    assert_eq!(node.name(), CODE_FENCE_NODE);
                    node.data::<CodeFence>().expect("a fence")
                }
                other => panic!("not a host fence: {other:?}"),
            })
            .collect();
        for fence in &fences {
            assert_eq!(fence.lang.as_deref(), Some("rust"));
        }
        assert_eq!(fences[1].offset, DOC.find("```rust\nfn b").unwrap());
        assert_eq!(fences[0].code.as_ref(), "fn a() {}");
        assert_eq!(
            fences[2].code.as_ref(),
            "fn c() {\n    one();\n    two();\n}"
        );
        // The fences before the tail stay the blocks the first append left.
        let first_blocks = first_blocks.as_ref().expect("the first append");
        for ix in 0..2 {
            let (BlockNode::Custom { node: old, .. }, BlockNode::Custom { node: new, .. }) =
                (&first_blocks[ix], &blocks[ix])
            else {
                unreachable!()
            };
            assert_eq!(old.source_range(), new.source_range());
            assert!(std::ptr::eq(
                old.data::<CodeFence>().unwrap(),
                new.data::<CodeFence>().unwrap()
            ));
        }
    });
}

#[gpui::test]
fn a_host_fence_in_a_quote_copies_as_a_fence_in_the_quote(cx: &mut TestAppContext) {
    let extensions = MarkdownExtensions::default()
        .code_fence_renderer(|fence, _, _| div().child(fence.code.clone()));
    let state = cx.new(|cx| {
        let mut state = TextViewState::markdown("", cx);
        state.set_markdown_extensions(Arc::new(extensions), cx);
        state
    });
    state.update(cx, |state, cx| {
        state.set_text("> ```rust\n> let x = 1;\n> ```", cx)
    });
    cx.run_until_parked();
    state.read_with(cx, |state, _| {
        assert_eq!(
            state.parsed_content.document.to_markdown().trim_end(),
            "> ```rust\n> let x = 1;\n> ```"
        );
    });
}

#[test]
fn a_fence_is_longer_than_the_backticks_in_its_code() {
    let fence = CodeFence {
        lang: None,
        code: "````\ninner\n````".into(),
        offset: 0,
    };
    assert!(fence.to_markdown().starts_with("`````\n"));
}
