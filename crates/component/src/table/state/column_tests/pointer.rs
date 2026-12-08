// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the pointer does to the columns: resize handles and header drags,
//! and a refresh that comes while one is under way.

use super::*;

/// A window that draws the table, for tests that drive it with the pointer.
struct Drawn(gpui::Entity<State>);

impl Render for Drawn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).h(px(200.)).child(DataTable::new(&self.0))
    }
}

struct Pointer<'a> {
    cx: &'a mut gpui::VisualTestContext,
    state: gpui::Entity<State>,
    events: Rc<RefCell<Vec<Seen>>>,
    _subscription: Subscription,
}

impl<'a> Pointer<'a> {
    fn new(cx: &'a mut TestAppContext, columns: Vec<Column>) -> Self {
        cx.update(crate::init);
        let delegate = ColumnsDelegate {
            columns,
            ..Default::default()
        };
        let (view, cx) = cx.add_window_view(|window, cx| {
            Drawn(cx.new(|cx| TableState::new(delegate, window, cx)))
        });
        let state = view.read_with(cx, |view, _| view.0.clone());
        let events = Rc::new(RefCell::new(Vec::new()));
        let seen = events.clone();
        let subscription = cx.update(|_, cx| {
            cx.subscribe(&state, move |_, event: &TableEvent, _| match event {
                TableEvent::ColumnWidthsChanged(widths) => {
                    seen.borrow_mut().push(Seen::Widths(widths.clone()))
                }
                TableEvent::MoveColumn(from, to) => seen.borrow_mut().push(Seen::Moved(*from, *to)),
                _ => {}
            })
        });
        let mut this = Self {
            cx,
            state,
            events,
            _subscription: subscription,
        };
        this.draw();
        this
    }

    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    fn header(&mut self, col_ix: usize) -> Bounds<Pixels> {
        self.state
            .read_with(self.cx, |table, _| table.col_groups[col_ix].bounds)
    }

    /// A point on the resize handle at the right edge of column `col_ix`.
    fn handle(&mut self, col_ix: usize) -> Point<Pixels> {
        let bounds = self.header(col_ix);
        gpui::point(bounds.right() - px(1.), bounds.center().y)
    }

    fn press(&mut self, at: Point<Pixels>) {
        self.cx
            .simulate_mouse_down(at, MouseButton::Left, gpui::Modifiers::default());
        self.draw();
    }

    fn drag_to(&mut self, at: Point<Pixels>) {
        self.cx
            .simulate_mouse_move(at, Some(MouseButton::Left), gpui::Modifiers::default());
        self.draw();
    }

    fn release(&mut self, at: Point<Pixels>) {
        self.cx
            .simulate_mouse_up(at, MouseButton::Left, gpui::Modifiers::default());
        self.draw();
    }

    fn read<R>(&mut self, f: impl FnOnce(&State) -> R) -> R {
        self.state.read_with(self.cx, |table, _| f(table))
    }

    fn update<R>(&mut self, f: impl FnOnce(&mut State, &mut Context<State>) -> R) -> R {
        let result = self.state.update(self.cx, f);
        self.draw();
        result
    }
}

fn right(from: Point<Pixels>, dx: f32) -> Point<Pixels> {
    gpui::point(from.x + px(dx), from.y)
}

#[gpui::test]
fn dragging_a_resize_handle_resizes_within_limits_and_reports_on_release(cx: &mut TestAppContext) {
    let mut table = Pointer::new(
        cx,
        vec![
            col("a", 100.).min_width(px(60.)).max_width(px(180.)),
            col("b", 100.),
            col("c", 100.),
        ],
    );
    assert_eq!(table.header(1).left() - table.header(0).left(), px(100.));

    let start = table.handle(0);
    table.press(start);
    table.drag_to(right(start, 10.));
    table.drag_to(right(start, 40.));
    assert_eq!(table.read(widths), [px(140.), px(100.), px(100.)]);
    assert_eq!(table.read(|table| table.resizing_col), Some(0));
    // The next column's header follows the boundary.
    assert_eq!(table.header(1).left() - table.header(0).left(), px(140.));

    // The width follows the pointer from where the press was, and stops at
    // the column's limits however far the pointer goes.
    table.drag_to(right(start, 500.));
    assert_eq!(table.read(|table| table.col_width(0)), Some(px(180.)));
    table.drag_to(right(start, -500.));
    assert_eq!(table.read(|table| table.col_width(0)), Some(px(60.)));
    table.drag_to(right(start, -15.));
    assert_eq!(table.read(|table| table.col_width(0)), Some(px(85.)));
    assert_eq!(table.events.take(), []);

    table.release(right(start, -15.));
    assert_eq!(
        table.events.take(),
        [Seen::Widths(vec![px(85.), px(100.), px(100.)])]
    );
    assert_eq!(table.read(|table| table.resizing_col), None);

    // A pointer move after the release resizes nothing.
    table
        .cx
        .simulate_mouse_move(right(start, 90.), None, gpui::Modifiers::default());
    table.draw();
    assert_eq!(table.read(|table| table.col_width(0)), Some(px(85.)));
    assert_eq!(table.events.take(), []);
}

