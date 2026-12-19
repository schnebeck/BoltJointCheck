// BoltJointCheck - crates/bjc-app/src/report/layout_verdict.rs
// The overall verdict at the head of the report, in a coloured frame.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Green when the verification is passed, red with the failing rows when it
//! is not; the frame tells the verdict apart on a print in grey as well.

use super::layout::{Flow, BLOCK_GAP, HEADING_SIZE, MARGIN, TEXT_SIZE, USABLE};
use super::sheet::Sheet;
use crate::verdict::{Outcome, Verdict};

/// Room inside the frame of the verdict and the thickness of its edge.
const VERDICT_PAD: f32 = 2.5;
const VERDICT_EDGE: f32 = 1.2;
const GREEN: [f32; 3] = [0.1, 0.5, 0.2];
const RED: [f32; 3] = [0.75, 0.1, 0.1];
const AMBER: [f32; 3] = [0.7, 0.45, 0.0];

impl Flow<'_> {
    /// The verdict in a coloured frame: its headline, then its lines.
    pub(super) fn verdict(&mut self, found: &Verdict) {
        let colour = match found.outcome {
            Outcome::Passed => Some(GREEN),
            Outcome::Warned => Some(AMBER),
            Outcome::Failed => Some(RED),
            Outcome::Pending => None,
        };
        let lines = 1 + found.lines.len();
        self.top += BLOCK_GAP;
        // Room for every line wrapped once, so that the frame stays on one page.
        self.reserve(2.0 * lines as f32 * Sheet::line_height(TEXT_SIZE) + 2.0 * VERDICT_PAD);
        let start = self.top;
        self.top += VERDICT_PAD;
        self.sheet.colour(colour);
        self.paragraph(&found.headline, HEADING_SIZE);
        for line in &found.lines {
            self.paragraph(line, TEXT_SIZE);
        }
        self.top += VERDICT_PAD;
        let [left, right] = [MARGIN - VERDICT_PAD, MARGIN + USABLE + VERDICT_PAD];
        let corners = [
            [left, start],
            [right, start],
            [right, self.top],
            [left, self.top],
        ];
        self.sheet.stroke_coloured(&corners, VERDICT_EDGE);
        self.sheet.colour(None);
        self.top += BLOCK_GAP;
    }
}
