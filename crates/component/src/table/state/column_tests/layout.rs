// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fixed columns, drag gaps and the header layout.

use super::*;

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

/// Lay the columns out left to right from `x = 0`, as a draw would.
fn place_columns(table: &mut State) {
    let mut left = px(0.);
    for group in table.col_groups.iter_mut() {
        group.bounds = Bounds::new(gpui::point(left, px(0.)), gpui::size(group.width, px(30.)));
        left += group.width;
    }
}

#[gpui::test]
fn a_drag_gap_is_the_boundary_nearest_the_pointer(cx: &mut TestAppContext) {
    // Four 100px columns: boundaries at 0, 100, 200, 300 and 400.
    let table = Harness::new(cx, (0..4).map(|_| col("c", 100.)).collect());
    table.update(cx, |table, _, _| {
        place_columns(table);
        let gap = |x: f32, drag: usize| table.drag_gap_at(px(x), drag);

        // Dragging the first column: the gaps on either side of it are no move.
        assert_eq!(gap(0., 0), None);
        assert_eq!(gap(149., 0), None);
        assert_eq!(gap(150., 0), Some(2));
        assert_eq!(gap(249., 0), Some(2));
        assert_eq!(gap(250., 0), Some(3));
        assert_eq!(gap(350., 0), Some(4));
        assert_eq!(gap(10_000., 0), Some(4));

        // Dragging the last column.
        assert_eq!(gap(-10_000., 3), Some(0));
        assert_eq!(gap(49., 3), Some(0));
        assert_eq!(gap(50., 3), Some(1));
        assert_eq!(gap(250., 3), None);
        assert_eq!(gap(10_000., 3), None);

        // A column in the middle.
        assert_eq!(gap(0., 2), Some(0));
        assert_eq!(gap(150., 2), None);
        assert_eq!(gap(349., 2), None);
        assert_eq!(gap(350., 2), Some(4));
    });
}

#[gpui::test]
fn a_drag_gap_never_crosses_a_fixed_region(cx: &mut TestAppContext) {
    let table = Harness::new(
        cx,
        vec![
            col("l0", 100.).fixed_left(),
            col("l1", 100.).fixed_left(),
            col("s0", 100.),
            col("s1", 100.),
            col("r0", 100.).fixed_right(),
            col("r1", 100.).fixed_right(),
        ],
    );
    table.update(cx, |table, _, _| {
        place_columns(table);
        table.fixed_head_cols_bounds =
            Bounds::new(gpui::point(px(0.), px(0.)), gpui::size(px(200.), px(30.)));
        table.fixed_right_head_cols_bounds =
            Bounds::new(gpui::point(px(400.), px(0.)), gpui::size(px(200.), px(30.)));
        let gap = |x: f32, drag: usize| table.drag_gap_at(px(x), drag);

        // Within the left region.
        assert_eq!(gap(160., 0), Some(2));
        assert_eq!(gap(10., 1), Some(0));
        // Within the right region.
        assert_eq!(gap(560., 4), Some(6));
        assert_eq!(gap(410., 5), Some(4));
        // Within the scrollable region.
        assert_eq!(gap(360., 2), Some(4));
        assert_eq!(gap(210., 3), Some(2));

        // Out of the column's own region there is no gap at all.
        for x in [210., 399., 400., 590.] {
            assert_eq!(gap(x, 0), None, "left column at {x}");
            assert_eq!(gap(x, 1), None, "left column at {x}");
        }
        for x in [0., 199., 400., 590.] {
            assert_eq!(gap(x, 2), None, "scrollable column at {x}");
            assert_eq!(gap(x, 3), None, "scrollable column at {x}");
        }
        for x in [0., 199., 200., 399.] {
            assert_eq!(gap(x, 4), None, "right column at {x}");
            assert_eq!(gap(x, 5), None, "right column at {x}");
        }
    });
}

#[gpui::test]
fn group_headers_span_the_widths_of_their_columns(cx: &mut TestAppContext) {
    let table = Harness::with_groups(
        cx,
        abcd(),
        Some(vec![
            vec![ColumnGroup::new("all", 4)],
            vec![
                ColumnGroup::new("ab", 2),
                ColumnGroup::new("none", 0),
                ColumnGroup::new("c", 1),
                // Spans past the last column count only the columns there are.
                ColumnGroup::new("d and more", 5),
                ColumnGroup::new("beyond", 2),
            ],
        ]),
    );
    table.update(cx, |table, window, cx| {
        assert_eq!(table.header_layout.len(), 3);
        assert_eq!(header_widths(table, 0), [px(260.)]);
        assert_eq!(
            header_widths(table, 1),
            [px(110.), px(0.), px(70.), px(80.), px(0.)]
        );
        assert_eq!(
            header_widths(table, 2),
            [px(50.), px(60.), px(70.), px(80.)]
        );
        let starts: Vec<_> = table.header_layout[1]
            .iter()
            .map(|cell| cell.start_leaf_col_ix)
            .collect();
        assert_eq!(starts, [0, 2, 2, 3, 8]);
        assert_eq!(table.header_band_height(), table.header_row_height() * 3.);

        // A resize and a fit both carry through to the groups above.
        assert!(table.resize_cols(1, px(100.), window, cx));
        assert_eq!(header_widths(table, 0), [px(300.)]);
        assert_eq!(header_widths(table, 1)[0], px(150.));
        table.delegate_mut().columns[2].paddings = Some(gpui::Edges::all(px(0.)));
        table.refresh(cx);
        assert_eq!(header_widths(table, 0), [px(260.)]);
        table.delegate_mut().fit = Some(px(30.));
        assert!(table.fit_col(2, window, cx));
        assert_eq!(header_widths(table, 0), [px(220.)]);
        assert_eq!(header_widths(table, 1)[2], px(30.));
    });
}

#[gpui::test]
fn the_header_layout_follows_the_delegate_only_when_refreshed(cx: &mut TestAppContext) {
    let table = Harness::new(cx, abcd());
    table.update(cx, |table, _, cx| {
        assert_eq!(table.header_layout.len(), 1);

        table.delegate_mut().groups = Some(vec![vec![
            ColumnGroup::new("ab", 2),
            ColumnGroup::new("cd", 2),
        ]]);
        assert_eq!(table.header_layout.len(), 1);
        table.refresh_header_layout(cx);
        assert_eq!(table.header_layout.len(), 2);
        assert_eq!(header_widths(table, 0), [px(110.), px(150.)]);
        let labels: Vec<_> = table.header_layout[0]
            .iter()
            .map(|cell| cell.label.to_string())
            .collect();
        assert_eq!(labels, ["ab", "cd"]);

        // A header-only refresh does not read the columns again.
        table.delegate_mut().columns[0].width = px(500.);
        table.refresh_header_layout(cx);
        assert_eq!(header_widths(table, 0), [px(110.), px(150.)]);
        table.refresh(cx);
        assert_eq!(header_widths(table, 0), [px(560.), px(150.)]);

        // Rows with no groups, and no rows at all, still leave the leaf row.
        table.delegate_mut().groups = Some(vec![vec![], vec![]]);
        table.refresh_header_layout(cx);
        assert_eq!(table.header_layout.len(), 3);
        assert!(table.header_layout[0].is_empty());
        table.delegate_mut().groups = Some(vec![]);
        table.refresh_header_layout(cx);
        assert_eq!(table.header_layout.len(), 1);
        table.delegate_mut().groups = None;
        table.refresh_header_layout(cx);
        assert_eq!(table.header_layout.len(), 1);
        assert_eq!(table.header_layout[0].len(), 4);
    });
}