#[gpui::test]
fn a_resize_handle_does_nothing_on_a_table_or_column_that_is_not_resizable(
    cx: &mut TestAppContext,
) {
    let mut table = Pointer::new(
        cx,
        vec![
            col("a", 100.).resizable(false),
            col("b", 100.),
            col("c", 100.),
        ],
    );
    let start = table.handle(0);
    table.press(start);
    table.drag_to(right(start, 10.));
    table.drag_to(right(start, 40.));
    table.release(right(start, 40.));
    assert_eq!(table.read(widths), [px(100.); 3]);

    table.update(|table, cx| {
        table.col_resizable = false;
        cx.notify();
    });
    let start = table.handle(1);
    table.press(start);
    table.drag_to(right(start, 10.));
    table.drag_to(right(start, 40.));
    table.release(right(start, 40.));
    assert_eq!(table.read(widths), [px(100.); 3]);
    assert_eq!(table.events.take(), []);
}

#[gpui::test]
fn dragging_a_header_moves_its_column_to_the_gap_under_the_pointer(cx: &mut TestAppContext) {
    let mut table = Pointer::new(cx, abcd());
    let start = table.header(0).center();
    let over_c = table.header(2).center();

    table.press(start);
    table.drag_to(right(start, 10.));
    // Left of the third column's centre the gap is before it.
    table.drag_to(right(over_c, -5.));
    assert_eq!(table.read(|table| table.col_drag_gap), Some(2));
    table.drag_to(right(over_c, 5.));
    assert_eq!(table.read(|table| table.col_drag_gap), Some(3));
    table.release(right(over_c, 5.));

    assert_eq!(table.read(keys), ["b", "c", "a", "d"]);
    assert_eq!(table.read(|table| table.delegate().moves.clone()), [(0, 2)]);
    assert_eq!(table.events.take(), [Seen::Moved(0, 2)]);
    assert_eq!(table.read(|table| table.col_drag_gap), None);

    // Dropping a header where it already is moves nothing.
    let start = table.header(1).center();
    table.press(start);
    table.drag_to(right(start, 10.));
    table.drag_to(right(start, 20.));
    table.release(right(start, 20.));
    assert_eq!(table.read(keys), ["b", "c", "a", "d"]);
    assert_eq!(table.events.take(), []);
}

#[gpui::test]
fn a_header_that_is_not_movable_stays_put(cx: &mut TestAppContext) {
    let mut columns = abcd();
    columns[0] = columns[0].clone().movable(false);
    let mut table = Pointer::new(cx, columns);
    let drag = |table: &mut Pointer, from: usize, to: usize| {
        let start = table.header(from).center();
        let end = right(table.header(to).center(), 5.);
        table.press(start);
        table.drag_to(right(start, 10.));
        table.drag_to(end);
        table.release(end);
    };
    drag(&mut table, 0, 2);
    assert_eq!(table.read(keys), ["a", "b", "c", "d"]);

    table.update(|table, cx| {
        table.col_movable = false;
        cx.notify();
    });
    drag(&mut table, 1, 3);
    assert_eq!(table.read(keys), ["a", "b", "c", "d"]);
    assert_eq!(table.events.take(), []);
}

