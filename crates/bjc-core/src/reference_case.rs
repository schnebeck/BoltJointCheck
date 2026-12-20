// BoltJointCheck - crates/bjc-core/src/reference_case.rs
// Comparison case: a joint outside VDI 2230 Blatt 1 reduced until Blatt 1 covers it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A joint that the model calculation does not cover has no control of its
//! finite element results. The comparison case keeps what shapes the
//! finite element model of the joint, its bodies, its adjoining structures
//! and the places of its bolts, and takes away what Blatt 1 cannot
//! describe:
//!
//! - every bolt is of the type with the smallest nominal diameter in use;
//! - a countersunk head becomes a hexagon head on the face;
//! - ring grooves are closed;
//! - the loads give way to a pull along the bolt axes through the centroid
//!   of the bolts. Every bolt then carries the same share, and the pull is
//!   a fraction of the preload, so that nothing lifts off.
//!
//! Both methods solve this case, so their bolt loads can be compared. The
//! load of a single bolt follows from the equilibrium alone and compares
//! nothing, so a joint with one bolt has no comparison case.

use crate::assembly::HeadKind;
use crate::calc::single::point::point;
use crate::coverage::covered;
use crate::model::{Joint, Load};
use crate::seat::{set_seat, Seat};
use crate::validate::{blocks_fem, has_errors, validate};

/// Pull per bolt over the smallest preload in service.
const PULL_SHARE: f64 = 0.2;

/// The comparison case of a joint and the pull on each of its bolts in N.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceCase {
    pub joint: Joint,
    pub pull: f64,
}

/// The type in use with the smallest nominal diameter.
fn smallest(joint: &Joint) -> Option<usize> {
    let used = joint.used_fasteners().into_iter();
    used.reduce(|found, kind| {
        let less = joint.fasteners[kind].diameter < joint.fasteners[found].diameter;
        if less {
            kind
        } else {
            found
        }
    })
}

/// The comparison case; none for a single bolt and where the reduced joint
/// is no valid input or still lies outside of Blatt 1.
pub fn reference_case(joint: &Joint) -> Option<ReferenceCase> {
    let kind = smallest(joint)?;
    let mut joint = joint.clone();
    for pattern in &mut joint.patterns {
        pattern.fastener = kind;
    }
    for body in &mut joint.bodies {
        body.groove = None;
    }
    let fastener = &mut joint.fasteners[kind];
    fastener.eccentric = None;
    if fastener.head_kind == HeadKind::Countersunk {
        set_seat(fastener, Seat::Face);
    }
    joint.assembly.load_ratio = 0.0;
    joint.assembly.tilt_edge = false;
    joint.assembly.row_shear = false;
    let service = point(&joint, kind).ok()?.service;
    let held = joint
        .fem
        .preload
        .map_or(service, |given| given.min(service));
    let pull = PULL_SHARE * held;
    let bolts = joint.bolts();
    if bolts.len() < 2 {
        return None;
    }
    let count = bolts.len() as f64;
    let x = bolts.iter().map(|bolt| bolt.x).sum::<f64>() / count;
    let z = bolts.iter().map(|bolt| bolt.z).sum::<f64>() / count;
    joint.loads = vec![Load {
        name: "pull".to_string(),
        point: [x, 0.0, z],
        force: [0.0, count * pull, 0.0],
        moment: [0.0; 3],
        plate_pressure: false,
    }];
    let issues = validate(&joint);
    let usable = pull > 0.0 && !has_errors(&issues) && !blocks_fem(&issues) && covered(&joint);
    usable.then_some(ReferenceCase { joint, pull })
}
