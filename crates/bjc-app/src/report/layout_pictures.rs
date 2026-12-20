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

impl Flow<'_> {
    pub(super) fn pictures(&mut self, pictures: &[Picture]) {
        let width = (USABLE - GAP * (PER_ROW - 1) as f32) / PER_ROW as f32;
        for row in pictures.chunks(PER_ROW) {
            // Millimetres per pixel of every picture of the row.
            let scale = |picture: &Picture| {
                let image = &picture.image;
                (width / image.width as f32).min(HIGHEST / image.height as f32)
            };
            let heights = row
                .iter()
                .map(|picture| scale(picture) * picture.image.height as f32);
            let height = heights.fold(0.0, f32::max);
            let caption = Sheet::line_height(TEXT_SIZE) + 1.0;
            let label = Sheet::line_height(LABEL_SIZE);
            self.reserve(caption + height + BAR_GAP + BAR_HEIGHT + 2.0 * label);
            for (index, picture) in row.iter().enumerate() {
                let left = MARGIN + index as f32 * (width + GAP);
                self.sheet.text(&picture.caption, TEXT_SIZE, left, self.top);
                let size = [picture.image.width, picture.image.height]
                    .map(|side| scale(picture) * side as f32);
                let corner = [
                    left + (width - size[0]) / 2.0,
                    self.top + caption + (height - size[1]) / 2.0,
                ];
                self.sheet.image(&picture.image, corner, size);
                let bar_top = self.top + caption + height + BAR_GAP;
                self.sheet
                    .image(&picture.bar, [left, bar_top], [width, BAR_HEIGHT]);
                let label_top = bar_top + BAR_HEIGHT + 0.5;
                let [low, high] = &picture.ends;
                let right = left + width - self.sheet.width(high, LABEL_SIZE);
                let middle = left + (width - self.sheet.width(&picture.note, LABEL_SIZE)) / 2.0;
                self.sheet.text(low, LABEL_SIZE, left, label_top);
                self.sheet
                    .text(&picture.note, LABEL_SIZE, middle, label_top);
                self.sheet.text(high, LABEL_SIZE, right, label_top);
            }
            self.top += caption + height + BAR_GAP + BAR_HEIGHT + label + 1.5 * BLOCK_GAP;
        }
    }
}
