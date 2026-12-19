// BoltJointCheck - crates/bjc-app/src/report/layout_cover.rs
// Title block, points and signature lines of the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::cover::{Field, Signature};
use super::layout::{Flow, BLOCK_GAP, MARGIN, TEXT_SIZE, USABLE};
use super::sheet::Sheet;
use crate::i18n::tr;

const LABEL_SIZE: f32 = 7.0;
const CELL_HEIGHT: f32 = 8.6;
const CELL_PAD: f32 = 1.4;
const EDGE: f32 = 0.4;
const EDGE_SHADE: f32 = 0.55;
/// Indent of the text of a point behind its mark.
const POINT_INDENT: f32 = 4.0;
/// Height of a signature line with room to sign.
const SIGN_HEIGHT: f32 = 10.0;
/// Shares of the width for role, name, date and signature.
const SIGN_SHARES: [f32; 4] = [0.16, 0.3, 0.18, 0.36];

impl Flow<'_> {
    fn frame(&mut self, left: f32, width: f32, height: f32) {
        let right = left + width;
        let bottom = self.top + height;
        let corners = [
            [left, self.top],
            [right, self.top],
            [right, bottom],
            [left, bottom],
        ];
        self.sheet.stroke(&corners, true, EDGE, EDGE_SHADE);
    }

    /// Text in a cell, set smaller where it is wider than the cell.
    fn fitted(&mut self, text: &str, left: f32, top: f32, width: f32) {
        let room = width - 2.0 * CELL_PAD;
        let natural = self.sheet.width(text, TEXT_SIZE);
        let size = TEXT_SIZE * (room / natural.max(1.0)).min(1.0);
        self.sheet.text(text, size, left + CELL_PAD, top);
    }

    fn cell(&mut self, label: &str, value: &str, left: f32, width: f32, height: f32) {
        self.frame(left, width, height);
        let upper = self.top + 0.6;
        self.sheet.text(label, LABEL_SIZE, left + CELL_PAD, upper);
        let below = upper + Sheet::line_height(LABEL_SIZE);
        self.fitted(value, left, below, width);
    }

    /// The title block: two entries side by side, a wide one alone.
    pub(super) fn fields(&mut self, fields: &[Field]) {
        let half = USABLE / 2.0;
        let mut right_side = false;
        for field in fields {
            if !right_side {
                self.reserve(CELL_HEIGHT);
            }
            let left = if right_side { MARGIN + half } else { MARGIN };
            let width = if field.wide { USABLE } else { half };
            self.cell(&field.label, &field.value, left, width, CELL_HEIGHT);
            if right_side || field.wide {
                self.top += CELL_HEIGHT;
            }
            right_side = !right_side && !field.wide;
        }
        if right_side {
            self.top += CELL_HEIGHT;
        }
        self.top += 1.5 * BLOCK_GAP;
    }

    /// One point of a list: a dash and the text set in behind it.
    pub(super) fn point(&mut self, text: &str) {
        self.reserve(Sheet::line_height(TEXT_SIZE));
        self.sheet.text("\u{2013}", TEXT_SIZE, MARGIN, self.top);
        self.indented(text, TEXT_SIZE, POINT_INDENT);
        self.top += 0.2 * BLOCK_GAP;
    }

    /// One line for every signature; all of them stay on one page.
    pub(super) fn signatures(&mut self, lines: &[Signature]) {
        self.top += 2.0 * BLOCK_GAP;
        self.reserve(lines.len() as f32 * SIGN_HEIGHT);
        for line in lines {
            let cells = [
                (line.role.as_str(), ""),
                (tr("report.name"), line.name.as_str()),
                (tr("report.day"), ""),
                (tr("report.signature"), ""),
            ];
            let mut left = MARGIN;
            for ((label, value), share) in cells.into_iter().zip(SIGN_SHARES) {
                let width = USABLE * share;
                self.cell(label, value, left, width, SIGN_HEIGHT);
                left += width;
            }
            self.top += SIGN_HEIGHT;
        }
        self.top += BLOCK_GAP;
    }
}
