// MCalc - crates/mcalc-fem/src/tet/bearing.rs
// Finer edges over the bearing rings of head and nut in the size field of the free mesher.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Head and nut press on a narrow ring between the hole, or its chamfer,
//! and the bearing diameter. How far the plates give way under the preload
//! is decided within a few ring widths of it. Edges longer than the ring
//! is wide leave the plates a tenth (distributing coupling) to a fifth
//! (rigid coupling) too stiff against a fine reference of free plates; an
//! edge as long as the ring is wide brings them within a few per cent of
//! it (see the README, FE kernel). Every bearing ring on a face of the
//! stack therefore gets an edge length of its width divided by `SHARE`;
//! away from it the edges grow as everywhere in the field. A countersunk
//! head or a head in a counterbore has its own patch (see `sink`).

use mcalc_core::geometry::stack_layers;
use mcalc_core::model::Joint;

use crate::outline::Point;

/// Edges across the width of a bearing ring.
pub const SHARE: f64 = 1.0;

/// Number of edges across a ring; `MCALC_FEM_BEARING` sets another for
/// measurements, zero leaves the rings out.
fn share() -> f64 {
    std::env::var("MCALC_FEM_BEARING")
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(SHARE)
}

/// Bearing rings of head and nut: centre, inner and bearing radius, the
/// height of the face and the edge length there.
pub fn bearing_patches(joint: &Joint) -> Vec<(Point, [f64; 2], [f64; 2], f64)> {
    let layers = stack_layers(joint);
    let share = share();
    let (Some(first), Some(last)) = (layers.first(), layers.last()) else {
        return Vec::new();
    };
    if share <= 0.0 {
        return Vec::new();
    }
    let mut found = Vec::new();
    for bolt in joint.bolts() {
        let Some(kind) = joint.fasteners.get(bolt.fastener) else {
            continue;
        };
        let sunk = kind.counterbore.is_some_and(|bore| bore.depth > 0.0);
        // A chamfer keeps head and nut off the hole (see `chamfers`).
        let hole = (kind.hole_diameter / 2.0).max(kind.chamfer.map_or(0.0, |d| d / 2.0));
        let center = [bolt.x, bolt.z];
        let mut ring = |outer: f64, height: f64| {
            if outer > hole {
                let size = (outer - hole) / share;
                found.push((center, [hole, outer], [height, height], size));
            }
        };
        if kind.cone().is_none() && !sunk {
            ring(kind.head_diameter / 2.0, last[1]);
        }
        if joint.assembly.has_nut() {
            ring(kind.nut.bearing_diameter / 2.0, first[0]);
        }
    }
    found
}
