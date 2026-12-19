// BoltJointCheck - crates/bjc-app/src/report/layout.rs
// Flow of the report blocks over the pages.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::content::{Block, TextTable};
use super::sheet::{Sheet, PAGE_HEIGHT, PAGE_WIDTH};
use super::sketch::Sketch;
use crate::i18n::fill;

pub(super) const MARGIN: f32 = 18.0;
/// Lower edge of the text area; the footer lies below it.
const BOTTOM: f32 = PAGE_HEIGHT - 20.0;
const FOOTER_TOP: f32 = PAGE_HEIGHT - 13.0;
pub(super) const USABLE: f32 = PAGE_WIDTH - 2.0 * MARGIN;
const TITLE_SIZE: f32 = 17.0;
pub(super) const HEADING_SIZE: f32 = 12.5;
pub(super) const TEXT_SIZE: f32 = 9.5;
const TABLE_SIZE: f32 = 9.0;
const FOOTER_SIZE: f32 = 8.0;
const COLUMN_GAP: f32 = 4.5;
pub(super) const BLOCK_GAP: f32 = 3.0;
const SKETCH_HEIGHT: f32 = 62.0;
const RULE: f32 = 0.5;
const RULE_SHADE: f32 = 0.45;
/// Rows that stay together with the head of a table at the foot of a page.
const HEAD_ROWS: f32 = 4.0;

pub(super) struct Flow<'a> {
    pub(super) sheet: &'a mut Sheet,
    /// Upper edge of the next line on the last page.
    pub(super) top: f32,
}

