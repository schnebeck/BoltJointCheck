// MCalc - crates/mcalc-fem/src/step_results.rs
// Results of the load steps beside the main one.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lower working loads give F_SAu and M_SAu of every bolt the same way
//! as the main step gives F_SA and M_SA (VDI 2230 Blatt 2:2014-12, Eq.
//! (90) and (93)). The loads times S_G,erf give the largest sliding share
//! of the interfaces (7.4, R12).

use fem_contact::{Model, Pair};

use crate::fem_bolts::FemBolt;
use crate::finding::Finding;
use crate::load_step::Raised;
use crate::outcome::{bolt_results, interface_state};
use crate::result::{LowerLoads, RaisedSlip, TypeResult, Wedge};
use crate::solid_section::solid_results;
use crate::steps::Steps;

/// F_SAu and M_SAu of every bolt; none without the step of the lower loads.
pub fn lower_loads(
    model: &Model,
    bolts: &[FemBolt],
    steps: &Steps,
    types: &[TypeResult],
) -> Result<Option<LowerLoads>, Finding> {
    let Some(lower) = &steps.lower else {
        return Ok(None);
    };
    let settled = &lower.settled;
    let first = &steps.settled[0].run;
    let mut values = bolt_results(bolts, first, &settled.run, &[]);
    // The types only serve the solid bolts here; their values stay unused.
    let mut scratch = types.to_vec();
    solid_results(model, bolts, first, &settled.run, &mut values, &mut scratch)?;
    Ok(Some(LowerLoads {
        added: values.iter().map(|bolt| bolt.added).collect(),
        bending: values.iter().map(|bolt| bolt.bending).collect(),
    }))
}

/// The largest sliding share of the interfaces under the raised loads;
/// none without that step.
pub fn raised_slip(
    pairs: &[Pair],
    steps: &Steps,
    friction: f64,
    faces: usize,
) -> Option<RaisedSlip> {
    let found = match steps.raised.as_ref()? {
        Raised::Settled {
            scale,
            settled,
            closed,
        } => {
            let share = |face: usize| {
                let state = interface_state(
                    pairs,
                    closed,
                    &settled.stresses,
                    &settled.slips,
                    friction,
                    face,
                );
                state[2]
            };
            RaisedSlip {
                scale: *scale,
                sliding_share: Some((0..faces).map(share).fold(0.0, f64::max)),
            }
        }
        Raised::Unsettled { scale } => RaisedSlip {
            scale: *scale,
            sliding_share: None,
        },
    };
    Some(found)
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
