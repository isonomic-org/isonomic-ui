// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lines a host draws over the text of a leaf: underlines of three styles
//! and a strike, each on a byte range and in a color of its own.

#[cfg(feature = "gpui-fast")]
use gpui_fast as gpui;

use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, ParentElement as _, Pixels, Render, Styled as _,
    TestAppContext, Window, div, hsla, px,
};
use isonomic_ui_base::text::editor_host::{
    BlockNode, FlowPosition, InlineNode, LeafGeometry, Paragraph, RenderContext, TextLine,
    TextLineKind, collect_leaf_geometry_with_lines,
};

type Lines = HashMap<u64, Vec<(Range<usize>, TextLine)>>;
type Out = Rc<RefCell<HashMap<u64, LeafGeometry>>>;

/// An editor's root: prepaints its child inside a geometry scope that
/// draws `lines`, and keeps what the leaves reported.
struct Probe {
    child: Option<AnyElement>,
    lines: Lines,
    out: Out,
}

impl IntoElement for Probe {
    type Element = Self;
    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Probe {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let mut child = self.child.take().expect("a child");
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        let lines = std::mem::take(&mut self.lines);
        let (_, leaves) =
            collect_leaf_geometry_with_lines(HashMap::new(), lines, || child.prepaint(window, cx));
        *self.out.borrow_mut() = leaves;
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}

struct Host {
    blocks: Vec<BlockNode>,
    lines: Lines,
    out: Out,
    width: Pixels,
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let context = RenderContext::from_app(cx).with_body_font_size(px(16.));
        let blocks: Vec<&BlockNode> = self.blocks.iter().collect();
        let children: Vec<AnyElement> = blocks
            .iter()
            .enumerate()
            .map(|(ix, block)| {
                let flow = FlowPosition::at(&blocks, ix, ix + 1 == blocks.len());
                block.render(ix, flow, &context, window, cx)
            })
            .collect();
        Probe {
            child: Some(div().w(self.width).children(children).into_any_element()),
            lines: self.lines.clone(),
            out: self.out.clone(),
        }
    }
}

/// What one drawn frame painted in `color`: the underline primitives (solid,
/// wavy and strike lines) as their top and whether they are wavy, and the
/// quads (the dots of a dotted line) as their top and width.
struct Painted {
    lines: Vec<(f32, bool)>,
    dots: Vec<(f32, f32)>,
    leaves: HashMap<u64, LeafGeometry>,
}

fn paint(cx: &mut TestAppContext, text: &str, lines: Lines, width: Pixels, color: Hsla) -> Painted {
    cx.update(isonomic_ui_base::init);
    let mut paragraph = Paragraph::default();
    paragraph.push(InlineNode::new(text.to_string()));
    let blocks = vec![
        BlockNode::Paragraph(paragraph.clone().with_leaf_key(1)),
        BlockNode::Paragraph(paragraph),
    ];
    let out = Out::default();
    let (_, vcx) = cx.add_window_view({
        let out = out.clone();
        move |_, _| Host {
            blocks,
            lines,
            out,
            width,
        }
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    vcx.run_until_parked();
    let (lines, dots) = vcx.update(|window, _| {
        let lines = window
            .painted_underlines()
            .into_iter()
            .filter(|line| line.color == color)
            .map(|line| (line.bounds.origin.y.0, line.wavy == true.into()))
            .collect();
        let background: gpui::Background = color.into();
        let dots = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background == background)
            .map(|quad| (quad.bounds.origin.y.0, quad.bounds.size.width.0))
            .collect();
        (lines, dots)
    });
    let leaves = out.take();
    Painted {
        lines,
        dots,
        leaves,
    }
}

fn red() -> Hsla {
    hsla(0., 0.8, 0.5, 1.)
}

fn one(range: Range<usize>, kind: TextLineKind) -> Lines {
    HashMap::from([(1, vec![(range, TextLine::new(kind, red()))])])
}

#[gpui::test]
fn each_kind_of_line_is_drawn_once_on_its_range(cx: &mut TestAppContext) {
    let solid = paint(
        cx,
        "hello world",
        one(0..5, TextLineKind::Underline),
        px(400.),
        red(),
    );
    assert_eq!(solid.lines.len(), 1, "one solid underline");
    assert!(!solid.lines[0].1, "a solid underline is not wavy");
    assert!(solid.dots.is_empty());

    let wavy = paint(
        cx,
        "hello world",
        one(0..5, TextLineKind::WavyUnderline),
        px(400.),
        red(),
    );
    assert_eq!(wavy.lines.len(), 1, "one wavy underline");
    assert!(wavy.lines[0].1, "a wavy underline is wavy");

    let strike = paint(
        cx,
        "hello world",
        one(0..5, TextLineKind::Strike),
        px(400.),
        red(),
    );
    assert_eq!(strike.lines.len(), 1, "one strike");
    assert!(
        strike.lines[0].0 < solid.lines[0].0,
        "a strike runs above an underline: {:?} {:?}",
        strike.lines,
        solid.lines
    );

    let dotted = paint(
        cx,
        "hello world",
        one(0..5, TextLineKind::DottedUnderline),
        px(400.),
        red(),
    );
    assert!(dotted.lines.is_empty(), "a dotted line is drawn as dots");
    assert!(dotted.dots.len() > 2, "several dots: {:?}", dotted.dots);
    let (y, width) = dotted.dots[0];
    assert!(
        dotted.dots.iter().all(|dot| *dot == (y, width)),
        "{:?}",
        dotted.dots
    );
    assert_eq!(y, solid.lines[0].0, "dots sit where a solid underline does");
}

#[gpui::test]
fn a_line_over_a_wrap_is_drawn_on_every_row(cx: &mut TestAppContext) {
    let text = "one two three four five six seven eight nine ten";
    let lines = one(0..text.len(), TextLineKind::WavyUnderline);
    let painted = paint(cx, text, lines, px(120.), red());
    assert!(painted.leaves[&1].bounds().size.height > painted.leaves[&1].line_height());
    let mut rows: Vec<_> = painted.lines.iter().map(|(y, _)| *y).collect();
    rows.dedup();
    assert!(rows.len() > 1, "a line on each row: {:?}", painted.lines);
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "{rows:?}");
}

#[gpui::test]
fn lines_never_change_layout_and_empty_ones_draw_nothing(cx: &mut TestAppContext) {
    let plain = paint(cx, "hello world", HashMap::new(), px(400.), red());
    let lines = HashMap::from([(
        1,
        vec![
            (0..5, TextLine::new(TextLineKind::Underline, red())),
            (6..11, TextLine::new(TextLineKind::Strike, red())),
            (3..3, TextLine::new(TextLineKind::Underline, red())),
        ],
    )]);
    let drawn = paint(cx, "hello world", lines, px(400.), red());
    assert_eq!(
        drawn.lines.len(),
        2,
        "the empty range draws nothing: {:?}",
        drawn.lines
    );
    assert_eq!(
        drawn.leaves[&1].bounds(),
        plain.leaves[&1].bounds(),
        "lines are drawn over the text and never move it"
    );
    // The unkeyed copy of the paragraph draws no lines.
    assert!(plain.lines.is_empty());
}
