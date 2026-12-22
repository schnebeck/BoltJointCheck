// BoltJointCheck - crates/bjc-fem/src/run_parts.rs
// Parts of a calculation: the thread pool, the mesh of the bodies and the load steps.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::Joint;
use fem_contact::kernel::Contact;

use crate::finding::Finding;
use crate::mesh::Mesh;
use crate::mesher::{guarded, mesh_joint};
use crate::result::Sliding;
use crate::settings::MeshSettings;
use crate::steps::{two_steps, Stage, Steps};
use crate::watch::Watch;

/// Runs the load steps with sliding and, if that does not settle, with a
/// sticking interface.
pub(crate) fn settled_steps(
    contact: &Contact,
    watch: &Watch,
    stage: &Stage,
    friction: Option<f64>,
) -> Result<(Steps, Sliding), Finding> {
    let sticking = || two_steps(contact, watch, stage, None);
    let Some(friction) = friction else {
        return Ok((sticking()?, Sliding::Sticking));
    };
    match two_steps(contact, watch, stage, Some(friction)) {
        Ok(steps) => Ok((steps, Sliding::Followed)),
        Err(Finding::Contact { .. }) => Ok((sticking()?, Sliding::Unsettled)),
        Err(other) => Err(other),
    }
}

/// Runs the work on the thread pool of the kernel; `BJC_FEM_THREADS`
/// sets another thread count for measurements.
pub(crate) fn on_pool<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    let asked = std::env::var("BJC_FEM_THREADS").ok();
    if let Some(count) = asked.and_then(|text| text.parse::<usize>().ok()) {
        fem_contact::kernel::set_threads(count);
    }
    fem_contact::kernel::run(work)
}

/// The mesh of the bodies from the free tetrahedral mesher; the extruding
/// mesher takes over a joint it refuses; the mesh then says that it lacks
/// the fine bearing rings. `BJC_FEM_MESHER=layered` asks
/// for the extruding mesher alone, for measurements.
pub(crate) fn body_mesh(joint: &Joint, settings: &MeshSettings) -> Result<Mesh, Finding> {
    let layered = std::env::var("BJC_FEM_MESHER").is_ok_and(|text| text.trim() == "layered");
    if layered {
        return mesh_joint(joint, settings);
    }
    guarded(|| crate::tet::build::tet_mesh(joint)).or_else(|finding| {
        crate::trace::line(|| format!("tet mesh refused: {finding:?}; extruding mesher"));
        // A groove only the free mesher meshes: its refusal is the reason.
        let layered = mesh_joint(joint, settings).map(|mut mesh| {
            mesh.report.plain_rings = true;
            mesh
        });
        layered.map_err(|other| match other {
            Finding::Groove { .. } => finding,
            other => other,
        })
    })
}
