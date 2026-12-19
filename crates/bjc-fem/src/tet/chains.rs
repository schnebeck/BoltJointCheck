// BoltJointCheck - crates/bjc-fem/src/tet/chains.rs
// Boundary chains of a face and the polygon of their corners.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chain is a closed loop of boundary edges of a face with the material
//! on its left. Points the division put on a loop edge are straight
//! continuations; the corners are the points where the chain turns. Two
//! chains at different heights bound the same wall when their
//! lexicographically smallest corners coincide: the corners are points of
//! the frame loops and lie bit for bit alike at every height.

use std::collections::{HashMap, HashSet};

use crate::outline::Point;

/// Turns below this share of the edge lengths count as straight.
const STRAIGHT: f64 = 1e-9;

/// Closed boundary chains of the triangles, as vertex lists; the vertex
/// where two chains touch as error.
pub fn chains(triangles: &[[usize; 3]]) -> Result<Vec<Vec<usize>>, usize> {
    let mut directed = HashSet::with_capacity(3 * triangles.len());
    for [a, b, c] in triangles {
        directed.extend([(*a, *b), (*b, *c), (*c, *a)]);
    }
    let mut next: HashMap<usize, usize> = HashMap::new();
    for (from, to) in &directed {
        if !directed.contains(&(*to, *from)) && next.insert(*from, *to).is_some() {
            return Err(*from);
        }
    }
    let mut starts: Vec<usize> = next.keys().copied().collect();
    starts.sort_unstable();
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for start in starts {
        if seen.contains(&start) {
            continue;
        }
        let mut chain = vec![start];
        seen.insert(start);
        let mut at = next[&start];
        while at != start && chain.len() <= next.len() {
            chain.push(at);
            seen.insert(at);
            at = *next.get(&at).ok_or(at)?;
        }
        result.push(chain);
    }
    Ok(result)
}

/// Positions in the chain where it turns.
pub fn corners(points: &[Point], chain: &[usize]) -> Vec<usize> {
    let count = chain.len();
    let turns = |at: &usize| {
        let [before, here, after] =
            [count + at - 1, *at, at + 1].map(|index| points[chain[index % count]]);
        let one = [here[0] - before[0], here[1] - before[1]];
        let two = [after[0] - here[0], after[1] - here[1]];
        let cross = one[0] * two[1] - one[1] * two[0];
        cross.abs() > STRAIGHT * one[0].hypot(one[1]) * two[0].hypot(two[1])
    };
    (0..count).filter(turns).collect()
}

/// The smallest corner of the chain, as bits of its coordinates.
pub fn key(points: &[Point], chain: &[usize]) -> Option<[u64; 2]> {
    let corner = |at: &usize| points[chain[*at]];
    let smallest = corners(points, chain)
        .iter()
        .map(corner)
        .min_by(|one, two| one[0].total_cmp(&two[0]).then(one[1].total_cmp(&two[1])))?;
    Some(smallest.map(f64::to_bits))
}

/// Corners of the chain in its order, starting at the smallest one.
pub fn guide(points: &[Point], chain: &[usize]) -> Vec<Point> {
    let mut found: Vec<Point> = corners(points, chain)
        .iter()
        .map(|at| points[chain[*at]])
        .collect();
    let first = (0..found.len()).min_by(|one, two| {
        let (one, two) = (found[*one], found[*two]);
        one[0].total_cmp(&two[0]).then(one[1].total_cmp(&two[1]))
    });
    found.rotate_left(first.unwrap_or(0));
    found
}
