// BoltJointCheck - crates/bjc-fem/src/tet/sink.rs
// Countersinks in the free tetrahedral mesh.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The surface keeps the plain hole, as the plan of the frame does. The
//! wall of the hole in the uppermost body carries rows of nodes at the
//! depths of the edges of the bearing ring and of the bottom of the cone,
//! so the kink of the cone and the bounds of the bearing face run along
//! edges. A row closer than `GAP` edge lengths to the top face or to a
//! deeper row is left out, since a strip that thin leaves slivers that
//! the recovery of the surface cannot close; the bottom of the cone is
//! always kept. After the volume mesh the points around the hole move
//! radially onto the cone with the mapping of the extruding mesher (see
//! `crate::cone`), with the corner distance of the hole as this mesher
//! divided it: the hole wall above the bottom of the cone becomes the
//! cone, and the top face within the ring under the head gives way to it.
//! Flips and smoothing of the inner points follow as after the volume
//! mesh, with the points of the surface held where the fit put them.
//! Where that turns a tetrahedron over, the joint goes to the extruding
//! mesher with the countersink as reason.

use std::collections::HashSet;

use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;
use tet_mesher::shape::volume6;
use tet_mesher::{fixed, polish, Mesh};

use crate::cone::{fit, fitted, Fitted};
use crate::finding::Finding;
use crate::frame::Frame;
use crate::outline::{distance, Point};
use crate::tet::marks::along;
use crate::tet::parts::Context;
use crate::tet::shell::Part;

/// Smallest distance of a row from its neighbours, as share of the edge
/// length at the hole.
const GAP: f64 = 0.25;
/// Edge length on the cone as share of the depth of the bearing ring.
const SHARE: f64 = 1.0;
/// Corner distance of an equal-area hexagon over the radius of its circle,
/// with a margin: the free mesher divides a circle into eight sides at
/// least.
const WIDEST: f64 = 1.12;
/// Distance in mm within which a point lies on a level.
const TOLERANCE: f64 = 1e-6;

/// Patches of the size field on the cones: centre, radii of the hole and
/// of the rim, lowest and highest y of the cone and the edge length there.
/// Without them the edge length of the bolt zone spans the whole bearing
/// ring, and the rows of the ring edges leave slivers on the hole wall.
pub fn cone_patches(joint: &Joint) -> Vec<(Point, [f64; 2], [f64; 2], f64)> {
    let Some(top) = stack_layers(joint).last().map(|span| span[1]) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for bolt in joint.bolts() {
        let kind = joint.fasteners.get(bolt.fastener);
        let Some(cone) = kind.and_then(|kind| kind.cone()) else {
            continue;
        };
        let [outer, inner] = cone.bearing_depths();
        let size = SHARE * (inner - outer);
        let radii = [cone.bottom, cone.top];
        let height = [top - cone.depth(), top];
        found.push(([bolt.x, bolt.z], radii, height, size));
    }
    found
}

/// Heights of the rows on a wall of the part along the points: only the
/// wall of the hole of a countersunk bolt in the uppermost body has some.
pub fn cone_stops(context: &Context, part: Part, points: &[Point]) -> Vec<f64> {
    let joint = context.joint;
    let last = joint.bodies.len().saturating_sub(1);
    let Some(span) = stack_layers(joint).last().copied() else {
        return Vec::new();
    };
    if part != Part::Body(last) {
        return Vec::new();
    }
    let top = span[1];
    let mut found = Vec::new();
    for rings in &context.frame.bolts {
        let Some(cone) = rings.cone else {
            continue;
        };
        let hole = &rings.hole;
        if !along(points, hole) {
            continue;
        }
        let at = [hole.center[0] + hole.radius, top, hole.center[1]];
        let gap = GAP * context.field.size_at(at);
        let bottom = cone.depth();
        let [outer, inner] = cone.bearing_depths();
        found.push(top - bottom);
        if bottom - inner >= gap && inner >= gap {
            found.push(top - inner);
        }
        if inner - outer >= gap && bottom - outer >= gap && outer >= gap {
            found.push(top - outer);
        }
    }
    found
}

/// Distance of the corners of the hole wall under the cone from its axis:
/// the largest distance of the shell points that lie below the top face
/// and above the bottom of the cone within the reach of an equal-area
/// hexagon. The free mesher divides the hole by its size field, so the
/// corners lie at another distance than those of the frame polygon.
fn wall_reach(solid: &Mesh, surface: &HashSet<usize>, cone: &Fitted, top: f64) -> Option<f64> {
    let low = top - cone.cone.depth() - TOLERANCE;
    let widest = WIDEST * cone.cone.bottom;
    surface
        .iter()
        .map(|at| solid.points[*at])
        .filter(|point| point[1] >= low && point[1] < top - TOLERANCE)
        .map(|point| distance([point[0], point[2]], cone.center))
        .filter(|apart| *apart <= widest)
        .reduce(f64::max)
}

/// Moves the points around the holes of the countersunk bolts onto their
/// cones. A tetrahedron that the move turns over refuses the joint with
/// the countersink of the bolt nearest to it.
pub fn fit_points(solid: &mut Mesh, frame: &Frame, joint: &Joint) -> Result<(), Finding> {
    let Some(span) = stack_layers(joint).last().copied() else {
        return Ok(());
    };
    let mut cones = fitted(frame);
    if cones.iter().all(Option::is_none) {
        return Ok(());
    }
    let surface = fixed(solid);
    for cone in cones.iter_mut().flatten() {
        if let Some(reach) = wall_reach(solid, &surface, cone, span[1]) {
            cone.scale = reach / cone.cone.bottom;
        }
    }
    fit(solid.points.iter_mut(), &cones, span[1])?;
    let points = &solid.points;
    let tets = solid.blocks.iter().flat_map(|block| &block.tets);
    let Some(turned) = tets
        .map(|tet| tet.map(|corner| points[corner]))
        .find(|corners| volume6(*corners) <= 0.0)
    else {
        let [flipped, moved] = polish(solid, &surface);
        crate::trace::line(|| format!("tet cone: {flipped} flips, {moved} moves after the fit"));
        return Ok(());
    };
    let gap = |bolt: &usize| {
        let center = frame.bolts[*bolt].hole.center;
        distance(center, [turned[0][0], turned[0][2]])
    };
    let sunk = (0..cones.len()).filter(|bolt| cones[*bolt].is_some());
    let bolt = sunk.min_by(|one, two| gap(one).total_cmp(&gap(two)));
    Err(Finding::Countersink {
        bolt: bolt.unwrap_or(0),
    })
}
