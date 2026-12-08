// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Column behaviour of [`TableState`]: moving, resize limits, sort toggling,
//! fitting, fixed columns and the header layout.

use std::{cell::RefCell, rc::Rc};

use gpui::{App, Subscription, TestAppContext, WindowHandle};

use super::*;

#[derive(Default)]
struct ColumnsDelegate {
    columns: Vec<Column>,
    groups: Option<Vec<Vec<ColumnGroup>>>,
    fit: Option<Pixels>,
    fit_calls: Vec<usize>,
    sorts: Vec<(usize, ColumnSort)>,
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

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        self.sorts.push((col_ix, sort));
    }

    fn fit_column(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> Option<Pixels> {
        self.fit_calls.push(col_ix);
        self.fit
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

#[derive(Debug, Clone, PartialEq)]
enum Seen {
    Widths(Vec<Pixels>),
    Moved(usize, usize),
}

struct Harness {
    window: WindowHandle<State>,
    events: Rc<RefCell<Vec<Seen>>>,
    _subscription: Subscription,
}

impl Harness {
    fn new(cx: &mut TestAppContext, columns: Vec<Column>) -> Self {
        Self::with_groups(cx, columns, None)
    }

    fn with_groups(
        cx: &mut TestAppContext,
        columns: Vec<Column>,
        groups: Option<Vec<Vec<ColumnGroup>>>,
    ) -> Self {
        cx.skip_drawing();
        let delegate = ColumnsDelegate {
            columns,
            groups,
            ..Default::default()
        };
        let window = cx.add_window(|window, cx| TableState::new(delegate, window, cx));
        let entity = window.update(cx, |_, _, cx| cx.entity()).unwrap();
        let events = Rc::new(RefCell::new(Vec::new()));
        let seen = events.clone();
        let subscription = cx.update(|cx| {
            cx.subscribe(&entity, move |_, event: &TableEvent, _| match event {
                TableEvent::ColumnWidthsChanged(widths) => {
                    seen.borrow_mut().push(Seen::Widths(widths.clone()))
                }
                TableEvent::MoveColumn(from, to) => seen.borrow_mut().push(Seen::Moved(*from, *to)),
                _ => {}
            })
        });
        Self {
            window,
            events,
            _subscription: subscription,
        }
    }

    fn update<R>(
        &self,
        cx: &mut TestAppContext,
        f: impl FnOnce(&mut State, &mut Window, &mut Context<State>) -> R,
    ) -> R {
        let result = self.window.update(cx, f).unwrap();
        cx.run_until_parked();
        result
    }

    fn take_events(&self) -> Vec<Seen> {
        self.events.take()
    }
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

fn sorts(table: &State) -> Vec<Option<ColumnSort>> {
    table
        .col_groups
        .iter()
        .map(|group| group.column.sort)
        .collect()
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
fn a_sort_click_cycles_descending_ascending_none(cx: &mut TestAppContext) {
    let table = Harness::new(
        cx,
        vec![
            col("a", 50.).sortable(),
            col("b", 50.),
            col("c", 50.).ascending(),
        ],
    );
    table.update(cx, |table, window, cx| {
        for expected in [
            ColumnSort::Descending,
            ColumnSort::Ascending,
            ColumnSort::Default,
            ColumnSort::Descending,
        ] {
            table.perform_sort(0, window, cx);
            // The other sortable column drops its order; the unsortable one
            // stays unsortable.
            assert_eq!(
                sorts(table),
                [Some(expected), None, Some(ColumnSort::Default)]
            );
            assert_eq!(table.delegate().sorts.last(), Some(&(0, expected)));
        }
        assert_eq!(table.delegate().sorts.len(), 4);

        // Sorting another column resets the first.
        table.perform_sort(2, window, cx);
        assert_eq!(
            sorts(table),
            [
                Some(ColumnSort::Default),
                None,
                Some(ColumnSort::Descending)
            ]
        );
    });
}

#[gpui::test]
fn a_sort_that_cannot_happen_leaves_every_column_alone(cx: &mut TestAppContext) {
    let table = Harness::new(
        cx,
        vec![col("a", 50.).descending(), col("b", 50.), col("c", 50.)],
    );
    table.update(cx, |table, window, cx| {
        let before = sorts(table);
        // An unsortable column, and an index past the last column.
        table.perform_sort(1, window, cx);
        table.perform_sort(3, window, cx);
        table.perform_sort(usize::MAX, window, cx);
        assert_eq!(sorts(table), before);

        table.sortable = false;
        table.perform_sort(0, window, cx);
        assert_eq!(sorts(table), before);
        assert!(table.delegate().sorts.is_empty());
    });
}

#[gpui::test]
fn a_refresh_reads_the_sort_order_from_the_delegate_again(cx: &mut TestAppContext) {
    let table = Harness::new(cx, vec![col("a", 50.).sortable(), col("b", 50.).sortable()]);
    table.update(cx, |table, window, cx| {
        table.perform_sort(0, window, cx);
        assert_eq!(sorts(table)[0], Some(ColumnSort::Descending));
        table.refresh(cx);
        assert_eq!(sorts(table), [Some(ColumnSort::Default); 2]);
        table.delegate_mut().columns[1] = col("b", 50.).ascending();
        table.refresh(cx);
        assert_eq!(sorts(table)[1], Some(ColumnSort::Ascending));
        // An ascending column goes back to unsorted on the next click.
        table.perform_sort(1, window, cx);
        assert_eq!(sorts(table)[1], Some(ColumnSort::Default));
    });
}

#[gpui::test]
fn a_moved_column_takes_its_width_and_sort_with_it(cx: &mut TestAppContext) {
    let mut columns = abcd();
    columns[0] = columns[0].clone().ascending();
    let table = Harness::new(cx, columns);

    table.update(cx, |table, window, cx| {
        // A resized width belongs to the column, not to its position.
        assert!(table.resize_cols(0, px(55.), window, cx));
        table.move_column(0, 3, window, cx);
        assert_eq!(keys(table), ["b", "c", "d", "a"]);
        assert_eq!(widths(table), [px(60.), px(70.), px(80.), px(55.)]);
        assert_eq!(table.col_width(3), Some(px(55.)));
        assert_eq!(sorts(table)[3], Some(ColumnSort::Ascending));
        assert_eq!(table.delegate().moves, [(0, 3)]);
    });
    assert_eq!(table.take_events(), [Seen::Moved(0, 3)]);

    // The table and the delegate agree on the order, so a refresh keeps it.
    table.update(cx, |table, window, cx| {
        table.refresh(cx);
        assert_eq!(keys(table), ["b", "c", "d", "a"]);
        // Sorting the moved column reports its new index.
        table.perform_sort(3, window, cx);
        assert_eq!(table.delegate().sorts, [(3, ColumnSort::Default)]);
    });
}

#[gpui::test]
fn column_moves_round_trip_and_a_move_onto_itself_does_nothing(cx: &mut TestAppContext) {
    let table = Harness::new(cx, abcd());
    table.update(cx, |table, window, cx| {
        for ix in 0..4 {
            table.move_column(ix, ix, window, cx);
        }
        assert!(table.delegate().moves.is_empty());
        assert_eq!(keys(table), ["a", "b", "c", "d"]);
    });
    assert_eq!(table.take_events(), []);

    table.update(cx, |table, window, cx| {
        for (from, to) in [(0, 3), (3, 0), (1, 2), (2, 1), (3, 0), (0, 3)] {
            table.move_column(from, to, window, cx);
        }
        assert_eq!(keys(table), ["a", "b", "c", "d"]);
        assert_eq!(widths(table), [px(50.), px(60.), px(70.), px(80.)]);
        let delegate_keys: Vec<_> = table.delegate().columns.iter().map(|c| &c.key).collect();
        assert_eq!(delegate_keys, ["a", "b", "c", "d"]);

        // Rotating the first column to the end four times is a full cycle.
        for _ in 0..4 {
            table.move_column(0, 3, window, cx);
        }
        assert_eq!(keys(table), ["a", "b", "c", "d"]);
    });
    assert_eq!(table.take_events().len(), 10);
}

#[gpui::test]
fn resizing_respects_the_table_and_column_switches(cx: &mut TestAppContext) {
    let table = Harness::new(
        cx,
        vec![
            col("free", 100.),
            col("locked", 100.).resizable(false),
            col("exact", 100.).min_width(px(100.)).max_width(px(100.)),
        ],
    );
    table.update(cx, |table, window, cx| {
        // The same width again is not a change.
        assert!(!table.resize_cols(0, px(100.), window, cx));
        assert!(!table.resize_cols(1, px(300.), window, cx));
        assert!(!table.resize_cols(2, px(300.), window, cx));
        assert!(!table.resize_cols(2, px(0.), window, cx));
        assert!(!table.resize_cols(3, px(300.), window, cx));
        assert!(!table.resize_cols(usize::MAX, px(300.), window, cx));

        table.col_resizable = false;
        assert!(!table.resize_cols(0, px(300.), window, cx));
        assert!(!table.is_col_resizable(0));
        table.col_resizable = true;
        assert!(table.is_col_resizable(0));
        assert!(!table.is_col_resizable(1));
        assert!(!table.is_col_resizable(3));
        assert_eq!(widths(table), [px(100.); 3]);

        // Each limit is itself a legal width, and a second resize to a width
        // beyond the limit changes nothing.
        assert!(table.resize_cols(0, px(20.), window, cx));
        assert!(!table.resize_cols(0, px(19.9), window, cx));
        assert!(table.resize_cols(0, px(1200.), window, cx));
        assert!(!table.resize_cols(0, px(1200.1), window, cx));
        assert!(!table.resize_cols(0, px(f32::INFINITY), window, cx));
        assert!(table.resize_cols(0, px(f32::NEG_INFINITY), window, cx));
        assert_eq!(table.col_width(0), Some(px(20.)));
    });
    // A resize alone reports nothing; a drag reports once it ends.
    assert_eq!(table.take_events(), []);
}

#[gpui::test]
fn a_width_that_is_not_a_number_never_reaches_a_column(cx: &mut TestAppContext) {
    let table = Harness::new(cx, vec![col("a", 100.)]);
    table.update(cx, |table, window, cx| {
        table.resize_cols(0, px(f32::NAN), window, cx);
        let width = table.col_width(0).unwrap();
        assert!(width >= px(20.) && width <= px(1200.), "{width:?}");

        table.delegate_mut().fit = Some(px(f32::NAN));
        assert!(table.fit_col(0, window, cx));
        let width = table.col_width(0).unwrap();
        assert!(width >= px(20.) && width <= px(1200.), "{width:?}");
    });
}

#[gpui::test]
fn fitting_clamps_extreme_content_and_skips_columns_it_cannot_resize(cx: &mut TestAppContext) {
    let table = Harness::new(
        cx,
        vec![
            col("free", 100.).p_0().max_width(px(500.)),
            col("locked", 100.).resizable(false),
        ],
    );
    table.update(cx, |table, window, cx| {
        // The delegate is not asked about a column that cannot be resized or
        // does not exist.
        table.delegate_mut().fit = Some(px(40.));
        assert!(!table.fit_col(1, window, cx));
        assert!(!table.fit_col(2, window, cx));
        assert!(!table.fit_col(usize::MAX, window, cx));
        table.col_resizable = false;
        assert!(!table.fit_col(0, window, cx));
        table.col_resizable = true;
        assert!(table.delegate().fit_calls.is_empty());
        assert_eq!(widths(table), [px(100.); 2]);

        for (content, expected) in [
            (0., 20.),
            (-50., 20.),
            (f32::NEG_INFINITY, 20.),
            (f32::MAX, 500.),
            (f32::INFINITY, 500.),
            (40., 40.),
        ] {
            table.delegate_mut().fit = Some(px(content));
            assert!(table.fit_col(0, window, cx));
            assert_eq!(table.col_width(0), Some(px(expected)), "content {content}");
        }
        assert_eq!(table.delegate().fit_calls, [0; 6]);
    });
    // One event for each width that differs from the one before:
    // 100 -> 20, 20 -> 500, 500 -> 40.
    assert_eq!(
        table.take_events(),
        [
            Seen::Widths(vec![px(20.), px(100.)]),
            Seen::Widths(vec![px(500.), px(100.)]),
            Seen::Widths(vec![px(40.), px(100.)]),
        ]
    );
}

#[gpui::test]
fn a_fit_uses_the_table_padding_when_the_column_has_none(cx: &mut TestAppContext) {
    let table = Harness::new(cx, vec![col("a", 100.)]);
    table.update(cx, |table, window, cx| {
        let padding = table.options.size.table_cell_padding();
        table.delegate_mut().fit = Some(px(64.));
        assert!(table.fit_col(0, window, cx));
        let scale = window.scale_factor();
        let device = |length: Pixels| (f32::from(length) * scale).ceil();
        assert_eq!(
            table.col_width(0),
            Some(px((device(px(64.))
                + device(padding.left)
                + device(padding.right))
                / scale))
        );
    });
}

#[gpui::test]
fn col_width_follows_resizes_until_a_refresh(cx: &mut TestAppContext) {
    let table = Harness::new(cx, abcd());
    table.update(cx, |table, window, cx| {
        assert_eq!(table.col_width(3), Some(px(80.)));
        assert_eq!(table.col_width(4), None);
        assert_eq!(table.col_width(usize::MAX), None);

        table.resize_cols(1, px(333.), window, cx);
        assert_eq!(table.col_width(1), Some(px(333.)));

        // The delegate's widths are not read again before a refresh.
        table.delegate_mut().columns[1].width = px(44.);
        table.delegate_mut().columns.truncate(2);
        assert_eq!(table.col_width(1), Some(px(333.)));
        assert_eq!(table.col_width(3), Some(px(80.)));

        table.refresh(cx);
        assert_eq!(widths(table), [px(50.), px(44.)]);
        assert_eq!(table.col_width(2), None);

        table.delegate_mut().columns.clear();
        table.refresh(cx);
        assert_eq!(table.col_width(0), None);
        assert_eq!(table.scrollable_cols(), 0..0);
        assert!(!table.fit_col(0, window, cx));
        assert!(!table.resize_cols(0, px(10.), window, cx));
        table.perform_sort(0, window, cx);
        assert_eq!(table.header_layout.len(), 1);
        assert!(table.header_layout[0].is_empty());
    });
}

#[gpui::test]
fn fixed_columns_split_the_table_into_three_regions(cx: &mut TestAppContext) {
    let table = Harness::new(
        cx,
        vec![
            col("l0", 50.).fixed_left(),
            col("l1", 50.).fixed(ColumnFixed::Left),
            col("s0", 50.),
            col("s1", 50.),
            col("s2", 50.),
            col("r0", 50.).fixed_right(),
        ],
    );
    table.update(cx, |table, _, cx| {
        assert_eq!(table.fixed_cols_count(ColumnFixed::Left), 2);
        assert_eq!(table.fixed_cols_count(ColumnFixed::Right), 1);
        assert_eq!(table.scrollable_cols(), 2..5);
        let sides: Vec<_> = (0..7).map(|ix| table.col_fixed_side(ix)).collect();
        assert_eq!(
            sides,
            [
                Some(ColumnFixed::Left),
                Some(ColumnFixed::Left),
                None,
                None,
                None,
                Some(ColumnFixed::Right),
                Some(ColumnFixed::Right),
            ]
        );

        // Turned off, every column scrolls.
        table.col_fixed = false;
        assert_eq!(table.scrollable_cols(), 0..6);
        assert!((0..6).all(|ix| table.col_fixed_side(ix).is_none()));
        table.col_fixed = true;

        // Every column fixed leaves an empty scrollable range, wherever the
        // split between the sides falls.
        for split in 0..=6 {
            for (ix, column) in table.delegate_mut().columns.iter_mut().enumerate() {
                column.fixed = Some(if ix < split {
                    ColumnFixed::Left
                } else {
                    ColumnFixed::Right
                });
            }
            table.refresh(cx);
            assert_eq!(table.scrollable_cols(), split..split);
        }

        table.delegate_mut().columns.truncate(1);
        table.delegate_mut().columns[0].fixed = Some(ColumnFixed::Right);
        table.refresh(cx);
        assert_eq!(table.scrollable_cols(), 0..0);
        assert_eq!(table.col_fixed_side(0), Some(ColumnFixed::Right));
    });
}

mod layout;
mod pointer;
