// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard selection at the edges of a table: no rows, no columns, columns
//! that cannot be selected, left-fixed columns and selected rows that are
//! past the end of the table.

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, TestAppContext, VisualTestContext, Window, div, px,
};
use isonomic_ui_component::table::{
    Column, DataTable, TableDelegate, TableEvent, TableSelection, TableState,
};

struct Grid {
    rows: usize,
    cols: usize,
    unselectable: Vec<usize>,
    fixed_left: usize,
}

impl TableDelegate for Grid {
    fn columns_count(&self, _: &App) -> usize {
        self.cols
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let column = Column::new(format!("column-{col_ix}"), format!("Column {col_ix}"))
            .width(100.)
            .selectable(!self.unselectable.contains(&col_ix));
        if col_ix < self.fixed_left {
            column.fixed_left()
        } else {
            column
        }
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

struct Harness {
    table: Entity<TableState<Grid>>,
    _subscription: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(400.))
            .h(px(240.))
            .child(DataTable::new(&self.table))
    }
}

type Events = Rc<RefCell<Vec<String>>>;

fn label(event: &TableEvent) -> Option<String> {
    Some(match event {
        TableEvent::SelectRow(row_ix) => format!("row {row_ix}"),
        TableEvent::SelectColumn(col_ix) => format!("col {col_ix}"),
        TableEvent::SelectCell(row_ix, col_ix) => format!("cell {row_ix},{col_ix}"),
        TableEvent::ClearSelection => "clear".to_string(),
        _ => return None,
    })
}

