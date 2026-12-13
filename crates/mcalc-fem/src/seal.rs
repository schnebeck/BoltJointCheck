// MCalc - crates/mcalc-fem/src/seal.rs
// O-ring force of the ring grooves as node forces that follow the gap.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The compressed O-ring pushes the groove floor down and the face of the
//! body above up. The force acts on two sets of nodes: the floor nodes of
//! the grooved body, and the nodes of the body above that lie in the
//! opening of the groove clear of its rims. The rim nodes of the body above
//! have contact partners and stay out.
//!
//! Every node of the body above pairs with the nearest floor node in plan;
//! their gap is the groove depth plus the difference of their motions
//! along y. The force per length at the node follows the law of the groove
//! (`SealLaw`) for that gap, and the node takes it times an equal share of
//! the centre line. Every floor node takes the force per length of its
//! nearest node above, scaled so that the floor carries the same total as
//! the face above. The contact rounds renew the forces from the motions of
//! the round before (`contact::JointRounds`); the soft ring changes its force
//! little over the small motions of the steel, so the renewal settles in a
//! few rounds.

use fem_contact::kernel::Base;
use fem_contact::{Dof, Error};
use mcalc_core::geometry::stack_layers;
use mcalc_core::groove::SealLaw;
use mcalc_core::model::Joint;
use mcalc_core::oring::{line_force, squeeze};

use crate::finding::Finding;
use crate::mesh::Mesh;

/// Height tolerance of a face node in mm.
const LEVEL: f64 = 1e-6;
/// Share of the groove width that the nodes of the body above keep from
/// the rims; it covers the mid-side nodes of the rim edges, which lie
/// inside the circle by the sagitta of their edge.
const RIM_SHARE: f64 = 0.02;
/// Relative change of the ring forces between two rounds that counts as
/// none.
const STEADY: f64 = 1e-3;

/// One groove with its loaded nodes.
#[derive(Debug, Clone)]
pub struct Seal {
    pub body: usize,
    law: SealLaw,
    depth: f64,
    length: f64,
    /// Cord diameter of an O-ring of the norm in the groove.
    cord: Option<f64>,
    floor: Vec<usize>,
    lid: Vec<usize>,
    /// Nearest floor node in plan of every node in `lid`.
    below: Vec<usize>,
    /// Place in `lid` of the nearest node above of every node in `floor`.
    above: Vec<usize>,
}

/// All grooves of the joint that carry a ring.
#[derive(Debug, Clone, Default)]
pub struct Seals {
    pub list: Vec<Seal>,
}

/// Total force and least squeeze of one groove in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SealState {
    pub force: f64,
    /// Least squeeze along the groove, with a ring of the norm.
    pub squeeze: Option<f64>,
}

/// Nodes of `body` at height `y` whose plan distance from `center` lies
/// in `radii`.
fn ring_nodes(mesh: &Mesh, body: usize, y: f64, center: [f64; 2], radii: [f64; 2]) -> Vec<usize> {
    let within = |node: &usize| {
        let [x, height, z] = mesh.nodes[*node];
        let radius = (x - center[0]).hypot(z - center[1]);
        (height - y).abs() < LEVEL && radius >= radii[0] && radius <= radii[1]
    };
    mesh.bodies[body].nodes.clone().filter(within).collect()
}

/// Place in `among` of the node nearest to `node` in plan.
fn nearest(mesh: &Mesh, node: usize, among: &[usize]) -> usize {
    let [x, _, z] = mesh.nodes[node];
    let mut best = (0, f64::MAX);
    for (place, other) in among.iter().enumerate() {
        let [ox, _, oz] = mesh.nodes[*other];
        let distance = (ox - x).hypot(oz - z);
        if distance < best.1 {
            best = (place, distance);
        }
    }
    best.0
}

