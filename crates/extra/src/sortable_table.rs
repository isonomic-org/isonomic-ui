// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sortable table: rows under headers that sort when clicked, with row selection, a totals row and a quiet empty state.
//!
//! Clicking a header sorts by it; [`next_sort`] runs a column down, then up,
//! then back to the rows' own order, and the header says which way it runs.
//! Numbers sort as numbers and line up on the right in mono figures. Rows
//! are 40px tall and striped, and fill with the selection tint when picked.
//! With selection on, a box at the start of each row picks it and the
//! header's box picks the rows on the page. Numeric columns can be totalled
//! in a footer row, over the selection when there is one.
//!
//! Opt-in data table parts: a title, which frames the table as a card with
//! the row count and Copy as CSV in its header; a filter field over the rows
//! that matches any cell; a banner that slides in over the rows while any
//! are selected, with Clear and bulk actions; and pages of a set size with a
//! range and a pager underneath. Copy as CSV copies the selected rows (or
//! every row the filter leaves) with their headings.

use std::{cmp::Ordering, rc::Rc};

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::{MotionReveal, PressableExt as _, transition};
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    clipboard::Clipboard,
    h_flex,
    input::{Input, InputState},
    look,
    rolling_number::RollingNumber,
    v_flex,
};
use isonomic_ui::{
    AnyElement, App, AppContext as _, Div, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px, transparent_black,
};

use crate::common::{ease_out, icon_tile, over, panel, resting_shadow, shell, shell_header};

/// Row height, from the cell's 10px padding around a 20px line.
const ROW_HEIGHT: f32 = 40.;
/// Header height: 8px padding around a 20px line.
const HEAD_HEIGHT: f32 = 36.;
/// The selection box's column.
const BOX_WIDTH: f32 = 36.;

/// A column.
#[derive(Debug, Clone, PartialEq)]
pub struct TableColumn {
    /// Its heading.
    pub title: SharedString,
    /// Whether its cells are numbers.
    pub numeric: bool,
    /// Whether the footer totals it.
    pub total: bool,
    /// Its width in pixels; `None` shares what's left.
    pub width: Option<f32>,
}

impl TableColumn {
    /// A text column that shares the space.
    pub fn text(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            numeric: false,
            total: false,
            width: None,
        }
    }

    /// A number column, 110 pixels wide.
    pub fn number(title: impl Into<SharedString>) -> Self {
        Self {
            numeric: true,
            width: Some(110.),
            ..Self::text(title)
        }
    }

    /// Total it in the footer.
    pub fn totalled(mut self) -> Self {
        self.total = true;
        self
    }

    /// Set its width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

/// A row: its id, the text shown in each cell, and each cell's number for sorting and totals.
#[derive(Debug, Clone, PartialEq)]
pub struct TableRow {
    /// Identifies it.
    pub id: SharedString,
    /// Text per cell.
    pub cells: Vec<SharedString>,
    /// Number per cell, where the cell is a number.
    pub values: Vec<Option<f64>>,
}

impl TableRow {
    /// Create a row from its cells; cells that read as numbers (with $ , and %) get values.
    pub fn new(id: impl Into<SharedString>, cells: Vec<&str>) -> Self {
        let values = cells.iter().map(|c| read_number(c)).collect();
        Self {
            id: id.into(),
            cells: cells
                .into_iter()
                .map(|c| SharedString::from(c.to_string()))
                .collect(),
            values,
        }
    }
}

/// Read a number from text such as "$1,240.50", "-12%" or "(80)".
pub fn read_number(text: &str) -> Option<f64> {
    let negative = text.trim().starts_with('(') && text.trim().ends_with(')');
    let cleaned: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    let value: f64 = cleaned.parse().ok()?;
    Some(if negative { -value } else { value })
}

/// The rows' order for a sort by column `col`, ascending or not.
pub fn sorted_order(rows: &[TableRow], col: usize, ascending: bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|a, b| {
        let (ra, rb) = (&rows[*a], &rows[*b]);
        let by = match (
            ra.values.get(col).copied().flatten(),
            rb.values.get(col).copied().flatten(),
        ) {
            (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
            _ => ra
                .cells
                .get(col)
                .map(|c| c.to_lowercase())
                .cmp(&rb.cells.get(col).map(|c| c.to_lowercase())),
        };
        if ascending { by } else { by.reverse() }
    });
    order
}

