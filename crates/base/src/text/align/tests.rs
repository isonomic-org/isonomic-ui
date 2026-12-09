// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use gpui::px;

use super::*;

#[test]
fn start_and_end_follow_the_direction() {
    let ltr = LayoutDirection::Ltr;
    let rtl = LayoutDirection::Rtl;
    assert_eq!(ParagraphAlign::Start.resolve(ltr), RowAlign::Left);
    assert_eq!(ParagraphAlign::Start.resolve(rtl), RowAlign::Right);
    assert_eq!(ParagraphAlign::End.resolve(ltr), RowAlign::Right);
    assert_eq!(ParagraphAlign::End.resolve(rtl), RowAlign::Left);
    assert_eq!(ParagraphAlign::Center.resolve(rtl), RowAlign::Center);
    assert_eq!(
        ParagraphAlign::Justify.resolve(rtl),
        RowAlign::Justify { rest_right: true }
    );
}

#[test]
fn stretched_spaces_map_both_ways() {
    // Two spaces at 10..14 and 30..34, each drawn 6 wider.
    let row = RowShift {
        offset: px(2.),
        extra: px(6.),
        gaps: vec![(px(10.), px(4.)), (px(30.), px(4.))],
        ..RowShift::default()
    };
    assert_eq!(row.x(px(0.)), px(2.));
    assert_eq!(row.x(px(10.)), px(12.));
    // The space's far edge, and everything after it, moves by one extra.
    assert_eq!(row.x(px(14.)), px(22.));
    assert_eq!(row.x(px(30.)), px(38.));
    assert_eq!(row.x(px(34.)), px(48.));
    assert_eq!(row.x(px(40.)), px(54.));
    for rx in [0., 5., 10., 12., 14., 20., 30., 31., 34., 50.] {
        assert_eq!(row.layout_x(row.x(px(rx))), px(rx), "at {rx}");
    }
    // Halfway across a widened space is halfway across the space.
    assert_eq!(row.layout_x(px(17.)), px(12.));
}
