// BoltJointCheck - crates/bjc-fem/src/tet/shell.rs
// Shells of the surface mesh and the store of their common points.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

pub use tet_mesher::Face;

use crate::tet::level::Level;

/// Body or structure a shell bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Body(usize),
    Adjoining(usize),
}

/// Closed shell with outward normals; corners index the common points.
#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    pub part: Part,
    pub triangles: Vec<[usize; 3]>,
    pub faces: Vec<Face>,
}

impl Shell {
    /// The shell for the mesher as the part `index`, with the kinds of
    /// its triangles.
    pub fn mesher(&self, index: usize) -> tet_mesher::Shell {
        tet_mesher::Shell::new(index, self.triangles.clone()).with_faces(self.faces.clone())
    }
}

/// Common points of all shells. A point of a level is stored once, so
/// faces of two parts at one height share it.
#[derive(Debug, Clone, Default)]
pub struct Store {
    pub points: Vec<[f64; 3]>,
    keys: HashMap<(usize, usize), usize>,
}

impl Store {
    /// The point of vertex `vertex` of level `level`.
    pub fn level_point(&mut self, levels: &[Level], level: usize, vertex: usize) -> usize {
        let next = self.points.len();
        let index = *self.keys.entry((level, vertex)).or_insert(next);
        if index == next {
            let plane = &levels[level];
            let [x, z] = plane.points[vertex];
            self.points.push([x, plane.height, z]);
        }
        index
    }

    /// A point of its own.
    pub fn fresh(&mut self, point: [f64; 3]) -> usize {
        self.points.push(point);
        self.points.len() - 1
    }
}
