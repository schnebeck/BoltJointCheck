// MCalc - crates/mcalc-fem/src/chamfers.rs
// Chamfers at the holes under head and nut in the bearings of the model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chamfer of the diameter d_ha at the hole leaves the ring between the
//! hole and d_ha free of the head or nut, as VDI 2230 Blatt 1 takes it for
//! the bearing area A_p and the friction diameter D_Km. The bearing sets
//! of head and nut keep only their nodes at or beyond d_ha / 2; a washer
//! lies on the plate only there. The plan of both meshers carries a ring
//! at d_ha / 2 (see `frame`), so the bearing starts on a circle of nodes.
//! A chamfer that leaves no strip of a quarter edge length to the hole or
//! to the bearing ring has no ring, and the bearing keeps all its nodes:
//! taking out single nodes of a coarse ring would shift the bearing by a
//! whole edge.
//! The material of the chamfer stays in the mesh: it is a small edge of
//! the plate and carries little, while the place where the load enters
//! decides the stiffness.

use mcalc_core::model::Joint;

use crate::finding::Finding;
use crate::mesh::Mesh;

/// Share of the diameter within which a node counts as on the edge of
/// the chamfer.
const TOLERANCE: f64 = 1e-6;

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
/// and nut that have a ring of nodes on the chamfer. A set the chamfer
/// would empty refuses the joint.
pub fn trim(joint: &Joint, mesh: &mut Mesh) -> Result<(), Finding> {
    for (bolt, place) in joint.bolts().iter().enumerate() {
        let radius = chamfer_radius(joint, bolt);
        if radius <= 0.0 {
            continue;
        }
        let nodes = &mesh.nodes;
        let apart = |node: &usize| {
            let at = nodes[*node];
            (at[0] - place.x).hypot(at[2] - place.z)
        };
        let outside = |node: &usize| apart(node) >= radius * (1.0 - TOLERANCE);
        let on_ring = |node: &usize| (apart(node) - radius).abs() <= TOLERANCE * radius;
        let sets = mesh.bolts.get_mut(bolt).ok_or(Finding::BoltSets { bolt })?;
        for set in [&mut sets.head, &mut sets.nut] {
            if !set.iter().any(on_ring) {
                continue;
            }
            set.retain(outside);
            if set.is_empty() {
                return Err(Finding::BoltSets { bolt });
            }
        }
    }
    Ok(())
}