#[gpui::test]
fn a_table_draws_after_its_columns_shrink_under_a_selection(cx: &mut TestAppContext) {
    let mut columns = abcd();
    columns[0] = columns[0].clone().fixed_left();
    columns[3] = columns[3].clone().fixed_right();
    let mut table = Pointer::new(cx, columns);
    assert_eq!(table.read(|table| table.scrollable_cols()), 1..3);

    table.update(|table, cx| table.set_selected_col(3, cx));
    assert_eq!(table.read(|table| table.selected_col()), Some(3));

    // Down to the left-fixed column alone, then to no columns at all.
    table.update(|table, cx| {
        table.delegate_mut().columns.truncate(1);
        table.refresh(cx);
        cx.notify();
    });
    assert_eq!(table.read(|table| table.scrollable_cols()), 1..1);
    assert_eq!(table.header(0).size.width, px(50.));
    table.update(|table, cx| {
        table.delegate_mut().columns.clear();
        table.refresh(cx);
        cx.notify();
    });
    assert_eq!(table.read(|table| table.col_width(0)), None);

    // And back up to more columns than before.
    table.update(|table, cx| {
        table.delegate_mut().columns = (0..40).map(|_| col("wide", 90.)).collect();
        table.refresh(cx);
        table.scroll_to_col(39, cx);
    });
    assert_eq!(table.read(|table| table.col_groups.len()), 40);
    // The last column is in view after the scroll, so its header is drawn.
    assert_eq!(table.header(39).size.width, px(90.));
}

#[gpui::test]
fn scrolling_to_a_left_fixed_column_keeps_the_offset(cx: &mut TestAppContext) {
    let mut columns = vec![col("pinned", 100.).fixed_left()];
    columns.extend((1..10).map(|_| col("wide", 100.)));
    let mut table = Pointer::new(cx, columns);
    let offset_x =
        |table: &mut Pointer| table.read(|table| table.horizontal_scroll_handle.offset().x);

    table.update(|table, cx| table.scroll_to_col(9, cx));
    let at_last = offset_x(&mut table);
    assert!(at_last < px(0.), "{at_last:?}");

    table.update(|table, cx| table.scroll_to_col(0, cx));
    assert_eq!(offset_x(&mut table), at_last);
    // Selecting the pinned column, or a cell in it, keeps the offset too.
    table.update(|table, cx| table.set_selected_col(0, cx));
    assert_eq!(offset_x(&mut table), at_last);
    table.update(|table, cx| table.set_selected_cell(1, 0, cx));
    assert_eq!(offset_x(&mut table), at_last);
}

#[gpui::test]
fn a_refresh_to_fewer_columns_during_a_resize_drag_is_safe(cx: &mut TestAppContext) {
    let mut table = Pointer::new(cx, abcd());
    let start = table.handle(3);
    table.press(start);
    table.drag_to(right(start, 10.));
    table.drag_to(right(start, 20.));
    assert_eq!(table.read(|table| table.col_width(3)), Some(px(100.)));

    table.update(|table, cx| {
        table.delegate_mut().columns.truncate(2);
        table.refresh(cx);
        cx.notify();
    });
    table.drag_to(right(start, 30.));
    table.release(right(start, 30.));
    assert_eq!(table.read(widths), [px(50.), px(60.)]);
    assert_eq!(table.read(|table| table.resizing_col), None);
}

#[gpui::test]
fn a_refresh_to_fewer_columns_during_a_header_drag_is_safe(cx: &mut TestAppContext) {
    let mut table = Pointer::new(cx, abcd());
    let start = table.header(3).center();
    let end = right(table.header(0).center(), -5.);
    table.press(start);
    table.drag_to(right(start, -10.));
    table.drag_to(end);
    assert_eq!(table.read(|table| table.col_drag_gap), Some(0));

    table.update(|table, cx| {
        table.delegate_mut().columns.truncate(2);
        table.refresh(cx);
        cx.notify();
    });
    table.release(end);
    assert_eq!(table.read(keys), ["a", "b"]);
    assert_eq!(table.read(|table| table.delegate().moves.clone()), []);
    assert_eq!(table.events.take(), []);
}

#[gpui::test]
fn a_refresh_that_keeps_the_columns_keeps_a_header_drag(cx: &mut TestAppContext) {
    let mut table = Pointer::new(cx, abcd());
    let start = table.header(3).center();
    let end = right(table.header(0).center(), -5.);
    table.press(start);
    table.drag_to(right(start, -10.));
    table.drag_to(end);
    assert_eq!(table.read(|table| table.col_drag_gap), Some(0));

    table.update(|table, cx| {
        table.refresh(cx);
        cx.notify();
    });
    table.release(end);
    assert_eq!(table.read(keys), ["d", "a", "b", "c"]);
    assert_eq!(table.events.take(), [Seen::Moved(3, 0)]);
}