impl Flow<'_> {
    /// Starts a page unless `height` still fits on the last one.
    pub(super) fn reserve(&mut self, height: f32) {
        if self.top + height > BOTTOM {
            self.sheet.add_page();
            self.top = MARGIN;
        }
    }

    fn line(&mut self, text: &str, size: f32) {
        self.reserve(Sheet::line_height(size));
        self.sheet.text(text, size, MARGIN, self.top);
        self.top += Sheet::line_height(size);
    }

    fn rule(&mut self) {
        let ends = [[MARGIN, self.top], [MARGIN + USABLE, self.top]];
        self.sheet.stroke(&ends, false, RULE, RULE_SHADE);
    }

    /// Text broken between words at the width of the page.
    pub(super) fn paragraph(&mut self, text: &str, size: f32) {
        let mut line = String::new();
        for word in text.split_whitespace() {
            let longer = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if self.sheet.width(&longer, size) > USABLE && !line.is_empty() {
                self.line(&line, size);
                line = word.to_string();
            } else {
                line = longer;
            }
        }
        if !line.is_empty() {
            self.line(&line, size);
        }
    }

    fn heading(&mut self, text: &str) {
        self.top += 2.0 * BLOCK_GAP;
        self.reserve(Sheet::line_height(HEADING_SIZE) + HEAD_ROWS * Sheet::line_height(TEXT_SIZE));
        self.paragraph(text, HEADING_SIZE);
        self.top += 0.8;
        self.rule();
        self.top += BLOCK_GAP;
    }

    fn table_row(
        &mut self,
        table: &TextTable,
        cells: &[String],
        widths: &[f32],
        size: f32,
        gap: f32,
    ) {
        let mut left = MARGIN;
        for ((cell, width), numeric) in cells.iter().zip(widths).zip(&table.numeric) {
            let indent = if *numeric {
                width - self.sheet.width(cell, size)
            } else {
                0.0
            };
            self.sheet.text(cell, size, left + indent, self.top);
            left += width + gap;
        }
        self.top += Sheet::line_height(size);
    }

    fn table_head(&mut self, table: &TextTable, widths: &[f32], size: f32, gap: f32) {
        self.table_row(table, &table.head, widths, size, gap);
        self.rule();
        self.top += 0.8;
    }

    /// Columns take the width of their widest text. A table wider than the
    /// page is set in a smaller type.
    fn table(&mut self, table: &TextTable) {
        let widest = |index: usize, size: f32| {
            let cells = table
                .rows
                .iter()
                .map(|row| &row[index])
                .chain([&table.head[index]]);
            cells
                .map(|cell| self.sheet.width(cell, size))
                .fold(0.0, f32::max)
        };
        let count = table.head.len();
        let natural: f32 = (0..count).map(|index| widest(index, TABLE_SIZE)).sum();
        let gaps = COLUMN_GAP * count.saturating_sub(1) as f32;
        let shrink = (USABLE / (natural + gaps)).min(1.0);
        let size = TABLE_SIZE * shrink;
        let gap = COLUMN_GAP * shrink;
        let widths: Vec<f32> = (0..count).map(|index| widest(index, size)).collect();
        let row_height = Sheet::line_height(size);
        self.reserve(Sheet::line_height(TEXT_SIZE) + HEAD_ROWS * row_height);
        self.line(&table.caption, TEXT_SIZE);
        self.table_head(table, &widths, size, gap);
        for row in &table.rows {
            if self.top + row_height > BOTTOM {
                self.reserve(BOTTOM);
                self.table_head(table, &widths, size, gap);
            }
            self.table_row(table, row, &widths, size, gap);
        }
        self.top += 1.5 * BLOCK_GAP;
    }

    /// The sketch keeps its proportions and fills the box left of the page.
    fn sketch(&mut self, sketch: &Sketch) {
        self.reserve(SKETCH_HEIGHT + Sheet::line_height(TEXT_SIZE));
        self.line(&sketch.caption, TEXT_SIZE);
        let span = [sketch.max[0] - sketch.min[0], sketch.max[1] - sketch.min[1]];
        let scale =
            (f64::from(USABLE) / span[0].max(1.0)).min(f64::from(SKETCH_HEIGHT) / span[1].max(1.0));
        let top = self.top;
        let place = |point: &[f64; 2]| {
            let across = (point[0] - sketch.min[0]) * scale;
            let down = (sketch.max[1] - point[1]) * scale;
            [MARGIN + across as f32, top + down as f32]
        };
        for outline in &sketch.outlines {
            let points: Vec<[f32; 2]> = outline.iter().map(place).collect();
            self.sheet.stroke(&points, true, RULE, 0.0);
        }
        for (point, name) in &sketch.names {
            let [left, bottom] = place(point);
            self.sheet.text(
                name,
                FOOTER_SIZE,
                left + 0.5,
                bottom - Sheet::line_height(FOOTER_SIZE),
            );
        }
        self.top += (span[1] * scale) as f32 + 2.0 * BLOCK_GAP;
    }
}

pub fn flow(sheet: &mut Sheet, blocks: &[Block]) {
    let mut flow = Flow { sheet, top: MARGIN };
    for block in blocks {
        match block {
            Block::Title(text) => {
                flow.paragraph(text, TITLE_SIZE);
                flow.top += BLOCK_GAP;
            }
            Block::Heading(text) => flow.heading(text),
            Block::Text(text) => {
                flow.paragraph(text, TEXT_SIZE);
                flow.top += 0.5 * BLOCK_GAP;
            }
            Block::Table(table) => flow.table(table),
            Block::Sketch(sketch) => flow.sketch(sketch),
            Block::Verdict(found) => flow.verdict(found),
        }
    }
}

/// Program and date at the left of every page foot, the page number at the right.
pub fn footers(sheet: &Sheet, program: &str, date: &str) {
    let count = sheet.page_count();
    let left = format!("{program} \u{b7} {date}");
    for page in 0..count {
        let number = fill(
            "report.page",
            &[&(page + 1).to_string(), &count.to_string()],
        );
        let indent = USABLE - sheet.width(&number, FOOTER_SIZE);
        sheet.text_on(page, &left, FOOTER_SIZE, MARGIN, FOOTER_TOP);
        sheet.text_on(page, &number, FOOTER_SIZE, MARGIN + indent, FOOTER_TOP);
    }
}