/// The sort after a press on column `col`'s header: a new column runs
/// down first, then up, then back to the rows' own order.
pub fn next_sort(current: Option<(usize, bool)>, col: usize) -> Option<(usize, bool)> {
    match current {
        Some((c, false)) if c == col => Some((col, true)),
        Some((c, true)) if c == col => None,
        _ => Some((col, false)),
    }
}

/// Whether a row has a cell containing every word of the filter, ignoring
/// case.
pub fn row_matches(row: &TableRow, query: &str) -> bool {
    let query = query.to_lowercase();
    query.split_whitespace().all(|word| {
        row.cells
            .iter()
            .any(|cell| cell.to_lowercase().contains(word))
    })
}

/// The rows on a page: the start and end of the slice, and how many pages
/// there are. `page` counts from 0 and is kept within the pages.
pub fn page_slice(rows: usize, size: usize, page: usize) -> (usize, usize, usize) {
    let size = size.max(1);
    let pages = rows.div_ceil(size).max(1);
    let page = page.min(pages - 1);
    let start = page * size;
    (start, (start + size).min(rows), pages)
}

/// The selection after the header's box is pressed: the page's rows join
/// it, or leave it when every one of them was already in.
pub fn toggle_page(selected: &[SharedString], page: &[SharedString]) -> Vec<SharedString> {
    let all = !page.is_empty() && page.iter().all(|id| selected.contains(id));
    if all {
        selected
            .iter()
            .filter(|id| !page.contains(id))
            .cloned()
            .collect()
    } else {
        let mut next = selected.to_vec();
        next.extend(page.iter().filter(|id| !selected.contains(id)).cloned());
        next
    }
}

