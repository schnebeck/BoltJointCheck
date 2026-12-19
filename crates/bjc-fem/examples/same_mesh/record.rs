// BoltJointCheck - crates/bjc-fem/examples/same_mesh/record.rs
// The kernel's result of a model, written beside its CalculiX input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! One line per value, with the node numbers of the deck:
//! `move,node,ux,uy,uz`, `reaction,node,axis,value`,
//! `pair,lower,upper,stiffness,closed`,
//! `bolt,name,foot,head,preload,stiffness,stretch before,force`,
//! in the second step of a bolt `places,name,` with twelve node and axis
//! pairs of its foot and head, `matrix,name,` with its stiffness row by
//! row, `held,name,` with the end forces that hold the first state and
//! `ends,name,` with the kernel's end forces less these, and
//! `seconds,value`. The rotations of a reference point are the
//! displacements of its second node.

use std::fmt::Write as _;
use std::path::Path;

#[derive(Default)]
pub struct Record {
    text: String,
}

impl Record {
    /// Displacements of the mesh nodes and motions of the reference points.
    pub fn moves(&mut self, moves: &[[f64; 3]], references: &[[f64; 6]]) {
        let mut node = 0;
        let mut line = |values: [f64; 3]| {
            node += 1;
            let [x, y, z] = values;
            let _ = writeln!(self.text, "move,{node},{x:e},{y:e},{z:e}");
        };
        for values in moves {
            line(*values);
        }
        for motion in references {
            line([motion[0], motion[1], motion[2]]);
            line([motion[3], motion[4], motion[5]]);
        }
    }

    pub fn line(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        std::fs::write(path, &self.text).map_err(|error| format!("{}: {error}", path.display()))
    }
}
