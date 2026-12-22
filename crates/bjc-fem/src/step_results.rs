// BoltJointCheck - crates/bjc-fem/src/step_results.rs
// Results of the load steps beside the main one.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lower working loads give F_SAu and M_SAu of every bolt the same way
//! as the main step gives F_SA and M_SA (VDI 2230 Blatt 2:2014-12, Eq.
//! (90) and (93)).

use fem_contact::Pair;

use crate::balance::{balance, worse, Balance, Cut};
use crate::bolt_clamp::bolt_clamps;
use crate::finding::Finding;
use crate::outcome::{bolt_results, interface_results};
use crate::result::{LowerLoads, TypeResult, Wedge};
use crate::seal::Seals;
use crate::seal_result::seal_results;
use crate::solid_section::solid_results;

/// The equilibrium at the interfaces under the working loads, or under the
/// lower ones where it is worse.
pub fn both_balances(
    cut: &Cut,
    seal: &Seals,
    bodies: &[[usize; 2]],
) -> Result<Option<Balance>, Finding> {
    let upper = balance(cut, bodies)?;
    let (Some(view), Some(lower)) = (cut.steps.lower_view(), &cut.steps.lower) else {
        return Ok(upper);
    };
    let seals = seal_results(cut.joint, seal, &view);
    let below = Cut {
        steps: &view,
        seals: &seals,
        scale: lower.ratio,
        ..*cut
    };
    Ok(worse(upper, balance(&below, bodies)?))
}

/// Bolts and interfaces under the lower working loads; none without the
/// step of these loads.
pub fn lower_loads(
    cut: &Cut,
    bodies: &[[usize; 2]],
    friction: f64,
    types: &[TypeResult],
) -> Result<Option<LowerLoads>, Finding> {
    let Some(steps) = cut.steps.lower_view() else {
        return Ok(None);
    };
    let (model, bolts, pairs) = (cut.model, cut.bolts, cut.pairs);
    let [first, second] = [&steps.settled[0].run, &steps.settled[1].run];
    let clamps = bolt_clamps(&model.nodes, bolts, pairs, &steps, bodies.len());
    let mut values = bolt_results(bolts, first, second, &clamps);
    // The types only serve the solid bolts here; their values stay unused.
    let mut scratch = types.to_vec();
    solid_results(model, bolts, first, second, &mut values, &mut scratch)?;
    crate::slip_safety::fill(cut.joint, &mut values, &clamps);
    Ok(Some(LowerLoads {
        bolts: values,
        interfaces: interface_results(bodies, pairs, &steps, friction),
    }))
}

/// Forces of every countersunk head on its cone from the pressure and the
/// friction of its pairs. `owned` holds the bolt of every pair; `pairs` and
/// `stresses` start at the first cone pair. The force on the plate is the
/// pressure against the normal and the friction along the tangents.
pub fn wedges(
    pairs: &[Pair],
    owned: &[(usize, Pair)],
    stresses: &[[f64; 3]],
    bolts: usize,
) -> Vec<Option<Wedge>> {
    let mut found: Vec<Option<Wedge>> = vec![None; bolts];
    for ((pair, (bolt, _)), stress) in pairs.iter().zip(owned).zip(stresses) {
        let [pressure, along, across] = *stress;
        let [first, normal, second] = pair.frame;
        let force: [f64; 3] = [0, 1, 2].map(|axis| {
            let share =
                -pressure * normal[axis] + SHEAR * (along * first[axis] + across * second[axis]);
            share * pair.area
        });
        // The plan direction away from the axis is the normal turned outward.
        let plan = normal[0].hypot(normal[2]).max(f64::MIN_POSITIVE);
        let outward = [-normal[0] / plan, -normal[2] / plan];
        let wedge = found[*bolt].get_or_insert(Wedge {
            axial: 0.0,
            radial: 0.0,
        });
        wedge.axial -= force[1];
        wedge.radial += force[0] * outward[0] + force[2] * outward[1];
    }
    found
}

/// Sign of the shear stresses of a pair as a force on its lower side.
const SHEAR: f64 = 1.0;
