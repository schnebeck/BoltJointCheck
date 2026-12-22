// BoltJointCheck - crates/bjc-fem/src/outcome.rs
// Results of bolts, interfaces and fastener types from the two load steps.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::single::point::Point;
use bjc_core::model::Joint;
use fem_contact::beam::forces;
use fem_contact::kernel::{Run, Settled};
use fem_contact::Pair;

use crate::bolt_clamp::BoltClamp;
use crate::bolt_entries::split;
use crate::fem_bolts::{preload, FemBolt};
use crate::result::{BoltResult, InterfaceResult, PreloadSource, SlipAt, TypeResult};
use crate::steps::Steps;

/// Motions of the foot and the head of the bolt `index`.
pub fn ends(run: &Run, index: usize) -> [f64; 12] {
    let foot = run.references[2 * index];
    let head = run.references[2 * index + 1];
    std::array::from_fn(|place| {
        if place < 6 {
            foot[place]
        } else {
            head[place - 6]
        }
    })
}

/// The bolts under load; `first` is the state under preload alone.
/// `clamps` holds the clamp forces at the bolts in the same order.
pub fn bolt_results(
    bolts: &[FemBolt],
    first: &Run,
    second: &Run,
    clamps: &[BoltClamp],
) -> Vec<BoltResult> {
    let result = |(index, bolt): (usize, &FemBolt)| {
        let before = ends(first, index);
        let after = ends(second, index);
        let change: [f64; 12] = std::array::from_fn(|place| after[place] - before[place]);
        let raised = forces(&bolt.matrix, &change);
        crate::trace::line(|| {
            let foot = [raised[3], raised[5]];
            let head = [raised[9], raised[11]];
            let length = bolt.section.length;
            format!(
                "bolt {}: end moments foot {foot:?} head {head:?} length {length}",
                bolt.name
            )
        });
        // Under the preload the beam acts without its axial part.
        let (bent, _) = split(&bolt.matrix);
        let held = forces(&bent, &before);
        let preload_bending = held[3].hypot(held[5]).max(held[9].hypot(held[11]));
        let at_foot = raised[3].hypot(raised[5]);
        let at_head = raised[9].hypot(raised[11]);
        // The moment along the bolt is minus the end moment at the foot and
        // the end moment at the head; mid length takes their mean.
        let mid_x = (raised[9] - raised[3]) / 2.0;
        let mid_z = (raised[11] - raised[5]) / 2.0;
        let clamp = clamps.get(index);
        BoltResult {
            name: bolt.name.clone(),
            fastener: bolt.fastener,
            preload: bolt.preload,
            force: bolt.preload + raised[7],
            added: raised[7],
            bending: at_foot.max(at_head),
            bending_mid: mid_x.hypot(mid_z),
            bending_preload: preload_bending,
            shear: raised[6].hypot(raised[8]),
            residual_clamp: clamp.map_or(f64::NAN, |clamp| clamp.residual),
            plate_relief: clamp.map_or(f64::NAN, |clamp| clamp.relief),
            interface_shear: clamp.map_or(f64::NAN, |clamp| clamp.shear),
            interface_torque: clamp.map_or(f64::NAN, |clamp| clamp.torque),
            // The beam carries its torsion at the place of the axial force.
            torsion: raised[10].abs(),
            slip: SlipAt::UNKNOWN,
        }
    };
    bolts.iter().enumerate().map(result).collect()
}

/// Clamp force, open share, sliding share, largest pressure and friction
/// force of one interface from the stresses and slips of a round.
pub fn interface_state(
    pairs: &[Pair],
    closed: &[bool],
    stresses: &[[f64; 3]],
    slips: &[bool],
    friction: f64,
    face: usize,
) -> [f64; 5] {
    let mut whole = 0.0;
    let mut clamp = 0.0;
    let mut shut = 0.0;
    let mut sliding = 0.0;
    let mut largest = 0.0_f64;
    let mut carried = [0.0; 2];
    for (index, pair) in pairs.iter().enumerate() {
        if pair.group != face {
            continue;
        }
        whole += pair.area;
        if !closed[index] {
            continue;
        }
        let [pressure, along, across] = stresses[index];
        clamp += pressure * pair.area;
        shut += pair.area;
        largest = largest.max(pressure);
        carried[0] += along * pair.area;
        carried[1] += across * pair.area;
        if slips[index] || along.hypot(across) > friction * pressure {
            sliding += pair.area;
        }
    }
    let share = |part: f64, of: f64| if of > 0.0 { part / of } else { 0.0 };
    [
        clamp,
        share(whole - shut, whole),
        share(sliding, shut),
        largest,
        carried[0].hypot(carried[1]),
    ]
}

/// Share of the area of the interface `face` that is closed under the
/// preload and open under the loads.
fn opened_share(pairs: &[Pair], closed: &[Vec<bool>; 2], face: usize) -> f64 {
    let [before, after] = closed;
    let mut whole = 0.0;
    let mut opened = 0.0;
    for (index, pair) in pairs.iter().enumerate() {
        if pair.group != face {
            continue;
        }
        whole += pair.area;
        if before[index] && !after[index] {
            opened += pair.area;
        }
    }
    if whole > 0.0 {
        opened / whole
    } else {
        0.0
    }
}

/// The interfaces under load next to their state under preload.
pub fn interface_results(
    bodies: &[[usize; 2]],
    pairs: &[Pair],
    steps: &Steps,
    friction: f64,
) -> Vec<InterfaceResult> {
    let result = |(index, bodies): (usize, &[usize; 2])| {
        let [first, second] = &steps.settled;
        let state = |closed: &[bool], settled: &Settled| {
            interface_state(
                pairs,
                closed,
                &settled.stresses,
                &settled.slips,
                friction,
                index,
            )
        };
        let before = state(&steps.closed[0], first);
        let after = state(&steps.closed[1], second);
        InterfaceResult {
            bodies: *bodies,
            clamp: after[0],
            open_share: after[1],
            opened_share: opened_share(pairs, &steps.closed, index),
            pressure_max: after[3],
            friction_force: after[4],
            clamp_preload: before[0],
            open_share_preload: before[1],
        }
    };
    bodies.iter().enumerate().map(result).collect()
}

/// The fastener types in use; `first` is a state under preload alone, of
/// free plates where the joint has one (see `free_parts`).
pub fn type_results(
    joint: &Joint,
    points: &[Option<Point>],
    bolts: &[FemBolt],
    first: &Run,
) -> Vec<TypeResult> {
    let mut found = Vec::new();
    for (fastener, point) in points.iter().enumerate() {
        let leader = bolts.iter().position(|bolt| bolt.fastener == fastener);
        let (Some(point), Some(leader)) = (point, leader) else {
            continue;
        };
        let moved = ends(first, leader);
        let bolt = &bolts[leader];
        let source = if preload(joint, point).1 {
            PreloadSource::Given
        } else {
            PreloadSource::Smallest
        };
        found.push(TypeResult {
            fastener,
            preload: bolt.preload,
            source,
            bolt_model: 1.0 / bolt.section.axial,
            bolt_guideline: point.resilience.bolt,
            parts_model: (moved[1] - moved[7]) / bolt.preload,
            parts_guideline: point.resilience.parts,
        });
    }
    found
}
