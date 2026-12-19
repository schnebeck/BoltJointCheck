// BoltJointCheck - crates/bjc-fem/examples/same_mesh/couplings.rs
// The couplings of a kernel model as equations of a deck.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A coupling has two nodes in the deck, `shift` for the displacements and
//! `turn` for the rotations of its reference point. A rigid coupling spells
//! out displacement of the point plus rotation cross arm for every coupled
//! node. A distributing coupling sets the six motions of the point to the
//! sums of node displacements the kernel uses (`fem_contact::kernel::expansion`). CalculiX
//! eliminates the first term of an equation, so that term is a degree of
//! freedom that no other equation eliminates and no support holds: the
//! coupled node for a rigid coupling, the motion of the point for a
//! distributing one. Only a held motion of the point leaves its place to
//! the largest share of a node; such a node appears in the other sums of
//! its coupling too, which CalculiX then resolves.

use std::collections::HashSet;

use fem_contact::kernel::expansion;
use fem_contact::{Coupling, Model};

use crate::deck::Place;

pub type Equation = Vec<(Place, f64)>;

/// Shares below this part of the largest one of a sum are rounding noise.
const NOISE: f64 = 1e-12;

fn rigid(model: &Model, coupling: &Coupling, shift: usize, found: &mut Vec<Equation>) {
    let turn = shift + 1;
    for node in &coupling.nodes {
        let place = model.nodes[*node];
        let arm = [0, 1, 2].map(|axis| place[axis] - coupling.point[axis]);
        let rows = [
            [(1, arm[2]), (2, -arm[1])],
            [(2, arm[0]), (0, -arm[2])],
            [(0, arm[1]), (1, -arm[0])],
        ];
        for axis in 0..3 {
            let mut terms = vec![((*node, axis), 1.0), ((shift, axis), -1.0)];
            for (about, factor) in rows[axis] {
                if factor != 0.0 {
                    terms.push(((turn, about), -factor));
                }
            }
            found.push(terms);
        }
    }
}

fn distributing(
    model: &Model,
    coupling: &Coupling,
    shift: usize,
    taken: &mut HashSet<Place>,
    found: &mut Vec<Equation>,
) -> Result<(), String> {
    let sums = expansion(model, coupling).ok_or("a coupling whose nodes lie on one line")?;
    for (component, whole) in sums.iter().enumerate() {
        let largest = whole
            .iter()
            .fold(0.0_f64, |most, share| most.max(share.2.abs()));
        let sum: Vec<_> = whole
            .iter()
            .filter(|share| share.2.abs() > NOISE * largest)
            .collect();
        let point = (shift + component / 3, component % 3);
        if !taken.contains(&point) {
            let mut terms = vec![(point, 1.0)];
            terms.extend(sum.iter().map(|share| ((share.0, share.1), -share.2)));
            found.push(terms);
            continue;
        }
        let free = |share: &&&(usize, usize, f64)| !taken.contains(&(share.0, share.1));
        let lead = sum
            .iter()
            .filter(free)
            .max_by(|a, b| a.2.abs().total_cmp(&b.2.abs()))
            .ok_or("a distributing coupling without a free node")?;
        let lead_place = (lead.0, lead.1);
        taken.insert(lead_place);
        let mut terms = vec![(lead_place, lead.2)];
        for share in &sum {
            if (share.0, share.1) != lead_place {
                terms.push(((share.0, share.1), share.2));
            }
        }
        terms.push((point, -1.0));
        found.push(terms);
    }
    Ok(())
}

/// The equations of all couplings; `held` are the places of the supports.
pub fn equations(
    model: &Model,
    mesh_nodes: usize,
    held: &[Place],
) -> Result<Vec<Equation>, String> {
    let mut taken: HashSet<Place> = held.iter().copied().collect();
    let mut found = Vec::new();
    for (index, coupling) in model.couplings.iter().enumerate() {
        if !coupling.spread {
            rigid(model, coupling, mesh_nodes + 2 * index, &mut found);
        }
    }
    taken.extend(found.iter().map(|terms| terms[0].0));
    for (index, coupling) in model.couplings.iter().enumerate() {
        if coupling.spread {
            let shift = mesh_nodes + 2 * index;
            distributing(model, coupling, shift, &mut taken, &mut found)?;
        }
    }
    Ok(found)
}
