// BoltJointCheck - crates/bjc-fem/src/tet/wall.rs
// Graded triangulation of a vertical wall in its unrolled plane.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A wall stands on a closed chain of a lower face and ends at the chain
//! of an upper face along the same curve. Unrolled it is a parallelogram
//! of arc length s and height y: its rims are the two chains as they are,
//! its sides are one seam line from the lower point nearest to s = 0 up to
//! the upper point at s = 0, once at the start and once shifted by the
//! length. Both copies of the seam carry the same points, which closes the
//! wall around. Every polygon corner gets a vertical column, so no triangle
//! leaves a flat facet; horizontal lines mark extra heights such as the end
//! of the engaged thread. Seam, columns and lines are spaced by the size
//! field at their place in space, and the inside is graded like a level.

use std::collections::HashMap;

use crate::finding::Finding;
use crate::outline::Point;
use crate::tet::cloud::Cloud;
use crate::tet::field::Field;
use crate::tet::girth::true_girth;
use crate::tet::level::Level;
use crate::tet::loops::fractions;
use crate::tet::shell::Store;
use crate::tet::unroll::{Guide, Unrolled};

/// A chain of a level.
#[derive(Debug, Clone, Copy)]
pub struct Side<'a> {
    pub level: usize,
    pub chain: &'a [usize],
}

/// Heights from `low` to `high` through the marks, spaced by `size`.
fn spaced(marks: &[f64], step: f64, size: &dyn Fn(f64) -> f64) -> Vec<f64> {
    let mut heights = vec![marks[0]];
    for pair in marks.windows(2) {
        let local = |share: f64| size(pair[0] + share * (pair[1] - pair[0]));
        let shares = fractions(pair[1] - pair[0], step, &local);
        heights.extend(
            shares
                .iter()
                .map(|share| pair[0] + share * (pair[1] - pair[0])),
        );
        heights.push(pair[1]);
    }
    heights
}

struct Rims {
    /// Arc length of the lower seam point.
    seam: f64,
}

fn rims(
    cloud: &mut Cloud,
    ids: &mut HashMap<usize, usize>,
    store: &mut Store,
    levels: &[Level],
    unrolled: &Unrolled,
    sides: [Side; 2],
) -> Result<Rims, Finding> {
    let length = unrolled.length();
    let mut seam = 0.0;
    for (index, side) in sides.iter().enumerate() {
        let plane = &levels[side.level];
        let mut rim: Vec<(f64, usize)> = side
            .chain
            .iter()
            .map(|vertex| (unrolled.along(plane.points[*vertex]), *vertex))
            .collect();
        let gap = |entry: &&(f64, usize)| entry.0.min(length - entry.0);
        let first = *rim
            .iter()
            .min_by(|one, two| gap(one).total_cmp(&gap(two)))
            .ok_or(Finding::Triangulation)?;
        let start = if first.0 <= length / 2.0 {
            first.0
        } else {
            first.0 - length
        };
        if index == 1 && start != 0.0 {
            return Err(Finding::Triangulation);
        }
        for entry in rim.iter_mut() {
            entry.0 = if entry.1 == first.1 {
                start
            } else {
                start + (entry.0 - start).rem_euclid(length)
            };
        }
        rim.sort_by(|one, two| one.0.total_cmp(&two.0));
        rim.push((start + length, first.1));
        let height = plane.height;
        let points: Vec<Point> = rim.iter().map(|(along, _)| [*along, height]).collect();
        for (handle, (_, vertex)) in cloud.polyline(&points, false)?.iter().zip(&rim) {
            let id = store.level_point(levels, side.level, *vertex);
            ids.entry(handle.index()).or_insert(id);
        }
        if index == 0 {
            seam = start;
        }
    }
    Ok(Rims { seam })
}