/// Opens a focused, drawn table and records the selection events it emits.
fn open(
    cx: &mut TestAppContext,
    grid: Grid,
    configure: impl FnOnce(TableState<Grid>) -> TableState<Grid> + 'static,
) -> (Entity<TableState<Grid>>, Events, &mut VisualTestContext) {
    cx.update(isonomic_ui_component::init);
    let events = Events::default();
    let recorded = events.clone();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let table = cx.new(|cx| configure(TableState::new(grid, window, cx)));
        let subscription = cx.subscribe(&table, move |_, _, event: &TableEvent, _| {
            recorded.borrow_mut().extend(label(event));
        });
        Harness {
            table,
            _subscription: subscription,
        }
    });
    let table = view.read_with(cx, |view, _| view.table.clone());
    cx.update(|window, cx| {
        let handle = table.focus_handle(cx);
        window.focus(&handle, cx);
    });
    draw(cx);
    (table, events, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Presses `key` and returns the selection it leaves.
fn press(
    key: &str,
    table: &Entity<TableState<Grid>>,
    cx: &mut VisualTestContext,
) -> TableSelection {
    cx.simulate_keystrokes(key);
    draw(cx);
    table.read_with(cx, |table, _| table.selection())
}

fn take(events: &Events) -> Vec<String> {
    std::mem::take(&mut *events.borrow_mut())
}

fn grid(rows: usize, cols: usize) -> Grid {
    Grid {
        rows,
        cols,
        unselectable: Vec::new(),
        fixed_left: 0,
    }
}

#[gpui::test]
fn page_up_selects_nothing_in_a_table_without_rows(cx: &mut TestAppContext) {
    for cell_selectable in [false, true] {
        let (table, events, cx) = open(cx, grid(0, 2), move |table| {
            table.cell_selectable(cell_selectable)
        });
        assert_eq!(press("pagedown", &table, cx), TableSelection::None);
        assert_eq!(press("pageup", &table, cx), TableSelection::None);
        assert_eq!(take(&events), Vec::<String>::new());
    }
}

#[gpui::test]
fn keys_select_no_column_when_columns_are_not_selectable(cx: &mut TestAppContext) {
    let (table, events, cx) = open(cx, grid(3, 3), |table| table.col_selectable(false));
    for key in ["right", "left"] {
        assert_eq!(press(key, &table, cx), TableSelection::None, "`{key}`");
    }
    assert_eq!(take(&events), Vec::<String>::new());
}

#[gpui::test]
fn home_end_select_no_column_when_nothing_is_selectable(cx: &mut TestAppContext) {
    let (table, events, cx) = open(cx, grid(3, 3), |table| {
        table.col_selectable(false).row_selectable(false)
    });
    for key in ["home", "end"] {
        assert_eq!(press(key, &table, cx), TableSelection::None, "`{key}`");
    }
    assert_eq!(take(&events), Vec::<String>::new());
}

#[gpui::test]
fn keys_select_no_column_in_a_table_without_columns(cx: &mut TestAppContext) {
    for cell_selectable in [false, true] {
        let (table, events, cx) = open(cx, grid(3, 0), move |table| {
            table.cell_selectable(cell_selectable)
        });
        for key in ["right", "left"] {
            assert_eq!(press(key, &table, cx), TableSelection::None, "`{key}`");
        }
        assert_eq!(take(&events), Vec::<String>::new());
    }
}

#[gpui::test]
fn scrolling_to_a_left_fixed_column_keeps_the_offset(cx: &mut TestAppContext) {
    let shape = Grid {
        fixed_left: 1,
        ..grid(3, 10)
    };
    let (table, _, cx) = open(cx, shape, |table| table.cell_selectable(true));
    let offset_x = |cx: &mut VisualTestContext| {
        table.read_with(cx, |table, _| table.horizontal_scroll_handle.offset().x)
    };
    table.update(cx, |table, cx| table.scroll_to_col(9, cx));
    draw(cx);
    let at_last = offset_x(cx);
    assert!(at_last < px(0.), "{at_last:?}");
    table.update(cx, |table, cx| table.scroll_to_col(0, cx));
    draw(cx);
    assert_eq!(offset_x(cx), at_last);

    // Selecting the pinned column, or a cell in it, keeps the offset too.
    table.update(cx, |table, cx| table.set_selected_col(0, cx));
    draw(cx);
    assert_eq!(offset_x(cx), at_last);
    table.update(cx, |table, cx| table.set_selected_cell(1, 0, cx));
    draw(cx);
    assert_eq!(offset_x(cx), at_last);

    // The first scrollable column still scrolls back to the start.
    table.update(cx, |table, cx| table.scroll_to_col(1, cx));
    draw(cx);
    assert_eq!(offset_x(cx), px(0.));
}

#[gpui::test]
fn column_keys_skip_a_column_that_is_not_selectable(cx: &mut TestAppContext) {
    let shape = Grid {
        unselectable: vec![1],
        ..grid(3, 3)
    };
    let (table, events, cx) = open(cx, shape, |table| table);
    table.update(cx, |table, cx| table.set_selected_col(0, cx));
    take(&events);
    assert_eq!(press("right", &table, cx), TableSelection::Column(2));
    assert_eq!(press("left", &table, cx), TableSelection::Column(0));
    assert_eq!(take(&events), ["col 2", "col 0"]);

    // Home and End go to the first and last selectable columns.
    let shape = Grid {
        unselectable: vec![0, 3],
        ..grid(3, 4)
    };
    let (table, _, cx) = open(cx, shape, |table| table.row_selectable(false));
    assert_eq!(press("home", &table, cx), TableSelection::Column(1));
    assert_eq!(press("end", &table, cx), TableSelection::Column(2));
}

#[gpui::test]
fn column_keys_stop_before_a_column_that_is_not_selectable(cx: &mut TestAppContext) {
    let shape = Grid {
        unselectable: vec![0, 3],
        ..grid(3, 4)
    };
    let (table, _, cx) = open(cx, shape, |table| table.loop_selection(false));
    table.update(cx, |table, cx| table.set_selected_col(1, cx));
    assert_eq!(press("right", &table, cx), TableSelection::Column(2));
    assert_eq!(press("right", &table, cx), TableSelection::Column(2));
    assert_eq!(press("left", &table, cx), TableSelection::Column(1));
    assert_eq!(press("left", &table, cx), TableSelection::Column(1));
}

#[gpui::test]
fn no_column_is_selected_when_none_is_selectable(cx: &mut TestAppContext) {
    let shape = Grid {
        unselectable: vec![0, 1, 2],
        ..grid(3, 3)
    };
    let (table, events, cx) = open(cx, shape, |table| table.row_selectable(false));
    for key in ["right", "left", "home", "end"] {
        assert_eq!(press(key, &table, cx), TableSelection::None, "`{key}`");
    }
    assert_eq!(take(&events), Vec::<String>::new());
}

#[gpui::test]
fn cell_keys_skip_a_column_that_is_not_selectable(cx: &mut TestAppContext) {
    let shape = Grid {
        unselectable: vec![1],
        ..grid(3, 3)
    };
    let (table, _, cx) = open(cx, shape, |table| table.cell_selectable(true));
    table.update(cx, |table, cx| table.set_selected_cell(0, 0, cx));
    assert_eq!(press("right", &table, cx), TableSelection::Cell(0, 2));
    assert_eq!(press("left", &table, cx), TableSelection::Cell(0, 0));

    let shape = Grid {
        unselectable: vec![0, 3],
        ..grid(3, 4)
    };
    let (table, _, cx) = open(cx, shape, |table| {
        table.cell_selectable(true).loop_selection(false)
    });
    table.update(cx, |table, cx| table.set_selected_cell(1, 2, cx));
    assert_eq!(press("right", &table, cx), TableSelection::Cell(1, 2));
    assert_eq!(press("home", &table, cx), TableSelection::Cell(1, 1));
    assert_eq!(press("left", &table, cx), TableSelection::Cell(1, 1));
    assert_eq!(press("end", &table, cx), TableSelection::Cell(1, 2));
}

#[gpui::test]
fn keys_bring_a_stale_row_back_into_the_table(cx: &mut TestAppContext) {
    for loop_selection in [false, true] {
        let (table, events, cx) = open(cx, grid(200, 2), move |table| {
            table.loop_selection(loop_selection)
        });
        for key in ["up", "down", "pageup", "pagedown"] {
            table.update(cx, |table, cx| {
                table.delegate_mut().rows = 200;
                table.set_selected_row(50, cx);
                table.delegate_mut().rows = 3;
                table.refresh(cx);
            });
            draw(cx);
            take(&events);
            let selection = press(key, &table, cx);
            assert!(
                matches!(selection, TableSelection::Row(row) if row < 3),
                "`{key}` (loop_selection: {loop_selection}): {selection:?}"
            );
            for event in take(&events) {
                assert!(
                    ["row 0", "row 1", "row 2"].contains(&event.as_str()),
                    "`{key}` (loop_selection: {loop_selection}): {event}"
                );
            }
        }
    }
}

#[gpui::test]
fn cell_keys_bring_a_stale_row_back_into_the_table(cx: &mut TestAppContext) {
    let (table, _, cx) = open(cx, grid(3, 2), |table| {
        table.cell_selectable(true).loop_selection(false)
    });
    for key in ["up", "down", "pageup", "pagedown"] {
        table.update(cx, |table, cx| table.set_selected_cell(50, 1, cx));
        let selection = press(key, &table, cx);
        assert!(
            matches!(selection, TableSelection::Cell(row, 1) if row < 3),
            "`{key}`: {selection:?}"
        );
    }
}

#[gpui::test]
fn page_down_from_the_largest_row_index_does_not_panic(cx: &mut TestAppContext) {
    let (table, _, cx) = open(cx, grid(3, 2), |table| table.cell_selectable(true));
    table.update(cx, |table, cx| table.set_selected_row(usize::MAX, cx));
    assert_eq!(press("pagedown", &table, cx), TableSelection::Row(2));
    table.update(cx, |table, cx| table.set_selected_cell(usize::MAX, 1, cx));
    assert_eq!(press("pagedown", &table, cx), TableSelection::Cell(2, 1));
}