impl Seals {
    /// The grooves with a ring force and their nodes, or the groove whose
    /// faces carry no node.
    pub fn build(mesh: &Mesh, joint: &Joint) -> Result<Seals, Finding> {
        let layers = stack_layers(joint);
        let mut list = Vec::new();
        for (index, body) in joint.bodies.iter().enumerate() {
            let Some(groove) = body.groove else {
                continue;
            };
            let law = groove.law();
            if law == SealLaw::None || index + 1 >= mesh.bodies.len() {
                continue;
            }
            let center = [body.x, body.z];
            let top = layers[index][1];
            let margin = RIM_SHARE * groove.width;
            let floor_radii = [groove.inner() - margin, groove.outer() + margin];
            let floor = ring_nodes(mesh, index, top - groove.depth, center, floor_radii);
            let lid_radii = [groove.inner() + margin, groove.outer() - margin];
            let lid = ring_nodes(mesh, index + 1, top, center, lid_radii);
            if floor.is_empty() || lid.is_empty() {
                return Err(Finding::Groove { body: index });
            }
            let below = lid
                .iter()
                .map(|node| floor[nearest(mesh, *node, &floor)])
                .collect();
            let above = floor
                .iter()
                .map(|node| nearest(mesh, *node, &lid))
                .collect();
            list.push(Seal {
                body: index,
                law,
                depth: groove.depth,
                length: groove.length(),
                cord: groove.ring.and_then(|ring| ring.ring()).map(|size| size.d2),
                floor,
                lid,
                below,
                above,
            });
        }
        Ok(Seals { list })
    }

    /// Force along y on every loaded node for the motions `moves`; without
    /// motions the gap is the groove depth.
    pub fn forces(&self, moves: Option<&[[f64; 3]]>) -> Vec<(usize, f64)> {
        let mut found = Vec::new();
        for seal in &self.list {
            seal.forces(moves, &mut found);
        }
        found
    }

    /// Adds the node forces to the forces of the system.
    pub fn apply(base: &Base, list: &[(usize, f64)], forces: &mut [f64]) -> Result<(), Error> {
        for (node, force) in list {
            let dof = Dof::Node {
                node: *node,
                axis: 1,
            };
            base.load(forces, dof, *force)?;
        }
        Ok(())
    }

    /// Whether two sets of node forces of the same seals agree.
    pub fn steady(before: &[(usize, f64)], after: &[(usize, f64)]) -> bool {
        let size: f64 = after.iter().map(|(_, force)| force.abs()).sum();
        let change: f64 = before
            .iter()
            .zip(after)
            .map(|(old, new)| (new.1 - old.1).abs())
            .sum();
        change <= STEADY * size
    }

    /// The state of every groove for the motions `moves`.
    pub fn states(&self, moves: &[[f64; 3]]) -> Vec<SealState> {
        self.list.iter().map(|seal| seal.state(moves)).collect()
    }
}

impl Seal {
    fn gap(&self, moves: Option<&[[f64; 3]]>, place: usize) -> f64 {
        let [lid, floor] = [self.lid[place], self.below[place]];
        let opened = moves.map_or(0.0, |moves| moves[lid][1] - moves[floor][1]);
        self.depth + opened
    }

    /// Force per length at every node above.
    fn lines(&self, moves: Option<&[[f64; 3]]>) -> Vec<f64> {
        let line = |place: usize| match self.law {
            SealLaw::None => 0.0,
            SealLaw::Constant(value) => value,
            SealLaw::Cord { modulus, cord } => {
                let squeezed = squeeze(cord, self.gap(moves, place));
                line_force(modulus, cord, squeezed)
            }
        };
        (0..self.lid.len()).map(line).collect()
    }

    fn forces(&self, moves: Option<&[[f64; 3]]>, found: &mut Vec<(usize, f64)>) {
        let lines = self.lines(moves);
        let share = self.length / self.lid.len() as f64;
        let up: f64 = lines.iter().sum::<f64>() * share;
        let lid = self.lid.iter().zip(&lines);
        found.extend(lid.map(|(node, line)| (*node, line * share)));
        let raw: Vec<f64> = self.above.iter().map(|place| lines[*place]).collect();
        let sum: f64 = raw.iter().sum();
        let scale = if sum > 0.0 { up / sum } else { 0.0 };
        let floor = self.floor.iter().zip(&raw);
        found.extend(floor.map(|(node, line)| (*node, -line * scale)));
    }

    fn state(&self, moves: &[[f64; 3]]) -> SealState {
        let share = self.length / self.lid.len() as f64;
        let force = self.lines(Some(moves)).iter().sum::<f64>() * share;
        let widest = (0..self.lid.len())
            .map(|place| self.gap(Some(moves), place))
            .fold(f64::MIN, f64::max);
        SealState {
            force,
            squeeze: self.cord.map(|cord| squeeze(cord, widest)),
        }
    }
}
