// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table's arrow, Home/End and Page keys only ever select a row, column
//! or cell that exists and can be selected.

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

use gpui::{
    App, AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use isonomic_ui_component::table::{Column, DataTable, TableDelegate, TableSelection, TableState};

struct Grid {
    rows: usize,
    cols: usize,
    unselectable: Vec<usize>,
}

impl TableDelegate for Grid {
    fn columns_count(&self, _: &App) -> usize {
        self.cols
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("column-{col_ix}"), format!("Column {col_ix}"))
            .width(100.)
            .selectable(!self.unselectable.contains(&col_ix))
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

struct Harness(Entity<TableState<Grid>>);

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).h(px(240.)).child(DataTable::new(&self.0))
    }
}

fn open(
    cx: &mut TestAppContext,
    grid: Grid,
    configure: impl FnOnce(TableState<Grid>) -> TableState<Grid> + 'static,
) -> (Entity<TableState<Grid>>, &mut VisualTestContext) {
    cx.update(isonomic_ui_component::init);
    let (view, cx) = cx.add_window_view(move |window, cx| {
        Harness(cx.new(|cx| configure(TableState::new(grid, window, cx))))
    });
    let table = view.read_with(cx, |view, _| view.0.clone());
    cx.update(|window, cx| {
        let handle = table.focus_handle(cx);
        window.focus(&handle, cx);
    });
    draw(cx);
    (table, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn press(
    key: &str,
    table: &Entity<TableState<Grid>>,
    cx: &mut VisualTestContext,
) -> TableSelection {
    cx.simulate_keystrokes(key);
    draw(cx);
    table.read_with(cx, |table, _| table.selection())
}

fn grid(rows: usize, cols: usize) -> Grid {
    Grid {
        rows,
        cols,
        unselectable: Vec::new(),
    }
}

#[gpui::test]
fn page_up_selects_nothing_in_a_table_without_rows(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(0, 2), |table| table);
    assert_eq!(press("pagedown", &table, cx), TableSelection::None);
    assert_eq!(press("pageup", &table, cx), TableSelection::None);
}

#[gpui::test]
fn column_keys_select_nothing_when_columns_are_not_selectable(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(3, 3), |table| table.col_selectable(false));
    for key in ["right", "left"] {
        assert_eq!(press(key, &table, cx), TableSelection::None, "`{key}`");
    }
}

#[gpui::test]
fn home_end_select_nothing_when_nothing_is_selectable(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(3, 3), |table| {
        table.col_selectable(false).row_selectable(false)
    });
    for key in ["home", "end"] {
        assert_eq!(press(key, &table, cx), TableSelection::None, "`{key}`");
    }
}

#[gpui::test]
fn column_keys_select_nothing_in_a_table_without_columns(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(3, 0), |table| table);
    for key in ["right", "left"] {
        assert_eq!(press(key, &table, cx), TableSelection::None, "`{key}`");
    }
}

#[gpui::test]
fn column_keys_skip_a_column_that_is_not_selectable(cx: &mut TestAppContext) {
    let grid = Grid {
        unselectable: vec![1],
        ..grid(3, 3)
    };
    let (table, cx) = open(cx, grid, |table| table);
    table.update(cx, |table, cx| table.set_selected_col(0, cx));
    assert_eq!(press("right", &table, cx), TableSelection::Column(2));
    assert_eq!(press("left", &table, cx), TableSelection::Column(0));
    // Wrapping skips it too.
    assert_eq!(press("left", &table, cx), TableSelection::Column(2));
}

#[gpui::test]
fn home_end_skip_columns_that_are_not_selectable(cx: &mut TestAppContext) {
    let grid = Grid {
        unselectable: vec![0, 3],
        ..grid(3, 4)
    };
    let (table, cx) = open(cx, grid, |table| table.row_selectable(false));
    assert_eq!(press("home", &table, cx), TableSelection::Column(1));
    assert_eq!(press("end", &table, cx), TableSelection::Column(2));
}

#[gpui::test]
fn cell_keys_skip_a_column_that_is_not_selectable(cx: &mut TestAppContext) {
    let grid = Grid {
        unselectable: vec![1],
        ..grid(3, 3)
    };
    let (table, cx) = open(cx, grid, |table| {
        table.cell_selectable(true).loop_selection(false)
    });
    table.update(cx, |table, cx| table.set_selected_cell(0, 0, cx));
    assert_eq!(press("right", &table, cx), TableSelection::Cell(0, 2));
    assert_eq!(press("right", &table, cx), TableSelection::Cell(0, 2));
    assert_eq!(press("left", &table, cx), TableSelection::Cell(0, 0));
}