/// Outward triangles of the wall between the chains along the guide;
/// `stops` are extra heights inside it.
pub fn wall(
    store: &mut Store,
    levels: &[Level],
    field: &Field,
    sides: [Side; 2],
    guide: Guide,
    stops: &[f64],
    floor: f64,
) -> Result<Vec<[usize; 3]>, Finding> {
    let (low, high) = (levels[sides[0].level].height, levels[sides[1].level].height);
    if high <= low {
        return Err(Finding::Triangulation);
    }
    let unrolled = Unrolled::new(guide, [low, high]);
    let length = unrolled.length();
    let size = |point: Point| field.size_at(unrolled.at(point[0], point[1]));
    let mut cloud = Cloud::default();
    let mut ids: HashMap<usize, usize> = HashMap::new();
    let seam = rims(&mut cloud, &mut ids, store, levels, &unrolled, sides)?.seam;
    let edge = |height: f64| match height {
        _ if height <= low => seam,
        _ if height >= high => 0.0,
        _ => seam * (high - height) / (high - low),
    };
    let mut marks: Vec<f64> = stops
        .iter()
        .copied()
        .filter(|stop| *stop > low && *stop < high)
        .collect();
    marks.extend([low, high]);
    marks.sort_by(f64::total_cmp);
    let step = 0.25 * field.smallest().max(floor);
    let heights = spaced(&marks, step, &|height| size([edge(height), height]));
    let mut shared = Vec::with_capacity(heights.len());
    for shift in [0.0, length] {
        let points: Vec<Point> = heights
            .iter()
            .map(|height| [edge(*height) + shift, *height])
            .collect();
        for (row, handle) in cloud.polyline(&points, false)?.iter().enumerate() {
            let at = unrolled.at(points[row][0], heights[row]);
            let id = *ids
                .entry(handle.index())
                .or_insert_with(|| match shift == 0.0 {
                    true => store.fresh(at),
                    false => shared[row],
                });
            if shift == 0.0 {
                shared.push(id);
            }
        }
    }
    for corner in unrolled.corners() {
        let heights = spaced(&marks, step, &|height| size([*corner, height]));
        let points: Vec<Point> = heights.iter().map(|height| [*corner, *height]).collect();
        for (row, handle) in cloud.polyline(&points, false)?.iter().enumerate() {
            ids.entry(handle.index())
                .or_insert_with(|| store.fresh(unrolled.at(*corner, heights[row])));
        }
    }
    for mark in &marks[1..marks.len() - 1] {
        let start = edge(*mark);
        let mut breaks = vec![start];
        breaks.extend(
            unrolled
                .corners()
                .iter()
                .copied()
                .filter(|corner| *corner > start && *corner < start + length),
        );
        breaks.push(start + length);
        for pair in breaks.windows(2) {
            let local = |share: f64| size([pair[0] + share * (pair[1] - pair[0]), *mark]);
            let mut points = vec![[pair[0], *mark]];
            let shares = fractions(pair[1] - pair[0], step, &local);
            points.extend(
                shares
                    .iter()
                    .map(|share| [pair[0] + share * (pair[1] - pair[0]), *mark]),
            );
            points.push([pair[1], *mark]);
            cloud.polyline(&points, false)?;
        }
    }
    let inside = |point: Point| {
        let left = edge(point[1]);
        point[1] > low && point[1] < high && point[0] > left && point[0] < left + length
    };
    cloud.grade(&size, &inside, field.largest(), 0.0)?;
    let mesh = cloud.finish(floor)?;
    let mut id = |vertex: usize| {
        *ids.entry(vertex).or_insert_with(|| {
            let [along, height] = mesh.points[vertex];
            store.fresh(unrolled.at(along, height))
        })
    };
    let triangles: Vec<[usize; 3]> = mesh
        .triangles
        .iter()
        .map(|[a, b, c]| [id(*a), id(*c), id(*b)])
        .collect();
    if let Guide::Circle { center, radius, .. } = unrolled.guide {
        true_girth(store, &triangles, center, radius, [low, high]);
    }
    Ok(triangles)
}
