// BoltJointCheck - crates/bjc-fem/src/chamfers.rs
// Chamfers at the holes under head and nut in the bearings of the model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chamfer of the diameter d_ha at the hole leaves the ring between the
//! hole and d_ha free of the head or nut, as VDI 2230 Blatt 1 takes it for
//! the bearing area A_p and the friction diameter D_Km. The plan of both
//! meshers carries a ring at d_ha / 2 (see `frame`), and the bearing sets
//! of head and nut keep only their nodes on and beyond that ring; a washer
//! lies on the plate only beyond d_ha / 2. The ring is a polygon of the
//! area of the circle: its corners lie slightly outside the circle, the
//! middles of its sides slightly inside. A node therefore counts as within
//! the chamfer only where it lies inside both the circle and the polygon.
//!
//! The ring needs a strip of a quarter edge of the hole to the hole and to
//! the bearing ring. A hole with a chamfer gets as many sides as that takes
//! (see `sides`), up to `MOST_SIDES`; a chamfer that would need more has no
//! ring, and the bearing keeps all its nodes.
//! The material of the chamfer stays in the mesh: it is a small edge of
//! the plate and carries little, while the place where the load enters
//! decides the stiffness.

use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::mesh::Mesh;

/// Share of the radius by which a node must lie inside the ring to count
/// as within the chamfer.
const TOLERANCE: f64 = 1e-6;

/// Most sides of a hole with a chamfer.
pub const MOST_SIDES: usize = 24;

/// Sides the hole of radius `hole` needs for a ring of a chamfer of radius
/// `chamfer` within a bearing ring of radius `bearing`; zero where no
/// count up to `MOST_SIDES` leaves room for it.
pub fn sides(hole: f64, chamfer: f64, bearing: f64) -> usize {
    let strip = (chamfer - hole).min(bearing - chamfer);
    if strip.is_nan() || strip <= 0.0 {
        return 0;
    }
    let wanted = (std::f64::consts::PI * hole / (2.0 * strip)).ceil();
    if wanted > MOST_SIDES as f64 {
        return 0;
    }
    (wanted as usize).div_ceil(4) * 4
}

/// Radius of the chamfer of the bolt; zero without a chamfer and for a
/// countersunk head, which bears on its cone.
pub fn chamfer_radius(joint: &Joint, bolt: usize) -> f64 {
    let place = &joint.bolts()[bolt];
    let fastener = &joint.fasteners[place.fastener];
    if fastener.cone().is_some() {
        return 0.0;
    }
    fastener.chamfer.map_or(0.0, |diameter| diameter / 2.0)
}

/// Takes the nodes within the chamfers out of the bearing sets of head
/// and nut where the plan has a ring at the chamfer. A set the chamfer
/// would empty refuses the joint.
pub fn trim(joint: &Joint, mesh: &mut Mesh) -> Result<(), Finding> {
    for bolt in 0..joint.bolts().len() {
        let radius = chamfer_radius(joint, bolt);
        let ring = mesh
            .frame
            .bolts
            .get(bolt)
            .and_then(|rings| rings.chamfer.clone());
        let Some(ring) = ring.filter(|_| radius > 0.0) else {
            continue;
        };
        let nodes = &mesh.nodes;
        let center = ring.center;
        let within = |node: &usize| {
            let at = nodes[*node];
            let off = [at[0] - center[0], at[2] - center[1]];
            let outward = [
                center[0] + off[0] * (1.0 + TOLERANCE),
                center[1] + off[1] * (1.0 + TOLERANCE),
            ];
            off[0].hypot(off[1]) < radius * (1.0 - TOLERANCE) && ring.contains(outward)
        };
        let sets = mesh.bolts.get_mut(bolt).ok_or(Finding::BoltSets { bolt })?;
        for set in [&mut sets.head, &mut sets.nut] {
            if set.is_empty() {
                continue;
            }
            set.retain(|node| !within(node));
            if set.is_empty() {
                return Err(Finding::BoltSets { bolt });
            }
        }
    }
    Ok(())
}
