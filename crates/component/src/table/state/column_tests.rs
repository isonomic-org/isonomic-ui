// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Column behaviour of [`TableState`] after a move, a scroll to a fixed
//! column, and a refresh that happens while the pointer is dragging.

use std::{cell::RefCell, rc::Rc};

use gpui::{App, Subscription, TestAppContext, VisualTestContext};

use super::*;

#[derive(Default)]
struct ColumnsDelegate {
    columns: Vec<Column>,
    groups: Option<Vec<Vec<ColumnGroup>>>,
    moves: Vec<(usize, usize)>,
}

impl TableDelegate for ColumnsDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }

    fn group_headers(&self, _: &App) -> Option<Vec<Vec<ColumnGroup>>> {
        self.groups.clone()
    }

    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        self.moves.push((col_ix, to_ix));
        let column = self.columns.remove(col_ix);
        self.columns.insert(to_ix, column);
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div().child(format!("{row_ix}:{col_ix}"))
    }
}

type State = TableState<ColumnsDelegate>;

/// A window that draws the table, driven with the pointer.
struct Drawn(gpui::Entity<State>);

impl Render for Drawn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).h(px(200.)).child(DataTable::new(&self.0))
    }
}

struct Pointer<'a> {
    cx: &'a mut VisualTestContext,
    state: gpui::Entity<State>,
    moves: Rc<RefCell<Vec<(usize, usize)>>>,
    _subscription: Subscription,
}

impl<'a> Pointer<'a> {
    fn new(
        cx: &'a mut TestAppContext,
        columns: Vec<Column>,
        groups: Option<Vec<Vec<ColumnGroup>>>,
    ) -> Self {
        cx.update(crate::init);
        let delegate = ColumnsDelegate {
            columns,
            groups,
            ..Default::default()
        };
        let (view, cx) = cx.add_window_view(|window, cx| {
            Drawn(cx.new(|cx| TableState::new(delegate, window, cx)))
        });
        let state = view.read_with(cx, |view, _| view.0.clone());
        let moves = Rc::new(RefCell::new(Vec::new()));
        let seen = moves.clone();
        let subscription = cx.update(|_, cx| {
            cx.subscribe(&state, move |_, event: &TableEvent, _| {
                if let TableEvent::MoveColumn(from, to) = event {
                    seen.borrow_mut().push((*from, *to));
                }
            })
        });
        let mut this = Self {
            cx,
            state,
            moves,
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

    fn update_in<R>(
        &mut self,
        f: impl FnOnce(&mut State, &mut Window, &mut Context<State>) -> R,
    ) -> R {
        let state = self.state.clone();
        let result = self
            .cx
            .update(|window, cx| state.update(cx, |table, cx| f(table, window, cx)));
        self.draw();
        result
    }
}

fn right(from: Point<Pixels>, dx: f32) -> Point<Pixels> {
    gpui::point(from.x + px(dx), from.y)
}

fn keys(table: &State) -> Vec<String> {
    table
        .col_groups
        .iter()
        .map(|group| group.column.key.to_string())
        .collect()
}

fn widths(table: &State) -> Vec<Pixels> {
    table.col_groups.iter().map(|group| group.width).collect()
}

/// The widths of the cells of header row `row_ix`.
fn header_widths(table: &State, row_ix: usize) -> Vec<Pixels> {
    table.header_layout[row_ix]
        .iter()
        .map(|cell| cell.width)
        .collect()
}

fn col(key: &'static str, width: f32) -> Column {
    Column::new(key, key).width(px(width))
}

fn abcd() -> Vec<Column> {
    vec![col("a", 50.), col("b", 60.), col("c", 70.), col("d", 80.)]
}

#[gpui::test]
fn a_moved_column_carries_its_width_into_the_group_headers(cx: &mut TestAppContext) {
    let groups = vec![vec![
        ColumnGroup::new("first two", 2),
        ColumnGroup::new("last two", 2),
    ]];
    let mut table = Pointer::new(cx, abcd(), Some(groups));
    assert_eq!(
        table.read(|table| header_widths(table, 0)),
        [px(110.), px(150.)]
    );
    // a b | c d  ->  b c | d a
    table.update_in(|table, window, cx| table.move_column(0, 3, window, cx));
    assert_eq!(table.read(widths), [px(60.), px(70.), px(80.), px(50.)]);
    assert_eq!(
        table.read(|table| header_widths(table, 0)),
        [px(130.), px(130.)]
    );
    assert_eq!(
        table.read(|table| header_widths(table, 1)),
        [px(60.), px(70.), px(80.), px(50.)]
    );
}

#[gpui::test]
fn scrolling_to_a_left_fixed_column_keeps_the_offset(cx: &mut TestAppContext) {
    let mut columns = vec![col("pinned", 100.).fixed_left()];
    columns.extend((1..10).map(|_| col("wide", 100.)));
    let mut table = Pointer::new(cx, columns, None);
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
    let mut table = Pointer::new(cx, abcd(), None);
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
    let mut table = Pointer::new(cx, abcd(), None);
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
    assert_eq!(table.moves.take(), []);
}

#[gpui::test]
fn a_refresh_that_keeps_the_columns_keeps_a_header_drag(cx: &mut TestAppContext) {
    let mut table = Pointer::new(cx, abcd(), None);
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
    assert_eq!(table.moves.take(), [(3, 0)]);
}

#[gpui::test]
fn a_move_past_the_last_column_does_nothing(cx: &mut TestAppContext) {
    let mut table = Pointer::new(cx, abcd(), None);
    table.update(|table, cx| {
        table.delegate_mut().columns.truncate(2);
        table.refresh(cx);
    });
    for (from, to) in [(3, 0), (0, 3), (2, 2)] {
        table.update_in(|table, window, cx| table.move_column(from, to, window, cx));
    }
    assert_eq!(table.read(keys), ["a", "b"]);
    assert_eq!(table.read(|table| table.delegate().moves.clone()), []);
    assert_eq!(table.moves.take(), []);
}
