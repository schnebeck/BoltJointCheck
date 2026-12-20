// BoltJointCheck - crates/bjc-app/src/report/layout_table.rs
// Tables on the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A table that runs on to another page repeats its head there.

use super::breaks::{first_part, smallest_part, Part, LEAST_ROWS};
use super::content::TextTable;
use super::layout::{Flow, BLOCK_GAP, MARGIN, TEXT_SIZE, USABLE};
use super::sheet::Sheet;

const TABLE_SIZE: f32 = 9.0;
const COLUMN_GAP: f32 = 4.5;
/// Room between the rule below the head and the first row.
const HEAD_GAP: f32 = 0.8;

/// Whether the row belongs to the one above, which names both.
fn is_under(row: &[String]) -> bool {
    row.first().is_some_and(String::is_empty)
}

/// The rows for this page, `count` or fewer, so that the next page does
/// not start with a row that belongs to one above.
fn whole_groups(rows: &[Vec<String>], count: usize) -> usize {
    let starts = |at: &usize| rows.get(*at).is_none_or(|row| !is_under(row));
    let count = (0..=count).rev().find(starts).unwrap_or(0);
    if count < smallest_part(rows.len(), LEAST_ROWS) {
        0
    } else {
        count
    }
}

/// Widths of the columns with the size of the type and the gap that fit
/// the table on the page.
struct Columns {
    widths: Vec<f32>,
    size: f32,
    gap: f32,
}

impl Columns {
    fn row_height(&self) -> f32 {
        Sheet::line_height(self.size)
    }

    fn head_height(&self) -> f32 {
        self.row_height() + HEAD_GAP
    }
}

fn caption_height(table: &TextTable) -> f32 {
    if table.caption.is_empty() {
        0.0
    } else {
        Sheet::line_height(TEXT_SIZE)
    }
}

impl Flow<'_> {
    /// Columns take the width of their widest text. A table wider than the
    /// page is set in a smaller type.
    fn columns(&self, table: &TextTable) -> Columns {
        let widest = |index: usize, size: f32| {
            let cells = table.rows.iter().map(|row| &row[index]);
            cells
                .chain([&table.head[index]])
                .map(|cell| self.sheet.width(cell, size))
                .fold(0.0, f32::max)
        };
        let count = table.head.len();
        let natural: f32 = (0..count).map(|index| widest(index, TABLE_SIZE)).sum();
        let gaps = COLUMN_GAP * count.saturating_sub(1) as f32;
        let shrink = (USABLE / (natural + gaps)).min(1.0);
        let size = TABLE_SIZE * shrink;
        Columns {
            widths: (0..count).map(|index| widest(index, size)).collect(),
            size,
            gap: COLUMN_GAP * shrink,
        }
    }

    /// Height of caption, head and the first `rows` rows; without a number
    /// the fewest rows that may start the table on a page.
    pub(super) fn table_start(&self, table: &TextTable, rows: Option<usize>) -> f32 {
        let columns = self.columns(table);
        let fewest = || {
            let least = smallest_part(table.rows.len(), LEAST_ROWS);
            let below = table.rows[least..].iter().take_while(|row| is_under(row));
            least + below.count()
        };
        let rows = rows.unwrap_or_else(fewest);
        caption_height(table) + columns.head_height() + rows as f32 * columns.row_height()
    }

    fn table_row(&mut self, numeric: &[bool], cells: &[String], columns: &Columns, part: Part) {
        let mut left = MARGIN;
        for ((cell, width), numeric) in cells.iter().zip(&columns.widths).zip(numeric) {
            let indent = if *numeric {
                width - self.sheet.width(cell, columns.size)
            } else {
                0.0
            };
            let start = left + indent;
            self.sheet.text(cell, columns.size, start, self.top);
            left += width + columns.gap;
        }
        self.top += columns.row_height();
        self.note(part);
    }

    pub(super) fn table(&mut self, table: &TextTable) {
        let columns = self.columns(table);
        let mut left = &table.rows[..];
        let mut caption = !table.caption.is_empty();
        loop {
            let above = if caption { caption_height(table) } else { 0.0 };
            let room = self.fitting(above + columns.head_height(), columns.row_height());
            let most = first_part(left.len(), room, LEAST_ROWS);
            let mut count = whole_groups(left, most);
            if count == 0 && !left.is_empty() {
                if !self.at_page_top() {
                    self.next_page();
                    continue;
                }
                count = most.max(1);
            }
            if caption {
                self.line(&table.caption, TEXT_SIZE, 0.0, Part::Caption);
                caption = false;
            }
            self.table_row(&table.numeric, &table.head, &columns, Part::Head);
            self.rule();
            self.top += HEAD_GAP;
            for row in &left[..count] {
                let part = if is_under(row) {
                    Part::Under
                } else {
                    Part::Row
                };
                self.table_row(&table.numeric, row, &columns, part);
            }
            left = &left[count..];
            if left.is_empty() {
                break;
            }
            self.next_page();
        }
        self.top += 1.5 * BLOCK_GAP;
    }
}
