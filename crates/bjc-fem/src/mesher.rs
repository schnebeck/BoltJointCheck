// BoltJointCheck - crates/bjc-fem/src/mesher.rs
// Meshes a joint within its limits and checks the mesh before handing it out.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::panic::{catch_unwind, AssertUnwindSafe};

use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;

use crate::ceiling::lowered;
use crate::check_measure::{pairs, shapes, volumes};
use crate::check_rings::bearing_areas;
use crate::check_topology::{holes, orientation, surface};
use crate::cone::{fit, fitted};
use crate::extrude::extrude;
use crate::finding::Finding;
use crate::frame::frame;
use crate::layers::{lowest_layer, FLAT};
use crate::mesh::{Mesh, MeshReport};
use crate::plan::triangulate;
use crate::sets::attach;
use crate::settings::{Clock, MeshSettings};

/// Largest number of further attempts after a limit stopped one.
const EASINGS: usize = 3;
/// Largest number of changes of the sizes towards a node target.
const RESIZES: usize = 6;
/// A node count within this factor of the target is near enough.
const NEAR: f64 = 1.25;

/// Runs every check on the mesh and fills its report. A mesh that fails one
/// of them is not handed out.
pub fn check(mesh: &mut Mesh, joint: &Joint, size: f64) -> Result<(), Finding> {
    orientation(mesh)?;
    for body in 0..mesh.bodies.len() {
        surface(mesh, body)?;
        holes(mesh, body)?;
    }
    let circle_effect = volumes(mesh, joint)?;
    let cut = bearing_areas(mesh, joint)?;
    let (plan_angle, aspect) = shapes(mesh)?;
    pairs(mesh, size)?;
    mesh.report = MeshReport {
        nodes: mesh.nodes.len(),
        elements: mesh.elements.len(),
        plan_triangles: mesh.plan.members.iter().map(Vec::len).sum(),
        plan_angle,
        aspect,
        circle_effect,
        cut,
        welded: mesh.frame.welded,
        ..MeshReport::default()
    };
    Ok(())
}

fn build(joint: &Joint, settings: &MeshSettings, clock: &Clock) -> Result<Mesh, Finding> {
    settings.checked()?;
    // Whole node levels through the body cannot leave out the annulus of a
    // ring groove; the free mesher meshes it.
    if let Some(body) = joint.bodies.iter().position(|body| body.groove.is_some()) {
        return Err(Finding::Groove { body });
    }
    // Low layers bound the edge length in the plan: a longer edge over a
    // lower layer gives elements flatter than the check allows.
    let low = lowest_layer(joint, settings.layer, settings.thin_layers);
    let settings = &settings.within(FLAT * low);
    let frame = frame(joint, settings)?;
    // A plan point carries at least four nodes per layer, so the node limit
    // bounds the points the refinement may add.
    let budget = settings.node_limit / 4 + 1000;
    let plan = triangulate(&frame, settings, budget)?;
    clock.check()?;
    let mut pile = extrude(joint, &frame, &plan, settings)?;
    clock.check()?;
    if let (Some(last), Some(span)) = (pile.bodies.last(), stack_layers(joint).last()) {
        let nodes = last.nodes.clone();
        fit(pile.nodes[nodes].iter_mut(), &fitted(&frame), span[1])?;
    }
    let mut mesh = Mesh {
        nodes: pile.nodes,
        elements: pile.elements,
        bodies: pile.bodies,
        mids: pile.mids,
        plan,
        frame,
        interfaces: Vec::new(),
        bolts: Vec::new(),
        faces: Vec::new(),
        report: MeshReport::default(),
    };
    if mesh.nodes.len() > settings.node_limit {
        let nodes = mesh.nodes.len();
        return Err(Finding::NodeLimit {
            nodes,
            limit: settings.node_limit,
        });
    }
    attach(&mut mesh, joint);
    clock.check()?;
    check(&mut mesh, joint, settings.size)?;
    clock.check()?;
    crate::trace::line(|| {
        let nodes = mesh.nodes.len();
        let size = settings.size;
        let layer = settings.layer;
        format!("mesh attempt: {nodes} nodes, edge {size:.3} mm, layer {layer:.3} mm")
    });
    Ok(mesh)
}

