// BoltJointCheck - crates/bjc-app/tests/drawn/mod.rs
// Collects the texts that a frame draws, for tests of the window.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(dead_code)]

use eframe::egui::epaint::ClippedShape;
use eframe::egui::{Pos2, Rect, Shape};

/// A text of one frame and where its centre stands.
pub struct Drawn {
    pub text: String,
    pub at: Pos2,
}

fn collect(shape: &Shape, clip: Rect, found: &mut Vec<Drawn>) {
    match shape {
        Shape::Vec(shapes) => {
            for inner in shapes {
                collect(inner, clip, found);
            }
        }
        Shape::Text(text) => {
            let at = text.pos + text.galley.size() / 2.0;
            if clip.contains(at) {
                found.push(Drawn {
                    text: text.galley.text().to_string(),
                    at,
                });
            }
        }
        _ => {}
    }
}

/// The texts among `shapes` whose centre lies inside their clip rectangle.
pub fn texts(shapes: &[ClippedShape]) -> Vec<Drawn> {
    let mut found = Vec::new();
    for clipped in shapes {
        collect(&clipped.shape, clipped.clip_rect, &mut found);
    }
    found
}
