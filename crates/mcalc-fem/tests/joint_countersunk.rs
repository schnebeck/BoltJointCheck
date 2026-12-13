// MCalc - crates/mcalc-fem/tests/joint_countersunk.rs
// Countersunk heads in the joint model against hexagon heads on the same joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the sample `countersunk-cover`: four screws ISO 10642 -
//! M10 x 30 - 10.9 in countersinks of a cover 15 mm thick on a tapped base
//! plate. Its counterpart carries hexagon heads on the cover with the same
//! length of engaged thread. Both run on the extruding mesher; the free
//! mesher meets the cone in `tet_cone`.

use std::path::PathBuf;

use mcalc_core::assembly::HeadKind;
use mcalc_core::calc::single::verify;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::result::TypeResult;
use mcalc_fem::{analyse, mesh_joint, MeshSettings, Options};

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("countersunk-cover.mcalc")).expect("sample");
    project.joint
}

fn hexagon() -> Joint {
    let mut joint = sample();
    let sunk = verify(&joint).expect("countersunk").resilience.clamp_length;
    let kind = &mut joint.fasteners[0];
    let engaged = kind.length_below_bearing() - sunk;
    kind.head_kind = HeadKind::Hexagon;
    kind.countersunk = None;
    kind.head_diameter = 14.63;
    kind.bolt_length = 15.0 + engaged;
    joint
}

/// Resilience of the parts and load factor Phi_K of the model on the mesh
/// of the extruding mesher and of the guideline.
fn resilience(name: &str, joint: &Joint) -> TypeResult {
    let mesh = mesh_joint(joint, &MeshSettings::coarse(joint)).expect("extruded mesh");
    let options = Options {
        mesh: Some(mesh),
        ..Options::default()
    };
    let analysis = analyse(joint, &options).unwrap_or_else(|f| panic!("{name}: {f:?}"));
    let found = analysis.types[0];
    let factor = |parts: f64, bolt: f64| parts / (parts + bolt);
    println!(
        "{name}: delta_P model {:.4e}, guideline {:.4e} mm/N; Phi_K model {:.4}, guideline {:.4}; \
         {} nodes",
        found.parts_model,
        found.parts_guideline,
        factor(found.parts_model, found.bolt_model),
        factor(found.parts_guideline, found.bolt_guideline),
        analysis.sizes.nodes,
    );
    found
}

/// The model takes the cone of the countersink: the parts of the
/// countersunk joint come out stiffer than those of the hexagon joint, as
/// in the guideline, and both stay within a factor of two of it.
#[test]
fn countersunk_heads_clamp_stiffer_than_hexagon_heads() {
    let sunk = resilience("countersunk", &sample());
    let flat = resilience("hexagon", &hexagon());
    assert!(sunk.parts_guideline < flat.parts_guideline);
    assert!(sunk.parts_model < flat.parts_model);
    for found in [sunk, flat] {
        let ratio = found.parts_model / found.parts_guideline;
        assert!((0.5..2.0).contains(&ratio), "model over guideline {ratio}");
    }
}

/// The extruding mesher lays the head set on the cone between the depths
/// of the bearing ring.
#[test]
fn the_cone_carries_the_head() {
    let joint = sample();
    let mesh = mesh_joint(&joint, &MeshSettings::coarse(&joint)).expect("mesh");
    let cone = joint.fasteners[0].cone().expect("cone");
    let [outer, inner] = cone.bearing_depths();
    let bolt = &joint.bolts()[0];
    assert!(!mesh.bolts[0].head.is_empty());
    for node in &mesh.bolts[0].head {
        let [x, y, z] = mesh.nodes[*node];
        let depth = 15.0 - y;
        assert!(
            depth > outer - 1e-6 && depth < inner + 1e-6,
            "depth {depth}"
        );
        let radius = (x - bolt.x).hypot(z - bolt.z);
        let wall = cone.radius_at(depth);
        assert!((radius - wall).abs() < 0.1 * wall, "radius {radius}");
    }
}
