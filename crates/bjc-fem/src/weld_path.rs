// BoltJointCheck - crates/bjc-fem/src/weld_path.rs
// The path of a joined loop: corners of its neighbours go in, ears go out.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::outline::{distance, Point};
use crate::weld_near::{foot, Segments};

/// Largest distance of an ear from the point it hangs on, in reaches.
const EAR: f64 = 3.0;
/// Largest number of points of an ear.
const EAR_POINTS: usize = 12;

/// Corners of the loops before that lie within `gap` of an edge of the
/// path go into the path.
pub fn threaded(path: Vec<Point>, near: &Segments, gap: f64, moved: &mut f64) -> Vec<Point> {
    let mut result = Vec::with_capacity(path.len());
    for (index, from) in path.iter().enumerate() {
        let to = path[(index + 1) % path.len()];
        result.push(*from);
        let mut between: Vec<(f64, Point)> = Vec::new();
        for corner in near.corners_around(*from, to, gap) {
            let (along, _, apart) = foot(corner, *from, to);
            let inner = corner != *from && corner != to && along > 0.0 && along < 1.0;
            if inner && apart < gap {
                *moved = moved.max(apart);
                between.push((along, corner));
            }
        }
        between.sort_by(|first, second| first.0.total_cmp(&second.0));
        result.extend(between.into_iter().map(|(_, corner)| corner));
    }
    trimmed(result, 2.0 * EAR * gap, moved)
}

/// Takes out points that follow themselves and ears: stretches on which
/// the path leaves a point and comes back to it without going further
/// than `span` from it. An ear hangs on the loop by one point only.
fn trimmed(mut path: Vec<Point>, span: f64, moved: &mut f64) -> Vec<Point> {
    // Every turn removes at least one point.
    loop {
        path.dedup();
        while path.len() > 1 && path.first() == path.last() {
            path.pop();
        }
        let count = path.len();
        let mut ear = None;
        'search: for from in 0..count {
            for length in 2..count.min(EAR_POINTS + 2) {
                let to = (from + length) % count;
                if path[from] != path[to] {
                    continue;
                }
                let tips = (1..length).map(|step| path[(from + step) % count]);
                let far = tips
                    .map(|tip| distance(tip, path[from]))
                    .fold(0.0, f64::max);
                if far <= span {
                    ear = Some((from, length, far));
                    break 'search;
                }
            }
        }
        let Some((from, length, far)) = ear.filter(|_| count > 2) else {
            return path;
        };
        *moved = moved.max(far);
        let gone: Vec<usize> = (1..=length).map(|step| (from + step) % count).collect();
        let mut index = 0;
        path.retain(|_| {
            index += 1;
            !gone.contains(&(index - 1))
        });
    }
}
