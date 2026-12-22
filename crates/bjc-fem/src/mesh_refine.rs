// BoltJointCheck - crates/bjc-fem/src/mesh_refine.rs
// Mesh of the bodies, refined on the coarse level until every bolt has enough interface pairs.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The grade of the free tetrahedral mesher scales with the bolt diameter,
//! so the coarse level resolves an interface around a bolt with a number
//! of node pairs that depends on how wide the interface is beside the
//! bolt: a narrow ring of many bolts gets few. The clamp force, F_PA and
//! the residual clamp force at a bolt then depend on where the nodes lie.
//! A single bolt owns all pairs, so this matters only with more bolts.
//! The coarse level therefore counts the pairs around every bolt of such a
//! joint (see `pair_count`); where a bolt has fewer than `FEWEST_PAIRS` in
//! one of its interfaces, the grade moves towards that of the fine level
//! and the bodies are meshed again, at most `ROUNDS` times and never finer
//! than the fine level. The pairs of a narrow ring grow about with the
//! inverse of the edge length, as its width holds few edges at any grade;
//! the step aims at `AIM` times the fewest pairs. A grade given for
//! studies and the extruding mesher keep their mesh.
//!
//! Below about 50 pairs the clamp forces per bolt of the coarse level
//! differ from those of the fine level by up to 20 %; from about 50 pairs
//! on by the 3 to 10 % that the coarse level shows in every joint.

use bjc_core::fem::MeshLevel;
use bjc_core::model::Joint;

use crate::contact::pairs;
use crate::finding::Finding;
use crate::mesh::Mesh;
use crate::mesher::guarded;
use crate::pair_count::fewest_pairs;
use crate::run_parts::body_mesh;
use crate::settings::MeshSettings;
use crate::tet::build::tet_mesh_graded;
use crate::tet::field::Grade;
use crate::watch::Watch;

/// Interface pairs around a bolt below which the coarse level refines.
pub const FEWEST_PAIRS: usize = 50;
/// Surplus on `FEWEST_PAIRS` that a refinement aims at.
const AIM: f64 = 1.1;
/// Meshes after the first at most.
const ROUNDS: usize = 2;
/// Sides of a hole polygon on the coarse level.
const SEGMENTS: usize = 8;
/// Least step of the grade towards the fine level.
const LEAST_STEP: f64 = 0.2;

/// The grade the share `share` of the way from the coarse level to the
/// fine one.
fn between(share: f64) -> Grade {
    let (coarse, fine) = (Grade::COARSE, Grade::FINE);
    let mix = |from: f64, to: f64| from + (to - from) * share;
    Grade {
        low: mix(coarse.low, fine.low),
        high: mix(coarse.high, fine.high),
        growth: mix(coarse.growth, fine.growth),
        ..coarse
    }
}

/// The share of the way to the fine level that brings `count` pairs at
/// the share `share` up to `AIM` times `FEWEST_PAIRS`.
pub fn next_share(share: f64, count: usize) -> f64 {
    let (coarse, fine) = (Grade::COARSE.low, Grade::FINE.low);
    let wanted = between(share).low * count as f64 / (AIM * FEWEST_PAIRS as f64);
    ((coarse - wanted) / (coarse - fine)).clamp(share + LEAST_STEP, 1.0)
}

fn studied() -> bool {
    ["BJC_FEM_TET_GRADE", "BJC_FEM_MESHER"]
        .iter()
        .any(|name| std::env::var_os(name).is_some())
}

/// The fewest interface pairs around a bolt of the joint in `mesh`.
pub fn counted(joint: &Joint, mesh: &Mesh) -> usize {
    let axes: Vec<[f64; 2]> = joint.bolts().iter().map(|bolt| [bolt.x, bolt.z]).collect();
    fewest_pairs(&mesh.nodes, &axes, &pairs(mesh, 0.0), mesh.interfaces.len())
}

/// The mesh of the bodies: the given one, or that of the mesh level,
/// refined on the coarse level as described above; true when refined. The
/// watch can end the work between two meshes.
pub(crate) fn body(
    joint: &Joint,
    given: Option<&Mesh>,
    watch: &Watch,
) -> Result<(Mesh, bool), Finding> {
    if let Some(mesh) = given {
        return Ok((mesh.clone(), false));
    }
    let settings = match joint.fem.mesh {
        MeshLevel::Coarse => MeshSettings::coarse(joint),
        MeshLevel::Fine => MeshSettings::fine(joint),
    };
    let mut mesh = body_mesh(joint, &settings)?;
    if joint.fem.mesh != MeshLevel::Coarse || joint.bolts().len() < 2 || studied() {
        return Ok((mesh, false));
    }
    let (mut share, mut refined) = (0.0, false);
    for _ in 0..ROUNDS {
        let count = counted(joint, &mesh);
        if count == 0 || count >= FEWEST_PAIRS || share >= 1.0 {
            break;
        }
        watch.check()?;
        share = next_share(share, count);
        crate::trace::line(|| {
            format!("coarse mesh: {count} pairs at a bolt, grade share {share:.2}")
        });
        let Ok(finer) = guarded(|| tet_mesh_graded(joint, between(share), SEGMENTS)) else {
            break;
        };
        mesh = finer;
        refined = true;
    }
    Ok((mesh, refined))
}
