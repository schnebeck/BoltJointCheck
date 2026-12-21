// BoltJointCheck - crates/bjc-app/src/report/layout.rs
// Flow of the report blocks over the pages.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Before a block is drawn, the page must hold the smallest part that may
//! stand there, together with what must follow on the same page. The rules
//! are those of `breaks`.

use super::breaks::{smallest_part, Part, Placed, LEAST_LINES};
use super::content::Block;
use super::sheet::{Sheet, PAGE_HEIGHT, PAGE_WIDTH};
use crate::i18n::fill;

pub(super) const MARGIN: f32 = 18.0;
/// Lower edge of the text area; the footer lies below it.
const BOTTOM: f32 = PAGE_HEIGHT - 20.0;
const FOOTER_TOP: f32 = PAGE_HEIGHT - 13.0;
pub(super) const USABLE: f32 = PAGE_WIDTH - 2.0 * MARGIN;
const TITLE_SIZE: f32 = 17.0;
pub(super) const HEADING_SIZE: f32 = 12.5;
pub(super) const TEXT_SIZE: f32 = 9.5;
const FOOTER_SIZE: f32 = 8.0;
pub(super) const BLOCK_GAP: f32 = 3.0;
/// Room between a heading and its rule.
const RULE_GAP: f32 = 0.8;
const RULE: f32 = 0.5;
const RULE_SHADE: f32 = 0.45;
/// Room behind a text and behind a point of a list.
const TEXT_GAP: f32 = 0.5 * BLOCK_GAP;
pub(super) const POINT_GAP: f32 = 0.2 * BLOCK_GAP;
/// Most rows of a table that stays on one page with the heading above it.
const WHOLE_ROWS: usize = 15;
/// Rounding of the heights that still counts as fitting the page.
const SLACK: f32 = 0.01;
/// Lowest edge that a piece can reach with this rounding.
pub const EDGE: f32 = BOTTOM + 3.0 * SLACK;

pub(super) struct Flow<'a> {
    pub(super) sheet: &'a mut Sheet,
    /// Upper edge of the next line on the last page.
    pub(super) top: f32,
    /// Index of the block that is drawn.
    block: usize,
    placed: Vec<Placed>,
}

impl Flow<'_> {
    pub(super) fn next_page(&mut self) {
        self.sheet.add_page();
        self.top = MARGIN;
    }

    pub(super) fn at_page_top(&self) -> bool {
        self.top <= MARGIN
    }

    /// Starts a page unless `height` still fits on the last one.
    pub(super) fn reserve(&mut self, height: f32) {
        if self.top + height > BOTTOM + SLACK && !self.at_page_top() {
            self.next_page();
        }
    }

    /// Lines of the given height that fit on the page below `above`.
    pub(super) fn fitting(&self, above: f32, height: f32) -> usize {
        ((BOTTOM + 2.0 * SLACK - self.top - above) / height).max(0.0) as usize
    }

    /// Notes the piece that ends at the present place.
    pub(super) fn note(&mut self, part: Part) {
        self.placed.push(Placed {
            block: self.block,
            page: self.sheet.page_count() - 1,
            part,
            bottom: self.top,
        });
    }

    pub(super) fn rule(&mut self) {
        let ends = [[MARGIN, self.top], [MARGIN + USABLE, self.top]];
        self.sheet.stroke(&ends, false, RULE, RULE_SHADE);
    }

    fn heading(&mut self, text: &str) {
        if !self.at_page_top() {
            self.top += 2.0 * BLOCK_GAP;
        }
        self.paragraph(text, HEADING_SIZE, 0.0, Part::Heading);
        self.top += RULE_GAP;
        self.rule();
        self.top += BLOCK_GAP;
    }

    /// Height that the block needs on its page: its smallest first part and,
    /// where it introduces the next block, the start of that one.
    fn start_height(&self, blocks: &[Block], index: usize) -> f32 {
        let line = Sheet::line_height(TEXT_SIZE);
        let next = || self.start_height(blocks, index + 1);
        let start = |text: &str, indent: f32, gap: f32| {
            let count = self.lines(text, TEXT_SIZE, indent).len();
            if introduces(blocks, index) {
                count as f32 * line + gap + next()
            } else {
                smallest_part(count, LEAST_LINES) as f32 * line
            }
        };
        match blocks.get(index) {
            Some(Block::Heading(text)) => {
                let own = self.text_height(text, HEADING_SIZE) + RULE_GAP + 3.0 * BLOCK_GAP;
                let table = match blocks.get(index + 1) {
                    Some(Block::Table(table)) if table.rows.len() <= WHOLE_ROWS => table,
                    _ => return own + next(),
                };
                own + self.table_start(table, Some(table.rows.len()))
            }
            Some(Block::Text(text)) => start(text, 0.0, TEXT_GAP),
            Some(Block::Point(text)) => start(text, Self::POINT_INDENT, POINT_GAP),
            Some(Block::Table(table)) => self.table_start(table, None),
            Some(Block::Sketch(_)) => Self::SKETCH_ROOM,
            Some(Block::Diagram(_)) => Self::DIAGRAM_ROOM,
            Some(Block::Pictures(pictures)) => Self::pictures_start(pictures),
            _ => 0.0,
        }
    }
}

/// Whether the block stays with the next one: a text that ends in a colon
/// or stands above pictures, and the point before the last one of a list.
fn introduces(blocks: &[Block], index: usize) -> bool {
    let next = blocks.get(index + 1);
    match (&blocks[index], next) {
        (Block::Text(_), Some(Block::Pictures(_))) => true,
        (Block::Text(text), Some(Block::Text(_) | Block::Point(_) | Block::Table(_))) => {
            text.ends_with(':')
        }
        (Block::Point(_), Some(Block::Point(_))) => {
            !matches!(blocks.get(index + 2), Some(Block::Point(_)))
        }
        _ => false,
    }
}

/// Draws the blocks and returns where every piece went.
pub fn flow(sheet: &mut Sheet, blocks: &[Block]) -> Vec<Placed> {
    let mut flow = Flow {
        sheet,
        top: MARGIN,
        block: 0,
        placed: Vec::new(),
    };
    for (index, block) in blocks.iter().enumerate() {
        flow.block = index;
        let after_point = index > 0 && matches!(blocks[index - 1], Block::Point(_));
        if after_point && !matches!(block, Block::Point(_)) {
            flow.top += BLOCK_GAP;
        }
        let height = flow.start_height(blocks, index);
        flow.reserve(height);
        let part = match introduces(blocks, index) {
            true => Part::Lead,
            false => Part::Line,
        };
        match block {
            Block::Title(text) => {
                flow.paragraph(text, TITLE_SIZE, 0.0, Part::Heading);
                flow.top += BLOCK_GAP;
            }
            Block::Heading(text) => flow.heading(text),
            Block::Text(text) => {
                flow.paragraph(text, TEXT_SIZE, 0.0, part);
                flow.top += TEXT_GAP;
            }
            Block::Table(table) => flow.table(table),
            Block::Sketch(sketch) => flow.sketch(sketch),
            Block::Diagram(drawing) => flow.diagram(drawing),
            Block::Pictures(pictures) => flow.pictures(pictures),
            Block::Verdict(found) => flow.verdict(found),
            Block::Fields(fields) => flow.fields(fields),
            Block::Point(text) => flow.point(text, part),
            Block::Signatures(lines) => flow.signatures(lines),
            Block::PageBreak if flow.sheet.page_count() > 1 => {}
            Block::PageBreak => flow.next_page(),
        }
    }
    flow.placed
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
