// BoltJointCheck - crates/bjc-fem/examples/same_mesh/deck.rs
// CalculiX input of a kernel model: the same nodes, elements and constraints.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Node `i` of the kernel is node `i + 1` of the deck; the elements keep
//! their node order, which is the one of C3D10. A coupling becomes two more
//! nodes, one for the displacements and one for the rotations of its
//! reference point, and equations, see `couplings`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use bjc_fem::{Dof, Model};

use crate::couplings::{equations, Equation};
use crate::frames;
use crate::springs;

/// A node of the deck (counted from zero) and an axis 0 to 2.
pub type Place = (usize, usize);

/// Spring between two places: its force is the stiffness times the
/// displacement of the second place minus that of the first.
pub struct Spring {
    pub first: Place,
    pub second: Place,
    pub stiffness: f64,
}

/// One-sided spring along the bolt axis between the nodes of a pair: it
/// pushes the second node away from the first with the stiffness times the
/// overlap and carries no tension.
pub struct Gap {
    pub lower: usize,
    pub upper: usize,
    pub stiffness: f64,
}

pub struct Deck {
    pub nodes: Vec<[f64; 3]>,
    pub springs: Vec<Spring>,
    /// Springs from one place to the ground.
    pub grounds: Vec<(Place, f64)>,
    pub gaps: Vec<Gap>,
    /// Whether the step follows the geometry, which CalculiX needs to
    /// iterate on gaps.
    pub nonlinear: bool,
    pub loads: Vec<(Place, f64)>,
    /// Nodes with an own frame, whose supports are local.
    pub frames: Vec<(usize, [[f64; 3]; 3])>,
    elements: Vec<[usize; 10]>,
    materials: Vec<(f64, f64)>,
    element_material: Vec<usize>,
    held: Vec<Place>,
    equations: Vec<Equation>,
    mesh_nodes: usize,
}

/// A number in at most twenty characters, the width CalculiX reads.
pub fn number(value: f64) -> String {
    format!("{value:.12e}")
}

impl Deck {
    /// The deck of the model with its loads; springs are added by the caller.
    pub fn from_model(model: &Model) -> Result<Deck, String> {
        let mesh_nodes = model.nodes.len();
        let mut deck = Deck {
            nodes: model.nodes.to_vec(),
            springs: Vec::new(),
            grounds: Vec::new(),
            gaps: Vec::new(),
            nonlinear: false,
            frames: model.frames.clone(),
            loads: Vec::new(),
            elements: model.elements.to_vec(),
            materials: model
                .materials
                .iter()
                .map(|material| (material.modulus, material.poisson))
                .collect(),
            element_material: model.element_material.clone(),
            held: Vec::new(),
            equations: Vec::new(),
            mesh_nodes,
        };
        for coupling in &model.couplings {
            deck.nodes.push(coupling.point);
            deck.nodes.push(coupling.point);
        }
        for (dof, value) in &model.supports {
            if *value != 0.0 {
                return Err("a support with a value other than zero".to_string());
            }
            let place = deck.place(*dof);
            deck.held.push(place);
        }
        deck.equations = equations(model, mesh_nodes, &deck.held)?;
        for (dof, value) in &model.loads {
            let place = deck.place(*dof);
            deck.loads.push((place, *value));
        }
        Ok(deck)
    }

    /// Where a degree of freedom of the kernel lives in the deck.
    pub fn place(&self, dof: Dof) -> Place {
        match dof {
            // A local axis is one of the node's frame, see `frames`.
            Dof::Node { node, axis } | Dof::Local { node, axis } => (node, axis),
            Dof::Reference {
                coupling,
                component,
            } => (
                self.mesh_nodes + 2 * coupling + component / 3,
                component % 3,
            ),
        }
    }

    /// The input file: one static step that prints the displacements of
    /// all nodes and the reactions of the held ones. It is linear unless
    /// the deck holds gaps.
    pub fn equations(&self) -> &[Equation] {
        &self.equations
    }

    pub fn text(&self) -> Result<String, String> {
        frames::check(self)?;
        let mut text = String::from("*NODE, NSET=NALL\n");
        for (index, node) in self.nodes.iter().enumerate() {
            let [x, y, z] = node.map(number);
            let _ = writeln!(text, "{}, {x}, {y}, {z}", index + 1);
        }
        for material in 0..self.materials.len() {
            let _ = writeln!(text, "*ELEMENT, TYPE=C3D10, ELSET=M{material}");
            for (index, element) in self.elements.iter().enumerate() {
                if self.element_material[index] == material {
                    let nodes: Vec<String> =
                        element.iter().map(|node| (node + 1).to_string()).collect();
                    let _ = writeln!(text, "{}, {}", index + 1, nodes.join(", "));
                }
            }
            let (modulus, poisson) = self.materials[material];
            let _ = writeln!(text, "*MATERIAL, NAME=MAT{material}\n*ELASTIC");
            let _ = writeln!(text, "{}, {}", number(modulus), number(poisson));
            let _ = writeln!(
                text,
                "*SOLID SECTION, ELSET=M{material}, MATERIAL=MAT{material}"
            );
        }
        frames::write(self, &mut text);
        if !self.equations.is_empty() {
            text.push_str("*EQUATION\n");
        }
        for terms in &self.equations {
            let _ = writeln!(text, "{}", terms.len());
            let words: Vec<String> = terms
                .iter()
                .map(|((node, axis), factor)| {
                    format!("{}, {}, {}", node + 1, axis + 1, number(*factor))
                })
                .collect();
            // CalculiX reads at most four terms per line.
            for line in words.chunks(4) {
                let _ = writeln!(text, "{}", line.join(", "));
            }
        }
        springs::write(self, self.elements.len(), &mut text);
        text.push_str("*NSET, NSET=NHELD\n");
        let mut held_nodes: Vec<usize> = self.held.iter().map(|place| place.0 + 1).collect();
        held_nodes.sort_unstable();
        held_nodes.dedup();
        for node in &held_nodes {
            let _ = writeln!(text, "{node}");
        }
        text.push_str("*BOUNDARY\n");
        for (node, axis) in &self.held {
            let _ = writeln!(text, "{}, {}, {}, 0.0", node + 1, axis + 1, axis + 1);
        }
        text.push_str(if self.nonlinear {
            "*STEP, NLGEOM, INC=1000\n*STATIC\n0.1, 1., 1e-6, 0.25\n"
        } else {
            "*STEP\n*STATIC\n"
        });
        let mut sums: BTreeMap<Place, f64> = BTreeMap::new();
        for (place, value) in &self.loads {
            *sums.entry(*place).or_insert(0.0) += value;
        }
        text.push_str("*CLOAD\n");
        for ((node, axis), value) in &sums {
            let _ = writeln!(text, "{}, {}, {}", node + 1, axis + 1, number(*value));
        }
        text.push_str("*NODE PRINT, NSET=NALL, GLOBAL=YES\nU\n");
        text.push_str("*NODE PRINT, NSET=NHELD, GLOBAL=NO\nRF\n*END STEP\n");
        Ok(text)
    }
}