#[gpui::test]
fn a_column_key_with_no_other_selectable_column_keeps_the_selection(cx: &mut TestAppContext) {
    let grid = Grid {
        unselectable: vec![1, 2],
        ..grid(3, 3)
    };
    let (table, cx) = open(cx, grid, |table| table);
    table.update(cx, |table, cx| table.set_selected_col(0, cx));
    for key in ["right", "left", "home", "end"] {
        assert_eq!(press(key, &table, cx), TableSelection::Column(0), "`{key}`");
    }
}

#[gpui::test]
fn row_keys_bring_a_stale_row_back_into_the_table(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(200, 2), |table| table.loop_selection(false));
    table.update(cx, |table, cx| {
        table.set_selected_row(50, cx);
        table.delegate_mut().rows = 3;
        table.refresh(cx);
    });
    draw(cx);
    let up = press("up", &table, cx);
    let down = press("down", &table, cx);
    // Row 50 counts as the last row, 2: Up goes to 1, Down back to 2.
    assert_eq!(up, TableSelection::Row(1));
    assert_eq!(down, TableSelection::Row(2));
}

#[gpui::test]
fn page_down_from_the_largest_row_index_does_not_panic(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(3, 2), |table| table);
    table.update(cx, |table, cx| table.set_selected_row(usize::MAX, cx));
    assert_eq!(press("pagedown", &table, cx), TableSelection::Row(2));
}

#[gpui::test]
fn cell_keys_bring_a_stale_cell_back_into_the_table(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(3, 3), |table| {
        table.cell_selectable(true).loop_selection(false)
    });
    table.update(cx, |table, cx| table.set_selected_cell(usize::MAX, 50, cx));
    assert_eq!(press("pagedown", &table, cx), TableSelection::Cell(2, 2));
    table.update(cx, |table, cx| table.set_selected_cell(50, 50, cx));
    assert_eq!(press("up", &table, cx), TableSelection::Cell(1, 2));
    table.update(cx, |table, cx| table.set_selected_cell(50, 50, cx));
    assert_eq!(press("left", &table, cx), TableSelection::Cell(2, 1));
}

#[gpui::test]
fn row_keys_keep_a_stale_cell_out_of_a_column_that_is_not_selectable(cx: &mut TestAppContext) {
    let grid = Grid {
        unselectable: vec![2],
        ..grid(3, 3)
    };
    let (table, cx) = open(cx, grid, |table| table.cell_selectable(true));
    for key in ["down", "up", "pagedown", "pageup"] {
        table.update(cx, |table, cx| table.set_selected_cell(0, 5, cx));
        assert!(
            matches!(press(key, &table, cx), TableSelection::Cell(_, 1)),
            "`{key}`"
        );
    }
}

#[gpui::test]
fn left_from_nothing_starts_on_a_selectable_column(cx: &mut TestAppContext) {
    let grid = Grid {
        unselectable: vec![0],
        ..grid(3, 3)
    };
    let (table, cx) = open(cx, grid, |table| table.loop_selection(false));
    assert_eq!(press("left", &table, cx), TableSelection::Column(1));
}

#[gpui::test]
fn cell_column_keys_bring_a_stale_row_back_into_the_table(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(3, 3), |table| {
        table.cell_selectable(true).loop_selection(false)
    });
    for (key, want) in [
        ("right", TableSelection::Cell(2, 2)),
        ("left", TableSelection::Cell(2, 0)),
        ("home", TableSelection::Cell(2, 0)),
        ("end", TableSelection::Cell(2, 2)),
    ] {
        table.update(cx, |table, cx| table.set_selected_cell(50, 1, cx));
        assert_eq!(press(key, &table, cx), want, "`{key}`");
    }
}

#[gpui::test]
fn cell_row_keys_bring_a_stale_column_back_into_the_table(cx: &mut TestAppContext) {
    let (table, cx) = open(cx, grid(3, 3), |table| {
        table.cell_selectable(true).loop_selection(false)
    });
    for (key, want) in [
        ("up", TableSelection::Cell(0, 2)),
        ("down", TableSelection::Cell(2, 2)),
        ("pageup", TableSelection::Cell(0, 2)),
        ("pagedown", TableSelection::Cell(2, 2)),
    ] {
        table.update(cx, |table, cx| table.set_selected_cell(1, 50, cx));
        assert_eq!(press(key, &table, cx), want, "`{key}`");
    }
}

#[gpui::test]
fn right_from_an_unselectable_last_column_does_not_move_left(cx: &mut TestAppContext) {
    let grid = Grid {
        unselectable: vec![3],
        ..grid(3, 4)
    };
    let (table, cx) = open(cx, grid, |table| {
        table.cell_selectable(true).loop_selection(false)
    });
    table.update(cx, |table, cx| table.set_selected_cell(1, 3, cx));
    assert_eq!(press("right", &table, cx), TableSelection::Cell(1, 3));
    // Left still moves left, onto the nearest column that can be selected.
    assert_eq!(press("left", &table, cx), TableSelection::Cell(1, 2));
}
