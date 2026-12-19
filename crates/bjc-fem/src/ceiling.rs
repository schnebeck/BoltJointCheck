// BoltJointCheck - crates/bjc-fem/src/ceiling.rs
// Brings a mesh below the node ceiling of its level.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Thin bodies and small features hold a mesh above its node target: the
//! plan keeps its edges below a multiple of the lowest layer, a body gets
//! as many layers as keep them below a multiple of the smallest plan
//! triangle, and the plan grows away from a small feature at the pace its
//! smallest angle allows. Longer edges change none of this. The means that
//! do, in the order in which they cost accuracy: one layer through the
//! bodies without a counterbore floor, a faster grading of the plan and
//! the fewest corners per hole. Every means stays in force for the next.

use bjc_core::model::Joint;

use crate::mesh::Mesh;
use crate::mesher::attempt;
use crate::settings::{Clock, MeshSettings};

/// Smallest angle of the faster grading, in degrees; the mesh check asks
/// for ten at least.
pub const STEEP_ANGLE: f64 = 15.0;

/// The settings of the means with the number, or `None` past the last.
fn means(settings: &MeshSettings, number: usize) -> Option<MeshSettings> {
    let mut next = settings.clone();
    match number {
        0 => next.thin_layers = 1,
        1 => next.angle = next.angle.min(STEEP_ANGLE),
        2 => next = next.plain(),
        _ => return None,
    }
    Some(next)
}

/// The mesh, or one with fewer nodes, at most `ceiling` if the means
/// reach it. Returns whether a means was used.
pub fn lowered(
    joint: &Joint,
    settings: &MeshSettings,
    mesh: Mesh,
    ceiling: usize,
    clock: &Clock,
) -> (Mesh, bool) {
    let mut best = mesh;
    let mut tried = settings.clone();
    let mut used = false;
    for number in 0.. {
        let nodes = best.nodes.len();
        if nodes <= ceiling || clock.check().is_err() {
            break;
        }
        let Some(next) = means(&tried, number) else {
            break;
        };
        tried = next;
        let outcome = attempt(joint, &tried, &Clock::start(settings.time_limit));
        if let Ok(next) = outcome {
            if next.nodes.len() < nodes {
                best = next;
                used = true;
            }
        }
    }
    (best, used)
}
