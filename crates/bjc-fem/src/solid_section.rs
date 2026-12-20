// BoltJointCheck - crates/bjc-fem/src/solid_section.rs
// Section forces of a solid bolt from the nodal forces of its elements.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A section of the bolt is a node level. The elements of the layer just
//! below it press on its nodes with the forces K_e u_e; their sum is the
//! force the part below passes up through the section, and its moment
//! about the axis point of the section is the bending moment. This is the
//! free body of the elements below and holds whatever the stress field
//! is, as Blatt 2:2014-12, 7.3.3.3, asks for the section values of a solid
//! bolt. Only the nodes of the shank lie on a level inside the clamp
//! length; the ties sit on the bearing faces and the engaged thread, so
//! the sections from just above the start of the clamp length up to the
//! head bearing see no other forces.
//!
//! F_SA is the change of the axial force in the middle section, M_SA the
//! largest change of the bending moment over all sections of the clamp
//! length, M_Sb its change in the middle section.

use fem_contact::kernel::element_stiffness;
use fem_contact::kernel::Run;
use fem_contact::Model;

use crate::fem_bolts::FemBolt;
use crate::finding::Finding;
use crate::result::{BoltResult, TypeResult};
use crate::solid_bolts::SolidPart;

/// Force along x, y, z and moment about x, y, z that the part below the
/// level passes up through it, for the displacements `moves`.
pub fn section(
    model: &Model,
    part: &SolidPart,
    moves: &[[f64; 3]],
    level: usize,
) -> Result<[f64; 6], Finding> {
    let height = part.levels[level];
    let tolerance = 1e-9 * (1.0 + height.abs()) + 1e-9;
    let [x, z] = part.axis;
    let mut found = [0.0; 6];
    let below = part.elements.clone().zip(&part.layers);
    for (element, _) in below.filter(|(_, layer)| **layer + 1 == level) {
        let matrix = element_stiffness(model, element)?;
        let nodes = model.elements[element];
        let mut motion = [0.0; 30];
        for (index, node) in nodes.iter().enumerate() {
            motion[3 * index..3 * index + 3].copy_from_slice(&moves[*node]);
        }
        for (index, node) in nodes.iter().enumerate() {
            let place = model.nodes[*node];
            if (place[1] - height).abs() > tolerance {
                continue;
            }
            let force: [f64; 3] = std::array::from_fn(|axis| {
                let row = &matrix[3 * index + axis];
                row.iter().zip(&motion).map(|(k, u)| k * u).sum()
            });
            let arm = [place[0] - x, 0.0, place[2] - z];
            for axis in 0..3 {
                found[axis] += force[axis];
            }
            found[3] += arm[1] * force[2] - arm[2] * force[1];
            found[4] += arm[2] * force[0] - arm[0] * force[2];
            found[5] += arm[0] * force[1] - arm[1] * force[0];
        }
    }
    Ok(found)
}

/// Section values of the solid bolts under the working loads in place of
/// the beam values, and the resilience of the bolt in the model.
pub fn solid_results(
    model: &Model,
    bolts: &[FemBolt],
    first: &Run,
    second: &Run,
    results: &mut [BoltResult],
    types: &mut [TypeResult],
) -> Result<(), Finding> {
    let change: Vec<[f64; 3]> = first
        .moves
        .iter()
        .zip(&second.moves)
        .map(|(before, after)| std::array::from_fn(|axis| after[axis] - before[axis]))
        .collect();
    for (index, bolt) in bolts.iter().enumerate() {
        let Some(part) = bolt.solid.as_ref() else {
            continue;
        };
        let [base, low, middle, high, head] = part.marks;
        let mut largest = 0.0_f64;
        let mut marked = [0.0; 3];
        let mut preload_largest = 0.0_f64;
        for level in base + 1..=head {
            let values = section(model, part, &change, level)?;
            let bending = values[3].hypot(values[5]);
            largest = largest.max(bending);
            let held = section(model, part, &first.moves, level)?;
            preload_largest = preload_largest.max(held[3].hypot(held[5]));
            for (slot, mark) in [low, middle, high].iter().enumerate() {
                if level == *mark {
                    marked[slot] = bending;
                }
            }
        }
        let mid = section(model, part, &change, middle)?;
        if crate::trace::on() {
            let mut preloaded = [0.0; 3];
            for (slot, mark) in [low, middle, high].iter().enumerate() {
                let values = section(model, part, &first.moves, *mark)?;
                preloaded[slot] = values[3].hypot(values[5]);
            }
            let [low_preload, mid_preload, high_preload] = preloaded;
            let below = section(model, part, &change, low)?;
            crate::trace::line(|| {
                format!(
                    "solid bolt {}: change M low x {:.1} z {:.1} N mm, Q mid x {:.1} z {:.1} N",
                    bolt.name, below[3], below[5], mid[0], mid[2]
                )
            });
            let [low, mid_bending, high] = [low_preload, mid_preload, high_preload];
            crate::trace::line(|| {
                format!(
                    "solid bolt {}: preload M low {low:.1} mid {mid_bending:.1} high {high:.1} N mm",
                    bolt.name
                )
            });
        }
        crate::trace::line(|| {
            let [low, mid_bending, high] = marked;
            format!(
                "solid bolt {}: F_SA {:.1} N, M_SA low {low:.1} mid {mid_bending:.1} high {high:.1} N mm",
                bolt.name, mid[1]
            )
        });
        let result = &mut results[index];
        result.force = bolt.preload + mid[1];
        result.added = mid[1];
        result.bending = largest;
        result.bending_mid = mid[3].hypot(mid[5]);
        result.bending_preload = preload_largest;
        result.shear = mid[0].hypot(mid[2]);
        result.torsion = mid[4].abs();
    }
    for kind in types.iter_mut() {
        let leader = bolts.iter().position(|bolt| bolt.fastener == kind.fastener);
        let Some(leader) = leader else {
            continue;
        };
        let Some(part) = bolts[leader].solid.as_ref() else {
            continue;
        };
        let [lower, upper] = part.couplings;
        let overlap = first.references[lower][1] - first.references[upper][1];
        let added = crate::solid_cut::thread_added(part, first, leader, kind.preload);
        kind.bolt_model = overlap / kind.preload - kind.parts_model + added;
    }
    Ok(())
}
