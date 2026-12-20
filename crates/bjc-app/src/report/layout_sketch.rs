// BoltJointCheck - crates/bjc-app/src/report/layout_sketch.rs
// Draws the top view of the joint with the names of bolts and loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::breaks::Part;
use super::labels::{self, Frame, Label};
use super::layout::{Flow, BLOCK_GAP, MARGIN, TEXT_SIZE, USABLE};
use super::sheet::Sheet;
use super::sketch::{Name, Sketch};
use crate::i18n::fill;

const NAME_SIZE: f32 = 8.0;
const SKETCH_HEIGHT: f32 = 62.0;
const LINE: f32 = 0.5;
/// Share of the height of a line that its letters fill.
const LETTERS: f32 = 0.75;

impl Flow<'_> {
    /// Height of the sketch with its caption.
    pub(super) const SKETCH_ROOM: f32 = SKETCH_HEIGHT + Sheet::line_height(TEXT_SIZE);

    /// The sketch keeps its proportions; around it stays room for a name on
    /// every side.
    pub(super) fn sketch(&mut self, sketch: &Sketch) {
        let caption = self.top;
        self.top += Sheet::line_height(TEXT_SIZE);
        self.note(Part::Caption);
        let letters = LETTERS * Sheet::line_height(NAME_SIZE);
        let width = |name: &Name| self.sheet.width(&name.text, NAME_SIZE);
        let widest = sketch.names.iter().map(width).fold(0.0, f32::max);
        let border = [widest + 2.0, letters + 2.0];
        let room = [USABLE - 2.0 * border[0], SKETCH_HEIGHT - 2.0 * border[1]];
        let span = [0, 1].map(|axis| (sketch.max[axis] - sketch.min[axis]).max(1.0));
        let scale = (f64::from(room[0]) / span[0]).min(f64::from(room[1]) / span[1]) as f32;
        let corner = [MARGIN + border[0], self.top + border[1]];
        let place = |point: &[f64; 2]| {
            [
                corner[0] + (point[0] - sketch.min[0]) as f32 * scale,
                corner[1] + (sketch.max[1] - point[1]) as f32 * scale,
            ]
        };
        let outlines: Vec<Vec<[f32; 2]>> = sketch
            .outlines
            .iter()
            .map(|outline| outline.iter().map(place).collect())
            .collect();
        for outline in &outlines {
            self.sheet.stroke(outline, true, LINE, 0.0);
        }
        let label = |name: &Name| Label {
            center: place(&name.center),
            radius: name.radius as f32 * scale,
            // The sketch counts upwards, the page downwards.
            away: [name.away[0] as f32, -name.away[1] as f32],
            size: [width(name), letters],
        };
        let marks: Vec<Label> = sketch.names.iter().map(label).collect();
        let bottom = corner[1] + span[1] as f32 * scale + border[1];
        let page = Frame {
            min: [MARGIN, self.top],
            max: [MARGIN + USABLE, bottom],
        };
        let frames = labels::place(&marks, &outlines, &page);
        let raise = (1.0 - LETTERS) / 2.0 * Sheet::line_height(NAME_SIZE);
        let mut title = sketch.caption.clone();
        if frames.iter().any(Option::is_none) {
            title = fill("report.sketch_crowded", &[&title]);
        }
        self.sheet.text(&title, TEXT_SIZE, MARGIN, caption);
        let found = sketch.names.iter().zip(frames);
        for (name, frame) in found.filter_map(|(name, frame)| Some((name, frame?))) {
            let [left, top] = frame.min;
            self.sheet.text(&name.text, NAME_SIZE, left, top - raise);
        }
        self.top = bottom;
        self.note(Part::Figure);
        self.top += BLOCK_GAP;
    }
}
