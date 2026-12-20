// BoltJointCheck - crates/bjc-app/src/report/raster.rs
// Triangles of the mesh view as a picture of pixels.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window paints its triangles from the back to the front; paper needs a
//! picture of its own. Every pixel takes the colour of the triangle that
//! lies nearest to the eye there. The picture is calculated at twice its
//! size and every four pixels become one, which smooths the outlines. It
//! is cut to what is drawn.

use crate::ui::camera::Projection;
use crate::ui::mesh_paint::{dim, Drawn};

/// Pixels calculated for one pixel of the picture along each side.
const FINER: usize = 2;
const WHITE: [f32; 3] = [255.0; 3];
/// Width of the edge of an element in calculated pixels and the share of
/// the colour that stays on it.
const EDGE: f64 = 0.8;
const EDGE_SHARE: f32 = 0.72;

/// A picture with three bytes per pixel, row by row from the top.
#[derive(Debug, Clone, PartialEq)]
pub struct Raster {
    pub width: usize,
    pub height: usize,
    pub bytes: Vec<u8>,
}

/// A triangle on the picture: across, down and towards the eye.
struct Flat {
    corners: [[f64; 3]; 3],
    colors: [[f32; 3]; 3],
    edged: bool,
}

struct Canvas {
    width: usize,
    height: usize,
    depth: Vec<f64>,
    pixels: Vec<[f32; 3]>,
}

impl Canvas {
    fn paint(&mut self, flat: &Flat) {
        let [a, b, c] = flat.corners;
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-9 {
            return;
        }
        let side = |from: [f64; 3], to: [f64; 3]| (to[0] - from[0]).hypot(to[1] - from[1]);
        // Height of the triangle above the side opposite to each corner.
        let heights = [side(b, c), side(c, a), side(a, b)].map(|side| area.abs() / side.max(1e-9));
        let reach = |axis: usize, most: usize| {
            let values = [a[axis], b[axis], c[axis]];
            let low = values.iter().copied().fold(f64::INFINITY, f64::min);
            let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let first = low.floor().max(0.0) as usize;
            first..(high.ceil().max(0.0) as usize).min(most)
        };
        for row in reach(1, self.height) {
            for column in reach(0, self.width) {
                let [x, y] = [column as f64 + 0.5, row as f64 + 0.5];
                let toward_b = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area;
                let toward_c = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area;
                let shares = [1.0 - toward_b - toward_c, toward_b, toward_c];
                if shares.iter().any(|share| *share < 0.0) {
                    continue;
                }
                let mixed = |value: fn(&[f64; 3]) -> f64| -> f64 {
                    let pairs = shares.iter().zip(&flat.corners);
                    pairs.map(|(share, corner)| share * value(corner)).sum()
                };
                let place = row * self.width + column;
                let depth = mixed(|corner| corner[2]);
                if depth <= self.depth[place] {
                    continue;
                }
                self.depth[place] = depth;
                let on_edge = flat.edged
                    && shares
                        .iter()
                        .zip(heights)
                        .any(|(share, height)| share * height < EDGE);
                let kept = if on_edge { EDGE_SHARE } else { 1.0 };
                self.pixels[place] = std::array::from_fn(|channel| {
                    let pairs = shares.iter().zip(&flat.colors);
                    let sum: f32 = pairs
                        .map(|(share, color)| *share as f32 * color[channel])
                        .sum();
                    kept * sum
                });
            }
        }
    }

    /// The mean of every group of calculated pixels.
    fn reduce(&self) -> Raster {
        let [width, height] = [self.width / FINER, self.height / FINER];
        let mut bytes = Vec::with_capacity(3 * width * height);
        for row in 0..height {
            for column in 0..width {
                for channel in 0..3 {
                    let mut sum = 0.0;
                    for part in 0..FINER * FINER {
                        let x = FINER * column + part % FINER;
                        let y = FINER * row + part / FINER;
                        sum += self.pixels[y * self.width + x][channel];
                    }
                    bytes.push((sum / (FINER * FINER) as f32).round() as u8);
                }
            }
        }
        Raster {
            width,
            height,
            bytes,
        }
    }
}

/// The triangles that face the eye, no wider and no higher than `most`
/// pixels; none without one.
pub fn render(drawn: &[Drawn], projection: &Projection, most: [usize; 2]) -> Option<Raster> {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    let mut flats = Vec::new();
    for item in drawn
        .iter()
        .filter(|item| projection.faces_eye(item.facing))
    {
        let light = projection.light(item.facing);
        let corners = item.corners.map(|corner| {
            let place = projection.point(corner);
            let found = [
                f64::from(place.x),
                f64::from(place.y),
                projection.depth(corner),
            ];
            for axis in 0..2 {
                low[axis] = low[axis].min(found[axis]);
                high[axis] = high[axis].max(found[axis]);
            }
            found
        });
        let colors = item.colors.map(|color| {
            let shaded = dim(color, light);
            [shaded.r(), shaded.g(), shaded.b()].map(f32::from)
        });
        flats.push(Flat {
            corners,
            colors,
            edged: item.edged,
        });
    }
    let span = [0, 1].map(|axis| high[axis] - low[axis]);
    if !span.iter().all(|side| side.is_finite() && *side > 0.0) {
        return None;
    }
    let finer = most.map(|side| (FINER * side) as f64);
    let scale = (finer[0] / span[0]).min(finer[1] / span[1]);
    let size = span.map(|side| ((side * scale / FINER as f64).ceil() as usize).max(1) * FINER);
    let mut canvas = Canvas {
        width: size[0],
        height: size[1],
        depth: vec![f64::NEG_INFINITY; size[0] * size[1]],
        pixels: vec![WHITE; size[0] * size[1]],
    };
    for mut flat in flats {
        for corner in &mut flat.corners {
            for axis in 0..2 {
                corner[axis] = (corner[axis] - low[axis]) * scale;
            }
        }
        canvas.paint(&flat);
    }
    Some(canvas.reduce())
}