/// Write rows as comma-separated values under their headings. A cell with a
/// comma, quote or line break is quoted, with quotes doubled.
pub fn to_csv(columns: &[TableColumn], rows: &[&TableRow]) -> String {
    fn field(text: &str) -> String {
        if text.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text.to_string()
        }
    }
    let mut out = columns
        .iter()
        .map(|c| field(&c.title))
        .collect::<Vec<_>>()
        .join(",");
    for row in rows {
        out.push('\n');
        out.push_str(
            &row.cells
                .iter()
                .map(|c| field(c))
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    out
}

/// The words under the table, spoken: which rows show of how many.
pub fn range_words(start: usize, end: usize, shown: usize, total: usize) -> String {
    let of = if shown == total {
        format!("{total}")
    } else {
        format!("{shown} matching ({total} in all)")
    };
    if shown == 0 {
        format!("No rows of {total}")
    } else {
        format!("Rows {}\u{2013}{end} of {of}", start + 1)
    }
}

/// The range in the footer, shown: "1–6 of 9", or "0–0 of 0" when no rows
/// are left.
pub fn range_label(start: usize, end: usize, shown: usize) -> String {
    let from = if shown == 0 { 0 } else { start + 1 };
    format!("{from}\u{2013}{end} of {shown}")
}

/// What the live region says after a filter or sort.
pub fn status_words(rows: usize, sort: Option<(&str, bool)>) -> String {
    let count = format!("{rows} {}", if rows == 1 { "row" } else { "rows" });
    match sort {
        Some((title, ascending)) => format!(
            "{count}, sorted by {title} {}",
            if ascending { "ascending" } else { "descending" }
        ),
        None => count,
    }
}

type CopyHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type SortHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type SelectHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type BulkHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// A table that sorts, selects and totals.
#[derive(IntoElement)]
pub struct SortableTable {
    id: ElementId,
    style: StyleRefinement,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    sort: Option<(usize, bool)>,
    selected: Vec<SharedString>,
    empty: SharedString,
    on_sort: Option<SortHandler>,
    on_select: Option<SelectHandler>,
    filter: Option<SharedString>,
    page_size: Option<usize>,
    copy: bool,
    on_copy: Option<CopyHandler>,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    bulk: Vec<(SharedString, BulkHandler)>,
}

#[derive(Default)]
struct TableState {
    page: usize,
    query: String,
    /// The count the banner last showed, kept while it slides away.
    banner_count: usize,
}

impl SortableTable {
    /// Create a table.
    pub fn new(id: impl Into<ElementId>, columns: Vec<TableColumn>, rows: Vec<TableRow>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            columns,
            rows,
            sort: None,
            selected: Vec::new(),
            empty: "Nothing to show.".into(),
            on_sort: None,
            on_select: None,
            filter: None,
            page_size: None,
            copy: false,
            on_copy: None,
            title: None,
            subtitle: None,
            bulk: Vec::new(),
        }
    }

    /// Frame the table as a card under this title, with the row count and
    /// Copy as CSV in the header and the range and pager in its footer.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A line under the card's title in place of the row count.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// A button in the selection banner, run with the selected rows.
    pub fn bulk_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.bulk.push((label.into(), Rc::new(handler)));
        self
    }

    /// Show a filter field over the rows, with this placeholder.
    pub fn filterable(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.filter = Some(placeholder.into());
        self
    }

    /// Show this many rows a page, with a pager underneath.
    pub fn page_size(mut self, rows: usize) -> Self {
        self.page_size = Some(rows.max(1));
        self
    }

    /// Offer Copy as CSV: the selected rows, or every row the filter leaves.
    pub fn copyable(mut self) -> Self {
        self.copy = true;
        self
    }

    /// Run with the text copied as CSV.
    pub fn on_copy(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.copy = true;
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Sort by a column, ascending or not.
    pub fn sort(mut self, sort: Option<(usize, bool)>) -> Self {
        self.sort = sort;
        self
    }

    /// The selected rows.
    pub fn selected(mut self, ids: Vec<SharedString>) -> Self {
        self.selected = ids;
        self
    }

    /// Words for an empty table.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    /// Run with the column whose header was clicked.
    pub fn on_sort(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    /// Run with the new selection. Turns on the selection boxes.
    pub fn on_select(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for SortableTable {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn money(value: f64) -> String {
    let cents = (value * 100.).round() as i64;
    let (sign, cents) = if cents < 0 {
        ("-", -cents)
    } else {
        ("", cents)
    };
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (ix, c) in whole.chars().enumerate() {
        if ix > 0 && (whole.len() - ix) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    format!("{sign}{grouped}.{:02}", cents % 100)
}

/// A cell in column `c`: 8px either side, numbers in mono figures on the
/// right.
fn cell(c: &TableColumn, mono: &SharedString) -> Div {
    div()
        .px_2()
        .truncate()
        .when_some(c.width, |this, w| this.w(px(w)).flex_none())
        .when(c.width.is_none(), |this| this.flex_1().min_w(px(80.)))
        .when(c.numeric, |this| {
            this.text_right()
                .font_family(mono.clone())
                .text_size(px(12.))
        })
}

impl SortableTable {
    fn part(&self, name: &str) -> ElementId {
        ElementId::NamedChild(self.id.clone().into(), name.into())
    }

    fn render_header(
        &self,
        page_ids: &[SharedString],
        selectable: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let quiet = cx.theme().muted_foreground;
        let ink = cx.theme().foreground;
        let ring = cx.theme().ring;
        let picked_on_page = page_ids
            .iter()
            .filter(|id| self.selected.contains(id))
            .count();
        let all = !page_ids.is_empty() && picked_on_page == page_ids.len();
        let select_all = self.on_select.clone();
        let current = self.selected.clone();
        let ids = page_ids.to_vec();
        let mut heads = Vec::new();
        for (col, c) in self.columns.iter().enumerate() {
            let here = self.sort.filter(|(s, _)| *s == col).map(|(_, asc)| asc);
            let sortable = self.on_sort.is_some();
            let (fade, listener) = look::tracked_hover(
                self.part(&format!("head-hover-{col}")),
                sortable,
                window,
                cx,
            );
            let focus = window
                .use_keyed_state(self.part(&format!("head-focus-{col}")), cx, |_, cx| {
                    cx.focus_handle().tab_stop(true)
                })
                .read(cx)
                .clone();
            let sort = self.on_sort.clone();
            let label = h_flex()
                .id(self.part(&format!("head-{col}")))
                .test_support()
                .gap_1()
                .mx(px(-6.))
                .px(px(6.))
                .py(px(2.))
                .rounded(px(10.))
                .when(c.numeric, |this| this.flex_row_reverse())
                .bg(crate::common::faded(look::ink::wash_strong(cx), fade))
                .text_color(if here.is_some() {
                    ink
                } else {
                    look::mix(quiet, ink, fade)
                })
                .pressable(sortable)
                .on_hover(listener)
                .when(sortable, |this| {
                    this.track_focus(&focus)
                        .focus_visible(move |s| s.border_1().border_color(ring))
                })
                .role(Role::ColumnHeader)
                .aria_label(format!(
                    "{}, {}",
                    c.title,
                    match here {
                        Some(true) => "sorted ascending",
                        Some(false) => "sorted descending",
                        None => "not sorted",
                    }
                ))
                // A Tab stop: Enter or Space on the focused header is a click, so it sorts.
                .on_click(move |_, window, cx| {
                    if let Some(sort) = &sort {
                        sort(col, window, cx);
                    }
                })
                .child(c.title.clone())
                .when(sortable, |this| {
                    this.child(
                        Icon::new(if here == Some(true) {
                            IconName::ChevronUp
                        } else {
                            IconName::ChevronDown
                        })
                        .size(px(12.))
                        .opacity(if here.is_some() { 1. } else { 0.3 }),
                    )
                });
            heads.push(
                h_flex()
                    .px_2()
                    .h_full()
                    .min_w_0()
                    .when_some(c.width, |this, w| this.w(px(w)).flex_none())
                    .when(c.width.is_none(), |this| this.flex_1().min_w(px(80.)))
                    .when(c.numeric, |this| this.justify_end())
                    .child(label),
            );
        }
        h_flex()
            .h(px(HEAD_HEIGHT))
            .text_body()
            .font_weight(FontWeight::MEDIUM)
            .text_color(quiet)
            .when(selectable, |this| {
                this.child(
                    div().w(px(BOX_WIDTH)).flex_none().px_2().child(
                        Checkbox::new(self.part("all"))
                            .checked(all)
                            .indeterminate(!all && picked_on_page > 0)
                            .accessibility_label("Select all rows on this page")
                            .on_click(move |_, window, cx| {
                                if let Some(select) = &select_all {
                                    select(toggle_page(&current, &ids), window, cx);
                                }
                            }),
                    ),
                )
            })
            .children(heads)
    }

    fn render_rows(
        &self,
        order: &[usize],
        selectable: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mono = cx.theme().mono_font_family.clone();
        let tint = cx.theme().table_active;
        let fg = cx.theme().foreground;
        order
            .iter()
            .enumerate()
            .map(|(stripe, ix)| {
                let row = &self.rows[*ix];
                let picked = self.selected.contains(&row.id);
                let (fade, listener) = look::tracked_hover(
                    self.part(&format!("row-hover-{}", row.id)),
                    true,
                    window,
                    cx,
                );
                let rest = if stripe % 2 == 1 {
                    fg.alpha(0.025)
                } else {
                    fg.alpha(0.)
                };
                let select = self.on_select.clone();
                let current = self.selected.clone();
                let id = row.id.clone();
                h_flex()
                    .id(self.part(&format!("row-{}", row.id)))
                    .h(px(ROW_HEIGHT))
                    .rounded(px(16.))
                    .bg(if picked {
                        tint
                    } else {
                        look::mix(rest, fg.alpha(0.05), fade)
                    })
                    .on_hover(listener)
                    .aria_selected(picked)
                    .when(selectable, |this| {
                        this.child(
                            div().w(px(BOX_WIDTH)).flex_none().px_2().child(
                                Checkbox::new(self.part(&format!("pick-{}", row.id)))
                                    .checked(picked)
                                    .accessibility_label(format!(
                                        "Select {}",
                                        row.cells.first().cloned().unwrap_or_default()
                                    ))
                                    .on_click(move |checked, window, cx| {
                                        let mut next = current.clone();
                                        next.retain(|r| r != &id);
                                        if *checked {
                                            next.push(id.clone());
                                        }
                                        if let Some(select) = &select {
                                            select(next, window, cx);
                                        }
                                    }),
                            ),
                        )
                    })
                    .children(
                        row.cells
                            .iter()
                            .zip(&self.columns)
                            .map(|(text, c)| cell(c, &mono).child(text.clone())),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn render_banner(
        &self,
        state: &Entity<TableState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let on = !self.selected.is_empty() && self.on_select.is_some();
        if on && state.read(cx).banner_count != self.selected.len() {
            let count = self.selected.len();
            state.update(cx, |state, _| state.banner_count = count);
        }
        let height = transition(
            self.part("banner-reveal"),
            if on { 1.0_f32 } else { 0. },
            over(if on { 200 } else { 140 }, ease_out()),
            window,
            cx,
        );
        if height <= 0. {
            return None;
        }
        let count = state.read(cx).banner_count;
        let brand = cx.theme().table_active_border;
        let tint = cx.theme().table_active;
        let clear = self.on_select.clone();
        let selected: Rc<[SharedString]> = self.selected.clone().into();
        let actions = self.bulk.iter().enumerate().map(|(ix, (label, handler))| {
            let handler = handler.clone();
            let ids = selected.clone();
            Button::new(self.part(&format!("bulk-{ix}")))
                .outline()
                .small()
                .h(px(28.))
                .px(px(12.))
                .rounded_full()
                .label(label.clone())
                .on_click(move |_, window, cx| handler(&ids, window, cx))
        });
        let banner = h_flex()
            .w_full()
            .gap_2()
            .rounded(px(16.))
            .bg(tint)
            .py(px(6.))
            .pl_3()
            .pr(px(6.))
            .text_body()
            .child(
                h_flex()
                    .id(self.part("banner-count"))
                    .gap_1()
                    .text_color(brand)
                    .role(Role::Status)
                    .aria_label(format!("{count} selected"))
                    .child(RollingNumber::grouped(
                        self.part("banner-number"),
                        count as u64,
                    ))
                    .child("selected"),
            )
            .child(
                Button::new(self.part("banner-clear"))
                    .ghost()
                    .small()
                    .h(px(28.))
                    .px(px(12.))
                    .rounded_full()
                    .label("Clear")
                    .accessibility_label("Clear the selection")
                    .on_click(move |_, window, cx| {
                        if let Some(clear) = &clear {
                            clear(Vec::new(), window, cx);
                        }
                    }),
            )
            .child(h_flex().ml_auto().gap(px(6.)).children(actions));
        Some(
            MotionReveal::new(
                self.part("banner"),
                height,
                div()
                    .w_full()
                    .px_1()
                    .pb_2()
                    .child(banner)
                    .into_any_element(),
            )
            .into_any_element(),
        )
    }

    fn render_empty(&self, query: &str, cx: &App) -> Div {
        let quiet = cx.theme().muted_foreground;
        let (title, words): (SharedString, SharedString) = if self.rows.is_empty() {
            ("No rows".into(), self.empty.clone())
        } else {
            (
                "No rows match".into(),
                format!("Nothing matches \u{201c}{query}\u{201d}.").into(),
            )
        };
        v_flex()
            .items_center()
            .gap_2()
            .px_4()
            .py_8()
            .text_center()
            .child(icon_tile(Icon::new(IconName::Search), cx))
            .child(div().text_label().child(title))
            .child(div().text_body().text_color(quiet).child(words))
    }

    fn render_pager(
        &self,
        state: &Entity<TableState>,
        (start, end, pages): (usize, usize, usize),
        shown: usize,
        cx: &App,
    ) -> Div {
        let quiet = cx.theme().muted_foreground;
        let page = state.read(cx).page.min(pages - 1);
        let step = |name: &str, icon: IconName, label: &str, to: Option<usize>| {
            let state = state.clone();
            Button::new(self.part(name))
                .ghost()
                .icon(Icon::new(icon).size(px(14.)))
                .size(px(32.))
                .rounded_full()
                .accessibility_label(label.to_string())
                .disabled(to.is_none())
                .on_click(move |_, _, cx| {
                    if let Some(to) = to {
                        state.update(cx, |state, cx| {
                            state.page = to;
                            cx.notify();
                        })
                    }
                })
        };
        h_flex()
            .justify_between()
            .gap_3()
            .py(px(6.))
            .pl(px(14.))
            .pr(px(6.))
            .text_caption()
            .text_color(quiet)
            .child(
                div()
                    .id(self.part("range"))
                    .role(Role::Status)
                    .aria_label(range_words(start, end, shown, self.rows.len()))
                    .child(range_label(start, end, shown)),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(step(
                        "previous",
                        IconName::ChevronLeft,
                        "Previous page",
                        page.checked_sub(1),
                    ))
                    .child(
                        div()
                            .w(px(56.))
                            .text_center()
                            .child(format!("{} / {pages}", page + 1)),
                    )
                    .child(step(
                        "next",
                        IconName::ChevronRight,
                        "Next page",
                        (page + 1 < pages).then_some(page + 1),
                    )),
            )
    }
}

impl RenderOnce for SortableTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.part("table-state"), cx, |_, _| TableState::default());
        let search: Option<Entity<InputState>> = self.filter.clone().map(|placeholder| {
            window
                .use_keyed_state(self.part("filter"), cx, move |window, cx| {
                    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.clone()))
                })
                .read(cx)
                .clone()
        });
        let query = search
            .as_ref()
            .map(|s| s.read(cx).value().trim().to_string())
            .unwrap_or_default();
        if state.read(cx).query != query {
            // A new filter starts from the first page.
            state.update(cx, |state, _| {
                state.query = query.clone();
                state.page = 0;
            });
        }
        let order: Vec<usize> = match self.sort {
            Some((col, asc)) => sorted_order(&self.rows, col, asc),
            None => (0..self.rows.len()).collect(),
        }
        .into_iter()
        .filter(|ix| row_matches(&self.rows[*ix], &query))
        .collect();
        let shown = order.len();
        let slice = match self.page_size {
            Some(size) => page_slice(shown, size, state.read(cx).page),
            None => (0, shown, 1),
        };
        let (start, end, _) = slice;
        let page_ids: Vec<SharedString> = order[start..end]
            .iter()
            .map(|ix| self.rows[*ix].id.clone())
            .collect();
        let selectable = self.on_select.is_some();
        let over_selection = !self.selected.is_empty();
        let card = self.title.is_some();

        let header = self.render_header(&page_ids, selectable, window, cx);
        let rows = self.render_rows(&order[start..end], selectable, window, cx);
        let banner = self.render_banner(&state, window, cx);

        let mono = cx.theme().mono_font_family.clone();
        let totals = self.columns.iter().any(|c| c.total).then(|| {
            let counted: Vec<&TableRow> = self
                .rows
                .iter()
                .filter(|r| !over_selection || self.selected.contains(&r.id))
                .collect();
            h_flex()
                .h(px(ROW_HEIGHT))
                .mt_1()
                .border_t_1()
                .border_color(look::ink::hairline(cx))
                .font_weight(FontWeight::MEDIUM)
                .when(selectable, |this| {
                    this.child(div().w(px(BOX_WIDTH)).flex_none())
                })
                .children(self.columns.iter().enumerate().map(|(col, c)| {
                    let text: SharedString = if c.total {
                        money(
                            counted
                                .iter()
                                .filter_map(|r| r.values.get(col).copied().flatten())
                                .sum(),
                        )
                        .into()
                    } else if col == 0 {
                        (if over_selection {
                            format!("Total of {} selected", counted.len())
                        } else {
                            "Total".to_string()
                        })
                        .into()
                    } else {
                        SharedString::default()
                    };
                    cell(c, &mono).child(text)
                }))
        });

        let csv_rows: Vec<&TableRow> = if over_selection {
            order
                .iter()
                .map(|ix| &self.rows[*ix])
                .filter(|r| self.selected.contains(&r.id))
                .collect()
        } else {
            order.iter().map(|ix| &self.rows[*ix]).collect()
        };
        let csv_count = csv_rows.len();
        let csv: SharedString = to_csv(&self.columns, &csv_rows).into();
        let copy_button = self.copy.then(|| {
            let on_copy = self.on_copy.clone();
            Clipboard::new(self.part("copy-csv"))
                .when(!card, |this| {
                    this.label(if over_selection {
                        "Copy selected as CSV"
                    } else {
                        "Copy as CSV"
                    })
                })
                .tooltip("Copy as CSV")
                .accessibility_label(format!("Copy {csv_count} rows as CSV"))
                .value(csv.clone())
                .on_copied(move |text, window, cx| {
                    if let Some(on_copy) = &on_copy {
                        on_copy(&text, window, cx);
                    }
                })
        });
        let quiet = cx.theme().muted_foreground;
        let search_field = search.as_ref().map(|search| {
            div().flex_1().child(
                Input::new(search)
                    .cleanable(true)
                    .h(px(36.))
                    .rounded_full()
                    .prefix(Icon::new(IconName::Search).size(px(14.)).text_color(quiet)),
            )
        });
        // Without a card the copy button sits beside the filter.
        let (copy_aside, copy_inline) = if card {
            (copy_button, None)
        } else {
            (None, copy_button)
        };
        let toolbar = (search_field.is_some() || copy_inline.is_some()).then(|| {
            h_flex()
                .gap_2()
                .p_1()
                .pb_2()
                .children(search_field)
                .when(copy_inline.is_some(), |this| {
                    this.child(div().flex_1()).children(copy_inline)
                })
        });
        let none_left = shown == 0;
        let sort_words = self
            .sort
            .and_then(|(col, asc)| self.columns.get(col).map(|c| (c.title.as_ref(), asc)));
        let live = div()
            .id(self.part("status"))
            .absolute()
            .size_0()
            .overflow_hidden()
            .role(Role::Status)
            .aria_label(status_words(shown, sort_words));

        let body = panel(cx)
            .p_2()
            .text_color(cx.theme().foreground)
            .text_body()
            .children(toolbar)
            .children(banner)
            .child(header)
            .children(rows)
            .when(none_left, |this| this.child(self.render_empty(&query, cx)))
            .children(totals)
            .child(live);
        let pager = self
            .page_size
            .map(|_| self.render_pager(&state, slice, shown, cx));

        match self.title.clone() {
            Some(title) => {
                let subtitle: AnyElement = match self.subtitle.clone() {
                    Some(line) => line.into_any_element(),
                    None => h_flex()
                        .gap_1()
                        .child(RollingNumber::grouped(self.part("count"), shown as u64))
                        .child(if shown == 1 { "row" } else { "rows" })
                        .into_any_element(),
                };
                shell(cx)
                    .id(self.id.clone())
                    .max_w(px(672.))
                    .child(shell_header(
                        Some(Icon::new(CatalogIcon::DataTable)),
                        title,
                        Some(subtitle),
                        copy_aside.map(|copy| copy.into_any_element()),
                        cx,
                    ))
                    .child(body)
                    .children(pager)
                    .refine_style(&self.style)
            }
            None => v_flex()
                .id(self.id.clone())
                .w_full()
                .rounded(px(16.))
                .bg(cx.theme().background)
                .shadow(resting_shadow(cx))
                .child(body.bg(transparent_black()))
                .children(pager)
                .refine_style(&self.style),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_and_sort_as_numbers() {
        assert_eq!(read_number("$1,240.50"), Some(1240.5));
        assert_eq!(read_number("(80)"), Some(-80.));
        assert_eq!(read_number("Harbour"), None);
        let rows = vec![
            TableRow::new("a", vec!["Kestrel", "$900.00"]),
            TableRow::new("b", vec!["harbour", "$1,240.50"]),
            TableRow::new("c", vec!["Bayview", "$80.00"]),
        ];
        assert_eq!(sorted_order(&rows, 1, true), [2, 0, 1]);
        assert_eq!(sorted_order(&rows, 0, true), [2, 1, 0]);
        assert_eq!(sorted_order(&rows, 0, false), [0, 1, 2]);
        assert_eq!(money(14822.1), "14,822.10");
    }

    #[test]
    fn a_header_runs_down_then_up_then_off() {
        assert_eq!(next_sort(None, 2), Some((2, false)));
        assert_eq!(next_sort(Some((2, false)), 2), Some((2, true)));
        assert_eq!(next_sort(Some((2, true)), 2), None);
        assert_eq!(
            next_sort(Some((1, true)), 2),
            Some((2, false)),
            "another column starts over"
        );
    }

    #[test]
    fn the_filter_matches_every_word_in_any_cell() {
        let row = TableRow::new("a", vec!["Harbour Books", "Paid", "$90.00"]);
        assert!(row_matches(&row, ""));
        assert!(row_matches(&row, "harbour paid"));
        assert!(row_matches(&row, "90"));
        assert!(!row_matches(&row, "harbour overdue"));
    }

    #[test]
    fn pages_slice_the_rows() {
        assert_eq!(page_slice(23, 10, 0), (0, 10, 3));
        assert_eq!(page_slice(23, 10, 2), (20, 23, 3));
        assert_eq!(
            page_slice(23, 10, 9),
            (20, 23, 3),
            "a page past the end is the last"
        );
        assert_eq!(page_slice(0, 10, 0), (0, 0, 1));
        assert_eq!(range_words(20, 23, 23, 23), "Rows 21\u{2013}23 of 23");
        assert_eq!(
            range_words(0, 4, 4, 23),
            "Rows 1\u{2013}4 of 4 matching (23 in all)"
        );
        assert_eq!(range_words(0, 0, 0, 23), "No rows of 23");
        assert_eq!(range_label(0, 6, 9), "1\u{2013}6 of 9");
        assert_eq!(range_label(6, 9, 9), "7\u{2013}9 of 9");
        assert_eq!(range_label(0, 0, 0), "0\u{2013}0 of 0");
    }

    #[test]
    fn the_header_box_toggles_the_page() {
        let ids = |list: &[&str]| -> Vec<SharedString> {
            list.iter()
                .map(|s| SharedString::from(s.to_string()))
                .collect()
        };
        assert_eq!(
            toggle_page(&ids(&["x"]), &ids(&["a", "b"])),
            ids(&["x", "a", "b"])
        );
        assert_eq!(
            toggle_page(&ids(&["a"]), &ids(&["a", "b"])),
            ids(&["a", "b"]),
            "some picked: the rest join"
        );
        assert_eq!(
            toggle_page(&ids(&["x", "a", "b"]), &ids(&["a", "b"])),
            ids(&["x"]),
            "all picked: the page leaves, other pages stay"
        );
        assert_eq!(toggle_page(&ids(&["x"]), &[]), ids(&["x"]));
    }

    #[test]
    fn the_status_says_count_and_sort() {
        assert_eq!(status_words(1, None), "1 row");
        assert_eq!(
            status_words(9, Some(("Amount", false))),
            "9 rows, sorted by Amount descending"
        );
    }

    #[test]
    fn csv_quotes_what_needs_it() {
        let columns = vec![TableColumn::text("Client"), TableColumn::number("Amount")];
        let rows = [
            TableRow::new("a", vec!["Kestrel, Ltd", "$1,240.50"]),
            TableRow::new("b", vec!["The \"Bay\"", "80"]),
        ];
        let refs: Vec<&TableRow> = rows.iter().collect();
        assert_eq!(
            to_csv(&columns, &refs),
            "Client,Amount\n\"Kestrel, Ltd\",\"$1,240.50\"\n\"The \"\"Bay\"\"\",80"
        );
    }
}
