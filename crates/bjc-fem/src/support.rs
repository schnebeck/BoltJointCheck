// BoltJointCheck - crates/bjc-fem/src/support.rs
// Supports of the held face: the whole face held, or held along its surface only.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! With the cross-section held every node of the face keeps its place.
//! With the cross-section free the face keeps its place along its surface
//! and moves freely along its normal:
//!
//! - A lateral face of a circular outline holds the axial and the
//!   circumferential displacement of every node; the node gets a frame of
//!   radial, axial and circumferential axis about the centre of the outline.
//! - A lateral face of a rectangular outline holds, on every side, the
//!   displacement along the side and the axial one. A node on two sides, at
//!   a corner, holds both directions of the plane.
//! - A lower, upper or end face holds the axial displacement of every node.
//!   In the plane two nodes stop the rigid motion: the first node of the face
//!   in x and z, the node farthest from it across the line between them.

use bjc_core::adjoining::Outline;
use bjc_core::fem::{BodyFace, CrossSection, Face};
use bjc_core::model::{Body, Joint, ShapeKind};
use fem_contact::{Dof, Model};

use crate::finding::Finding;

/// Holds the nodes `held` of the face `place` of the joint `joint`.
pub fn hold(
    model: &mut Model,
    joint: &Joint,
    place: BodyFace,
    held: &[usize],
    cross_section: CrossSection,
) -> Result<(), Finding> {
    if cross_section == CrossSection::Held {
        for axis in 0..3 {
            model.hold(held, axis, 0.0);
        }
        return Ok(());
    }
    let body = joint.bodies.get(place.body).ok_or(Finding::Setup)?;
    match lateral(body, place.face) {
        Some(Outline::Circle { center, .. }) => hold_round(model, held, center),
        Some(Outline::Rectangle { center, half }) => hold_straight(model, held, center, half),
        None => hold_plane(model, held),
    }
}

/// Outline of a lateral face; none for a lower, upper or end face.
pub fn lateral(body: &Body, face: Face) -> Option<Outline> {
    let center = [body.x, body.z];
    match face {
        Face::Bottom | Face::Top | Face::End => None,
        Face::Outer => Some(match body.shape {
            ShapeKind::Rectangle => Outline::Rectangle {
                center,
                half: [body.size_a / 2.0, body.size_b / 2.0],
            },
            ShapeKind::Disc | ShapeKind::Ring => Outline::Circle {
                center,
                radius: body.size_a / 2.0,
            },
        }),
        Face::AdjoiningOuter => body.adjoining.map(|part| part.outer(body.shape)),
        Face::AdjoiningInner => body.adjoining.and_then(|part| part.inner(body.shape)),
    }
}

fn hold_round(model: &mut Model, held: &[usize], center: [f64; 2]) -> Result<(), Finding> {
    for node in held {
        let place = model.nodes[*node];
        let radial = [place[0] - center[0], place[2] - center[1]];
        let length = radial[0].hypot(radial[1]);
        if length <= 0.0 {
            return Err(Finding::Setup);
        }
        let [c, s] = [radial[0] / length, radial[1] / length];
        model
            .frames
            .push((*node, [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]));
        for axis in [1, 2] {
            model.supports.push((Dof::Local { node: *node, axis }, 0.0));
        }
    }
    Ok(())
}

fn hold_straight(
    model: &mut Model,
    held: &[usize],
    center: [f64; 2],
    half: [f64; 2],
) -> Result<(), Finding> {
    let tolerance = 1e-6 * half[0].max(half[1]);
    for node in held {
        let place = model.nodes[*node];
        let off = [
            ((place[0] - center[0]).abs() - half[0]).abs(),
            ((place[2] - center[1]).abs() - half[1]).abs(),
        ];
        // A side at x = const holds z, a side at z = const holds x.
        let on_x_side = off[0] <= tolerance || (off[1] > tolerance && off[0] <= off[1]);
        let on_z_side = off[1] <= tolerance || (off[0] > tolerance && off[1] < off[0]);
        model.hold(&[*node], 1, 0.0);
        if on_x_side {
            model.hold(&[*node], 2, 0.0);
        }
        if on_z_side {
            model.hold(&[*node], 0, 0.0);
        }
    }
    Ok(())
}

fn hold_plane(model: &mut Model, held: &[usize]) -> Result<(), Finding> {
    let first = *held.first().ok_or(Finding::Setup)?;
    let start = model.nodes[first];
    let apart = |node: &usize| {
        let place = model.nodes[*node];
        (place[0] - start[0]).hypot(place[2] - start[2])
    };
    let far = *held
        .iter()
        .max_by(|a, b| apart(a).total_cmp(&apart(b)))
        .ok_or(Finding::Setup)?;
    let length = apart(&far);
    if length <= 0.0 {
        return Err(Finding::Setup);
    }
    let end = model.nodes[far];
    let [c, s] = [(end[0] - start[0]) / length, (end[2] - start[2]) / length];
    for node in held.iter().filter(|node| **node != far) {
        model.hold(&[*node], 1, 0.0);
    }
    model.hold(&[first], 0, 0.0);
    model.hold(&[first], 2, 0.0);
    model
        .frames
        .push((far, [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]));
    for axis in [1, 2] {
        model.supports.push((Dof::Local { node: far, axis }, 0.0));
    }
    Ok(())
}