/// One attempt within `guarded`.
pub(crate) fn attempt(
    joint: &Joint,
    settings: &MeshSettings,
    clock: &Clock,
) -> Result<Mesh, Finding> {
    guarded(|| build(joint, settings, clock))
}

/// The mesh of `work`; a fault inside the libraries or the own code ends as
/// the internal finding instead of ending the program.
pub(crate) fn guarded(work: impl FnOnce() -> Result<Mesh, Finding>) -> Result<Mesh, Finding> {
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(outcome) => outcome,
        Err(fault) => {
            let text = fault.downcast_ref::<String>().cloned();
            let text = text.or_else(|| fault.downcast_ref::<&str>().map(|text| text.to_string()));
            Err(Finding::Internal(text.unwrap_or_default()))
        }
    }
}

/// One attempt and, as long as a node, time or refinement limit stops it,
/// further ones: with the sizes raised and, at last, with the fewest corners
/// per hole and the flattest grading as well. Returns the settings of the
/// last attempt and whether they are coarser than the given ones.
fn eased(joint: &Joint, settings: &MeshSettings) -> (Result<Mesh, Finding>, MeshSettings, bool) {
    let mut tried = settings.clone();
    let mut outcome = attempt(joint, &tried, &Clock::start(settings.time_limit));
    let mut coarsened = false;
    for step in 0..EASINGS {
        let stopped = matches!(&outcome, Err(finding) if finding.eased_by_coarsening());
        if !stopped {
            break;
        }
        tried = if step + 1 < EASINGS {
            tried.coarser()
        } else {
            tried.plain().coarser()
        };
        outcome = attempt(joint, &tried, &Clock::start(settings.time_limit));
        coarsened = true;
    }
    (outcome, tried, coarsened)
}

/// How far a node count lies from the target, as a factor of one or more.
fn off(nodes: usize, target: usize) -> f64 {
    let ratio = nodes as f64 / target as f64;
    ratio.max(1.0 / ratio)
}

/// Meshes the joint. When a node, time or refinement limit stops an
/// attempt, coarser settings follow; a stop of the last of them refuses
/// the mesh.
/// With a node target the sizes then change, a bounded number of times,
/// until the node count lies near the target or stops coming closer; holes
/// and bearing rings set a floor that longer edges do not lower. A mesh
/// above the node ceiling then goes through the means of `ceiling`.
pub fn mesh_joint(joint: &Joint, settings: &MeshSettings) -> Result<Mesh, Finding> {
    let clock = Clock::start(settings.time_limit);
    let (outcome, used, coarsened) = eased(joint, settings);
    let mut mesh = outcome?;
    let mut kept = used.clone();
    if let Some(target) = settings.node_target {
        let mut tried = used;
        for _ in 0..RESIZES {
            let nodes = mesh.nodes.len();
            if off(nodes, target) <= NEAR || clock.check().is_err() {
                break;
            }
            // The node count falls with the edge length by a power between
            // two, where the plan governs, and three, where the layers do.
            let factor = (nodes as f64 / target as f64).powf(0.4).clamp(0.5, 2.0);
            tried = tried.scaled(factor);
            let Ok(next) = attempt(joint, &tried, &Clock::start(settings.time_limit)) else {
                break;
            };
            if off(next.nodes.len(), target) >= off(nodes, target) {
                break;
            }
            mesh = next;
            kept = tried.clone();
        }
    }
    let mut coarsened = coarsened;
    if let Some(ceiling) = settings.node_ceiling {
        let used;
        (mesh, used) = lowered(joint, &kept, mesh, ceiling, &clock);
        coarsened |= used;
        mesh.report.above = (mesh.nodes.len() > ceiling).then_some(ceiling);
    }
    mesh.report.coarsened = coarsened;
    mesh.report.seconds = clock.seconds();
    Ok(mesh)
}
