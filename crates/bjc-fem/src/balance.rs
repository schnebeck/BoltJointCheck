// BoltJointCheck - crates/bjc-fem/src/balance.rs
// Equilibrium of the part above an interface under the working loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A cut through an interface frees the part above it. The working loads on
//! that part stand against what the cut passes on: the added forces and
//! moments of the bolts, the change of the contact stresses and the change
//! of the O-ring force. The balance uses results only, not the equations of
//! the solver, so it shows whether the printed values carry the loads that
//! were entered, those of the lower state as well where it has a step.
//! Every interface between the held and the loaded body is cut; the one
//! with the largest deviation counts.
//!
//! Forces and moments refer to the point in the plane of the cut under the
//! centroid of the bolts.

use bjc_core::model::Joint;
use fem_contact::beam::forces;
use fem_contact::kernel::Run;
use fem_contact::{Model, Pair};
use serde::{Deserialize, Serialize};

use crate::fem_bolts::FemBolt;
use crate::finding::Finding;
use crate::outcome::ends;
use crate::result::SealResult;
use crate::solid_section::section;
use crate::steps::Steps;

/// Force along x, y, z and moment about x, y, z in N and N mm.
pub type Wrench = [f64; 6];

/// The loads on the part above a cut and what the cut carries.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Balance {
    /// Index of the interface.
    pub interface: usize,
    pub applied: Wrench,
    pub carried: Wrench,
    /// Larger one of the relative differences of force and moment.
    pub deviation: f64,
}

/// What the balance reads from the calculation.
#[derive(Clone, Copy)]
pub struct Cut<'a> {
    pub joint: &'a Joint,
    pub model: &'a Model,
    pub bolts: &'a [FemBolt],
    pub pairs: &'a [Pair],
    pub steps: &'a Steps,
    pub seals: &'a [SealResult],
    /// Factor on the working loads: one, or the load ratio.
    pub scale: f64,
}

/// A force and a moment that act at a place.
struct Action {
    place: [f64; 3],
    force: [f64; 3],
    moment: [f64; 3],
}

/// The larger deviation wins, and one that is no number before all others.
fn exceeds(one: f64, other: f64) -> bool {
    !other.is_nan() && (one.is_nan() || one > other)
}

/// Adds the action to the sum about `origin`.
fn add(total: &mut Wrench, origin: [f64; 3], action: &Action) {
    let Action {
        place,
        force,
        moment,
    } = action;
    let arm: [f64; 3] = std::array::from_fn(|axis| place[axis] - origin[axis]);
    let turn = [
        arm[1] * force[2] - arm[2] * force[1],
        arm[2] * force[0] - arm[0] * force[2],
        arm[0] * force[1] - arm[1] * force[0],
    ];
    for axis in 0..3 {
        total[axis] += force[axis];
        total[3 + axis] += moment[axis] + turn[axis];
    }
}

fn size(vector: &[f64]) -> f64 {
    vector.iter().map(|part| part * part).sum::<f64>().sqrt()
}

/// Relative difference of force and moment; `reach` turns one into the
/// other, so that a load without a force still has a scale for it.
fn deviation(applied: &Wrench, carried: &Wrench, reach: f64) -> f64 {
    let gap: Wrench = std::array::from_fn(|place| carried[place] - applied[place]);
    let scale = size(&applied[..3]).max(size(&applied[3..]) / reach);
    if scale <= 0.0 {
        return 0.0;
    }
    let force = size(&gap[..3]) / scale;
    let moment = size(&gap[3..]) / (scale * reach);
    force.max(moment)
}

/// Added force and moment at the place where the bolt passes them on.
fn bolt_part(cut: &Cut, index: usize, change: &[[f64; 3]]) -> Result<Action, Finding> {
    let bolt = &cut.bolts[index];
    let [first, second] = &cut.steps.settled;
    if let Some(part) = bolt.solid.as_ref() {
        let level = part.marks[2];
        let found = section(cut.model, part, change, level)?;
        let place = [part.axis[0], part.levels[level], part.axis[1]];
        return Ok(Action {
            place,
            force: [found[0], found[1], found[2]],
            moment: [found[3], found[4], found[5]],
        });
    }
    let before = ends(&first.run, index);
    let after = ends(&second.run, index);
    let moved: [f64; 12] = std::array::from_fn(|place| after[place] - before[place]);
    let raised = forces(&bolt.matrix, &moved);
    Ok(Action {
        place: bolt.head,
        force: [raised[6], raised[7], raised[8]],
        moment: [raised[9], raised[10], raised[11]],
    })
}

