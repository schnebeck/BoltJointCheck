// BoltJointCheck - crates/bjc-app/src/report/layout_diagram.rs
// The joint diagram on a page of the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Both panels stand side by side below their caption, on one page.

use super::breaks::Part;
use super::layout::{Flow, BLOCK_GAP, MARGIN, TEXT_SIZE, USABLE};
use super::sheet::Sheet;
use crate::joint_diagram::{Drawing, Panel, PANEL, WORD_SIZE};

const CAPTION: f32 = Sheet::line_height(TEXT_SIZE) + 1.0;

impl Flow<'_> {
    /// Height of a diagram with its caption.
    pub(super) const DIAGRAM_ROOM: f32 = CAPTION + PANEL[1];

    pub(super) fn diagram(&mut self, drawing: &Drawing) {
        self.sheet
            .text(&drawing.caption, TEXT_SIZE, MARGIN, self.top);
        self.top += CAPTION;
        self.note(Part::Caption);
        let step = USABLE - PANEL[0];
        for (index, panel) in drawing.panels.iter().enumerate() {
            self.panel(panel, [MARGIN + index as f32 * step, self.top]);
        }
        self.sheet.colour(None);
        self.top += PANEL[1];
        self.note(Part::Figure);
        self.top += BLOCK_GAP;
    }

    fn panel(&self, panel: &Panel, corner: [f32; 2]) {
        let place = |at: [f32; 2]| [corner[0] + at[0], corner[1] + at[1]];
        for stroke in &panel.strokes {
            let colour = stroke.ink.colour();
            let share = |channel: u8| f32::from(channel) / f32::from(u8::MAX);
            self.sheet
                .colour(colour.map(|channels| channels.map(share)));
            let ends = [place(stroke.from), place(stroke.to)];
            self.sheet.stroke_coloured(&ends, stroke.width);
        }
        self.sheet.colour(None);
        for word in &panel.words {
            let [mut left, top] = place(word.at);
            if word.flush_right {
                left -= self.sheet.width(&word.text, WORD_SIZE);
            }
            self.sheet.text(&word.text, WORD_SIZE, left, top);
        }
    }
}
