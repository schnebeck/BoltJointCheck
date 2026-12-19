// BoltJointCheck - crates/bjc-fem/tests/common/mod.rs
// Test helper: a box meshed with ten-node tetrahedra, optionally distorted.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(dead_code)]

use std::collections::HashMap;

use bjc_fem::extrude::volume6;

pub struct Block {
    pub nodes: Vec<[f64; 3]>,
    pub elements: Vec<[usize; 10]>,
    pub size: [f64; 3],
}

impl Block {
    /// Nodes whose coordinate along `axis` equals `value`.
    pub fn plane(&self, axis: usize, value: f64) -> Vec<usize> {
        let near = |node: &usize| (self.nodes[*node][axis] - value).abs() < 1e-9 * self.size[axis];
        (0..self.nodes.len()).filter(near).collect()
    }

    /// Nodes on the surface of the box.
    pub fn surface(&self) -> Vec<usize> {
        let outside = |node: &usize| {
            let place = self.nodes[*node];
            (0..3).any(|axis| {
                place[axis].abs() < 1e-9 * self.size[axis]
                    || (place[axis] - self.size[axis]).abs() < 1e-9 * self.size[axis]
            })
        };
        (0..self.nodes.len()).filter(outside).collect()
    }
}

/// Deterministic value between -0.5 and 0.5 for a counter.
fn scatter(seed: usize) -> f64 {
    let mixed = (seed as u64)
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    ((mixed >> 33) as f64) / (1u64 << 31) as f64 - 0.5
}

/// Box from the origin to `size` with `cells` cubes per axis, each cut into
/// six tetrahedra. `distortion` moves the inner corners by that share of a
/// cell; the edges stay straight.
pub fn block(size: [f64; 3], cells: [usize; 3], distortion: f64) -> Block {
    let count = [cells[0] + 1, cells[1] + 1, cells[2] + 1];
    let index = |i: usize, j: usize, k: usize| (i * count[1] + j) * count[2] + k;
    let mut nodes = Vec::new();
    for i in 0..count[0] {
        for j in 0..count[1] {
            for k in 0..count[2] {
                let grid = [i, j, k];
                let inner = (0..3).all(|axis| grid[axis] > 0 && grid[axis] < cells[axis]);
                let place = |axis: usize| {
                    let step = size[axis] / cells[axis] as f64;
                    let shift = if inner {
                        distortion * step * scatter(3 * index(i, j, k) + axis)
                    } else {
                        0.0
                    };
                    grid[axis] as f64 * step + shift
                };
                nodes.push([place(0), place(1), place(2)]);
            }
        }
    }
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut mids: HashMap<(usize, usize), usize> = HashMap::new();
    let mut elements = Vec::new();
    for i in 0..cells[0] {
        for j in 0..cells[1] {
            for k in 0..cells[2] {
                for order in orders {
                    let mut at = [i, j, k];
                    let mut corners = [index(i, j, k); 4];
                    for (step, axis) in order.iter().enumerate() {
                        at[*axis] += 1;
                        corners[step + 1] = index(at[0], at[1], at[2]);
                    }
                    if volume6(corners.map(|node| nodes[node])) < 0.0 {
                        corners.swap(1, 2);
                    }
                    let [a, b, c, d] = corners;
                    let mut element = [a, b, c, d, 0, 0, 0, 0, 0, 0];
                    for (slot, (first, second)) in [(a, b), (b, c), (c, a), (a, d), (b, d), (c, d)]
                        .iter()
                        .enumerate()
                    {
                        let key = (*first.min(second), *first.max(second));
                        let next = nodes.len();
                        let node = *mids.entry(key).or_insert(next);
                        if node == next {
                            let [p, q] = [nodes[*first], nodes[*second]];
                            nodes.push([
                                (p[0] + q[0]) / 2.0,
                                (p[1] + q[1]) / 2.0,
                                (p[2] + q[2]) / 2.0,
                            ]);
                        }
                        element[4 + slot] = node;
                    }
                    elements.push(element);
                }
            }
        }
    }
    Block {
        nodes,
        elements,
        size,
    }
}