/// What the closed pairs of the interface add under the working loads.
fn contact_part(cut: &Cut, interface: usize, origin: [f64; 3], total: &mut Wrench) {
    let [first, second] = &cut.steps.settled;
    for (index, pair) in cut.pairs.iter().enumerate() {
        if pair.group != interface {
            continue;
        }
        let stress = |step: usize, held: &[[f64; 3]]| {
            let closed = cut.steps.closed[step][index];
            if closed {
                held[index]
            } else {
                [0.0; 3]
            }
        };
        let before = stress(0, &first.stresses);
        let after = stress(1, &second.stresses);
        let [pressure, along, across] = [0, 1, 2].map(|part| after[part] - before[part]);
        let force = [along, -pressure, across].map(|part| part * pair.area);
        let action = Action {
            place: cut.model.nodes[pair.lower],
            force,
            moment: [0.0; 3],
        };
        add(total, origin, &action);
    }
}

/// The balance with the larger deviation of the upper and the lower loads.
pub fn worse(upper: Option<Balance>, lower: Option<Balance>) -> Option<Balance> {
    let both = upper.into_iter().chain(lower);
    both.reduce(|known, next| {
        if exceeds(next.deviation, known.deviation) {
            next
        } else {
            known
        }
    })
}

/// The balance of the interface with the largest deviation; none without
/// an interface between the held and the loaded body.
pub fn balance(cut: &Cut, interfaces: &[[usize; 2]]) -> Result<Option<Balance>, Finding> {
    let held = cut.joint.fem.support_face().body;
    let loaded = cut.joint.fem.load_face(&cut.joint.bodies).body;
    let between = [held.min(loaded), held.max(loaded)];
    let count = cut.bolts.len().max(1) as f64;
    let mean = |axis: usize| cut.bolts.iter().map(|bolt| bolt.foot[axis]).sum::<f64>() / count;
    let middle = [mean(0), mean(2)];
    let [first, second] = &cut.steps.settled;
    let change = difference(&first.run, &second.run);
    let mut worst: Option<Balance> = None;
    for (interface, [lower, upper]) in interfaces.iter().enumerate() {
        if *lower < between[0] || *upper > between[1] {
            continue;
        }
        let mut own = cut.pairs.iter().filter(|pair| pair.group == interface);
        let Some(pair) = own.next() else {
            continue;
        };
        let origin = [middle[0], cut.model.nodes[pair.lower][1], middle[1]];
        let reach = own
            .map(|pair| {
                let place = cut.model.nodes[pair.lower];
                (place[0] - origin[0]).hypot(place[2] - origin[2])
            })
            .fold(1.0, f64::max);
        let mut applied = [0.0; 6];
        for load in &cut.joint.loads {
            let action = Action {
                place: load.point,
                force: load.force.map(|part| cut.scale * part),
                moment: load.moment.map(|part| cut.scale * part),
            };
            add(&mut applied, origin, &action);
        }
        let mut carried = [0.0; 6];
        for index in 0..cut.bolts.len() {
            let action = bolt_part(cut, index, &change)?;
            add(&mut carried, origin, &action);
        }
        contact_part(cut, interface, origin, &mut carried);
        for seal in cut.seals.iter().filter(|seal| seal.body == *lower) {
            let body = &cut.joint.bodies[seal.body];
            let action = Action {
                place: [body.x, origin[1], body.z],
                force: [0.0, seal.force[0] - seal.force[1], 0.0],
                moment: [0.0; 3],
            };
            add(&mut carried, origin, &action);
        }
        let found = Balance {
            interface,
            applied,
            carried,
            deviation: deviation(&applied, &carried, reach),
        };
        if worst.is_none_or(|known| exceeds(found.deviation, known.deviation)) {
            worst = Some(found);
        }
    }
    Ok(worst)
}

fn difference(first: &Run, second: &Run) -> Vec<[f64; 3]> {
    let pairs = first.moves.iter().zip(&second.moves);
    pairs
        .map(|(before, after)| std::array::from_fn(|axis| after[axis] - before[axis]))
        .collect()
}
