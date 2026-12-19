// BoltJointCheck - crates/bjc-fem/src/beam_chain.rs
// A bolt as a chain of beam pieces and end springs, condensed to its two ends.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 2:2014-12, 7.2.2.4, idealises the bolt piece by piece
//! with beams or springs that carry the resiliences of Blatt 1, 5.1.1. A
//! chain runs from the foot to the head; its links are beams with a length
//! and springs without one. A spring stands for the compliance of the load
//! transfer in the head or in the engaged thread: it yields axially, in
//! bending and in torsion and keeps the two sides together across the
//! axis. The inner nodes carry no load, so they are condensed out and the
//! chain acts on the two reference points like one beam element.
//!
//! Without loads between the ends the bending moment along the chain is
//! linear between the end moments; springs pass it on unchanged.

use fem_contact::beam::{stiffness, Matrix, Section};

/// Lateral stiffness of a spring relative to the stiffest beam entry; it
/// stands for a rigid connection across the axis.
const LATERAL: f64 = 1e6;

/// One link of the chain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Link {
    Beam(Section),
    /// Axial stiffness in N/mm, bending and torsional stiffness in N mm/rad.
    Spring {
        axial: f64,
        bending: f64,
        torsion: f64,
    },
}

fn spring_matrix(axial: f64, bending: f64, torsion: f64, lateral: f64) -> Matrix {
    let mut matrix = [[0.0; 12]; 12];
    let values = [lateral, axial, lateral, bending, torsion, bending];
    for (place, value) in values.into_iter().enumerate() {
        matrix[place][place] += value;
        matrix[place + 6][place + 6] += value;
        matrix[place][place + 6] -= value;
        matrix[place + 6][place] -= value;
    }
    matrix
}

fn largest_entry(links: &[Link]) -> f64 {
    let mut largest = 0.0_f64;
    for link in links {
        if let Link::Beam(section) = link {
            let matrix = stiffness(section);
            for (place, row) in matrix.iter().enumerate() {
                largest = largest.max(row[place].abs());
            }
        }
    }
    largest.max(1.0)
}

/// Stiffness matrix of the chain between its first and its last node.
pub fn chain(links: &[Link]) -> Matrix {
    if let [Link::Beam(section)] = links {
        return stiffness(section);
    }
    let lateral = LATERAL * largest_entry(links);
    let size = 6 * (links.len() + 1);
    let mut whole = vec![vec![0.0; size]; size];
    for (index, link) in links.iter().enumerate() {
        let matrix = match *link {
            Link::Beam(section) => stiffness(&section),
            Link::Spring {
                axial,
                bending,
                torsion,
            } => spring_matrix(axial, bending, torsion, lateral),
        };
        let start = 6 * index;
        for (row, values) in matrix.iter().enumerate() {
            for (column, value) in values.iter().enumerate() {
                whole[start + row][start + column] += value;
            }
        }
    }
    condense(whole, size)
}

/// Eliminates the inner nodes of the chain and keeps the six motions of
/// each end.
fn condense(mut whole: Vec<Vec<f64>>, size: usize) -> Matrix {
    let last = size - 6;
    for pivot in 6..last {
        let diagonal = whole[pivot][pivot];
        for row in 0..size {
            if row == pivot || whole[row][pivot] == 0.0 {
                continue;
            }
            let factor = whole[row][pivot] / diagonal;
            for column in 0..size {
                let value = whole[pivot][column];
                whole[row][column] -= factor * value;
            }
        }
        for index in 0..size {
            whole[index][pivot] = 0.0;
            whole[pivot][index] = 0.0;
        }
    }
    let kept = |place: usize| if place < 6 { place } else { last + place - 6 };
    std::array::from_fn(|row| std::array::from_fn(|column| whole[kept(row)][kept(column)]))
}
