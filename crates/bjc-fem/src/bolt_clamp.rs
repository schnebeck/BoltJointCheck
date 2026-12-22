// BoltJointCheck - crates/bjc-fem/src/bolt_clamp.rs
// Clamp force of the interfaces at every bolt, under preload and under load.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every node pair of an interface belongs to the bolt whose axis lies
//! nearest to it in plan. The clamp force at a bolt is the pressure of its
//! closed pairs times their areas. Under the preload alone it is close to
//! the preload of the bolt; under the working loads it is the residual
//! clamp force F_KR of VDI 2230 Blatt 1, and the difference of the two is
//! the change of the plate force F_PA (Blatt 1, Eq. (4)). A bolt clamps
//! several interfaces in a stack; the interface with the smallest clamp
//! force under load counts. The shear the same pairs carry under load,
//! less the shear under preload, is the transverse force the interface
//! takes at the bolt: the counterpart of F_Q of rigid body mechanics. Its
//! moment about the bolt axis, less that under preload, is the torque the
//! interface passes on at the bolt, the counterpart of M_Y. The
//! interfaces are planes, so the tangents of all their pairs agree.
//!
//! Every interface at a bolt also gives the work rates of the added shear
//! and of full friction along the slip the loads drive (see `slip_mode`);
//! `slip_safety` sets them against each other.

use fem_contact::Pair;

use crate::fem_bolts::FemBolt;
use crate::slip_mode::{fit, rates};
use crate::steps::Steps;

/// Clamp forces at one bolt in N.
#[derive(Debug, Clone, PartialEq)]
pub struct BoltClamp {
    /// Residual clamp force F_KR under the working loads.
    pub residual: f64,
    /// Change of the plate force F_PA: clamp force under preload minus
    /// residual clamp force.
    pub relief: f64,
    /// Transverse force the interface carries at the bolt under the
    /// working loads.
    pub shear: f64,
    /// Size of the torque about the bolt axis that the interface carries
    /// at the bolt under the working loads, in N mm.
    pub torque: f64,
    /// Every interface at the bolt, in the order of the interfaces.
    pub faces: Vec<FaceAt>,
}

/// One interface at one bolt under the working loads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceAt {
    /// Clamp force in N and the one under preload alone; without the
    /// latter the interface has no part at the bolt.
    pub clamp: f64,
    pub preload: f64,
    /// Transverse force and torque about the bolt axis that the interface
    /// carries, less those under preload, in N and N mm.
    pub shear: f64,
    pub torque: f64,
    /// Work rates of the added shear and of full friction along the slip
    /// of the interface, over the pairs at the bolt.
    pub demand: f64,
    pub capacity: f64,
    /// Speed of that slip at the bolt axis and its rate of turn, to weigh
    /// the shear and the torsion the bolt carries itself.
    pub speed: f64,
    pub turn: f64,
}

/// Clamp force, the shear along the two tangents and its moment about the
/// bolt axis of one bolt at one interface.
type Share = [f64; 4];

/// Index of the bolt nearest to the place in plan.
pub(crate) fn nearest(bolts: &[FemBolt], place: [f64; 3]) -> usize {
    let distance = |bolt: &FemBolt| (bolt.foot[0] - place[0]).hypot(bolt.foot[2] - place[2]);
    let mut found = 0;
    for (index, bolt) in bolts.iter().enumerate() {
        if distance(bolt) < distance(&bolts[found]) {
            found = index;
        }
    }
    found
}

/// Clamp force and shear of every bolt and interface in one step.
fn sums(
    places: (&[[f64; 3]], &[FemBolt]),
    owners: &[usize],
    pairs: &[Pair],
    closed: &[bool],
    stresses: &[[f64; 3]],
    shape: (usize, usize),
) -> Vec<Vec<Share>> {
    let (nodes, bolts) = places;
    let mut found = vec![vec![[0.0; 4]; shape.1]; shape.0];
    for (index, pair) in pairs.iter().enumerate() {
        // Pairs under heads and nuts lie beyond the interfaces.
        if !closed[index] || pair.group >= shape.1 {
            continue;
        }
        let owner = owners[index];
        let share = &mut found[owner][pair.group];
        for (sum, stress) in share.iter_mut().zip(stresses[index]) {
            *sum += stress * pair.area;
        }
        // Moment about the axis of the shear along x and z.
        let place = nodes[pair.lower];
        let arm = [
            place[0] - bolts[owner].foot[0],
            place[2] - bolts[owner].foot[2],
        ];
        let [_, along, across] = stresses[index];
        share[3] += (arm[1] * along - arm[0] * across) * pair.area;
    }
    found
}

/// Clamp forces at every bolt, in the order of `bolts`.
pub fn bolt_clamps(
    nodes: &[[f64; 3]],
    bolts: &[FemBolt],
    pairs: &[Pair],
    steps: &Steps,
    interfaces: usize,
) -> Vec<BoltClamp> {
    if bolts.is_empty() || interfaces == 0 {
        return Vec::new();
    }
    let owners: Vec<usize> = pairs
        .iter()
        .map(|pair| nearest(bolts, nodes[pair.lower]))
        .collect();
    let shape = (bolts.len(), interfaces);
    let [first, second] = &steps.settled;
    let places = (nodes, bolts);
    let before = sums(
        places,
        &owners,
        pairs,
        &steps.closed[0],
        &first.stresses,
        shape,
    );
    let after = sums(
        places,
        &owners,
        pairs,
        &steps.closed[1],
        &second.stresses,
        shape,
    );
    let stresses = [first.stresses.as_slice(), second.stresses.as_slice()];
    let modes = fit(nodes, pairs, &steps.closed[1], stresses, interfaces);
    let owned = (owners.as_slice(), bolts.len());
    let work = rates(nodes, pairs, &steps.closed[1], stresses, &modes, owned);
    let clamp = |bolt: usize| {
        // An interface that the bolt does not clamp under preload lies
        // elsewhere in the joint.
        let clamped = |face: &usize| before[bolt][*face][0] > 0.0;
        let by_clamp = |a: &usize, b: &usize| after[bolt][*a][0].total_cmp(&after[bolt][*b][0]);
        let face = (0..interfaces).filter(clamped).min_by(by_clamp);
        let face = face.unwrap_or(0);
        let faces: Vec<FaceAt> = (0..interfaces)
            .map(|index| {
                let [clamp, along, across, turn] = after[bolt][index];
                let [preload, along_before, across_before, turn_before] = before[bolt][index];
                let [demand, capacity] = work[bolt][index];
                let speed = modes[index].at(bolts[bolt].foot);
                FaceAt {
                    clamp,
                    preload,
                    shear: (along - along_before).hypot(across - across_before),
                    torque: (turn - turn_before).abs(),
                    demand,
                    capacity,
                    speed: speed[0].hypot(speed[1]),
                    turn: modes[index].turn.abs(),
                }
            })
            .collect();
        let preload = before[bolt][face][0];
        let held = faces[face];
        BoltClamp {
            residual: held.clamp,
            relief: preload - held.clamp,
            shear: held.shear,
            torque: held.torque,
            faces,
        }
    };
    (0..bolts.len()).map(clamp).collect()
}
