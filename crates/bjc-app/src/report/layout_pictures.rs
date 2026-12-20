// BoltJointCheck - crates/bjc-app/src/report/layout_pictures.rs
// Pictures side by side on the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every picture has its caption above and its colour bar with the ends of
//! the scale below. The pictures of a row stay on one page.

use super::breaks::Part;
use super::layout::{Flow, BLOCK_GAP, MARGIN, TEXT_SIZE, USABLE};
use super::pictures::Picture;
use super::sheet::Sheet;

/// Pictures in a row and the room between them.
const PER_ROW: usize = 2;
const GAP: f32 = 8.0;
/// Largest height of a picture.
const HIGHEST: f32 = 70.0;
const BAR_HEIGHT: f32 = 3.0;
const BAR_GAP: f32 = 2.0;
const LABEL_SIZE: f32 = 8.0;

/// Width of one picture.
const WIDTH: f32 = (USABLE - GAP * (PER_ROW - 1) as f32) / PER_ROW as f32;
/// Height of the caption with the room below it.
const CAPTION: f32 = Sheet::line_height(TEXT_SIZE) + 1.0;

/// Width and height of the picture on the page.
fn size(picture: &Picture) -> [f32; 2] {
    let pixels = [picture.image.width as f32, picture.image.height as f32];
    let scale = (WIDTH / pixels[0]).min(HIGHEST / pixels[1]);
    pixels.map(|side| scale * side)
}

/// Height of the highest picture of a row.
fn highest(row: &[Picture]) -> f32 {
    row.iter()
        .map(|picture| size(picture)[1])
        .fold(0.0, f32::max)
}

impl Flow<'_> {
    /// Height of the first row of pictures.
    pub(super) fn pictures_start(pictures: &[Picture]) -> f32 {
        let row = &pictures[..pictures.len().min(PER_ROW)];
        CAPTION + highest(row) + BAR_GAP + BAR_HEIGHT + 2.0 * Sheet::line_height(LABEL_SIZE)
    }

    pub(super) fn pictures(&mut self, pictures: &[Picture]) {
        for row in pictures.chunks(PER_ROW) {
            let height = highest(row);
            self.reserve(Self::pictures_start(row));
            for (index, picture) in row.iter().enumerate() {
                let left = MARGIN + index as f32 * (WIDTH + GAP);
                self.picture(picture, left, height);
            }
            let label = Sheet::line_height(LABEL_SIZE);
            self.top += CAPTION + height + BAR_GAP + BAR_HEIGHT + label;
            self.note(Part::Figure);
            self.top += 1.5 * BLOCK_GAP;
        }
    }

    /// One picture in the middle of a place of the given height.
    fn picture(&mut self, picture: &Picture, left: f32, height: f32) {
        self.sheet.text(&picture.caption, TEXT_SIZE, left, self.top);
        let own = size(picture);
        let corner = [
            left + (WIDTH - own[0]) / 2.0,
            self.top + CAPTION + (height - own[1]) / 2.0,
        ];
        self.sheet.image(&picture.image, corner, own);
        let bar = [left, self.top + CAPTION + height + BAR_GAP];
        self.sheet.image(&picture.bar, bar, [WIDTH, BAR_HEIGHT]);
        let below = bar[1] + BAR_HEIGHT + 0.5;
        let [low, high] = &picture.ends;
        let free = |text: &str| WIDTH - self.sheet.width(text, LABEL_SIZE);
        let places = [
            (low, 0.0),
            (&picture.note, free(&picture.note) / 2.0),
            (high, free(high)),
        ];
        for (text, indent) in places {
            self.sheet.text(text, LABEL_SIZE, left + indent, below);
        }
    }
}
