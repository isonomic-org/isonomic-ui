// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The columns the column keys can move a selection to, leaving out columns
//! built with [`Column::selectable`] set to `false`.

use super::*;

impl<D> TableState<D>
where
    D: TableDelegate,
{
    /// Whether the column at `col_ix` exists and can be selected.
    fn is_col_selectable(&self, col_ix: usize) -> bool {
        self.col_groups
            .get(col_ix)
            .is_some_and(|group| group.column.selectable)
    }

    /// The first selectable column, or the last one when `last` is set.
    pub(super) fn edge_selectable_col(&self, last: bool) -> Option<usize> {
        let mut cols = 0..self.col_groups.len();
        if last {
            cols.rev().find(|&ix| self.is_col_selectable(ix))
        } else {
            cols.find(|&ix| self.is_col_selectable(ix))
        }
    }

    /// The selectable column one step from `col_ix`, to the right when
    /// `forward` is set and to the left otherwise.
    ///
    /// The step skips columns that cannot be selected and wraps round with
    /// `loop_selection`. Without it, a step that finds no selectable column
    /// before the edge stays on the nearest selectable one, `col_ix` itself
    /// when it can be selected. A `col_ix` past the last column steps as if
    /// from the end of the table. `None` when no column can be selected.
    pub(super) fn step_selectable_col(&self, col_ix: usize, forward: bool) -> Option<usize> {
        let count = self.col_groups.len();
        if count == 0 {
            return None;
        }

        let mut ix = col_ix.min(count);
        for _ in 0..count {
            ix = if forward {
                if ix + 1 < count {
                    ix + 1
                } else if self.loop_selection {
                    0
                } else {
                    break;
                }
            } else if ix > 0 {
                ix - 1
            } else if self.loop_selection {
                count - 1
            } else {
                break;
            };
            if self.is_col_selectable(ix) {
                return Some(ix);
            }
        }

        // At the edge without looping: stop before it.
        let from = col_ix.min(count - 1);
        if forward {
            (0..=from).rev().find(|&ix| self.is_col_selectable(ix))
        } else {
            (from..count).find(|&ix| self.is_col_selectable(ix))
        }
    }
}
