// MCalc - crates/mcalc-fem/tests/tet_kernel.rs
// The kernel's mesh from the free tetrahedral mesher: shapes, volumes,
// node pairs and coupling sets of the sample joints.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::fem::MeshLevel;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{has_errors, validate};
use mcalc_fem::tet::build::tet_mesh;
use tet_mesher::shape::{smallest_dihedral, volume6};

const SAMPLES: [&str; 2] = ["bolt-pattern", "flange-circle"];

fn sample(name: &str) -> Option<Joint> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join(format!("{name}.mcalc"))).ok()?;
    (!has_errors(&validate(&project.joint))).then_some(project.joint)
}

#[test]
fn the_samples_get_a_kernel_mesh_of_second_order() {
    for name in SAMPLES {
        let Some(mut joint) = sample(name) else {
            panic!("sample {name} does not load");
        };
        joint.fem.mesh = MeshLevel::Coarse;
        let mesh = tet_mesh(&joint).unwrap_or_else(|finding| panic!("{name}: {finding:?}"));
        let mut thin = 0;
        for element in &mesh.elements {
            let corners = [0, 1, 2, 3].map(|slot| mesh.nodes[element[slot]]);
            assert!(volume6(corners) > 0.0, "{name}: inverted element");
            for (slot, (a, b)) in [(0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3)]
                .into_iter()
                .enumerate()
            {
                let mid = mesh.nodes[element[4 + slot]];
                let middle = [0, 1, 2].map(|axis| 0.5 * (corners[a][axis] + corners[b][axis]));
                let apart: f64 = (0..3).map(|axis| (mid[axis] - middle[axis]).abs()).sum();
                assert!(apart < 1e-9, "{name}: mid-side node off its edge");
            }
            thin += usize::from(smallest_dihedral(corners) < 5.0);
        }
        assert!(
            thin * 1000 <= mesh.elements.len(),
            "{name}: {thin} flat elements"
        );
        for effect in &mesh.report.circle_effect {
            assert!(effect.abs() < 1e-6, "{name}: volume differs by {effect}");
        }
        for interface in &mesh.interfaces {
            assert!(
                !interface.pairs.is_empty(),
                "{name}: interface without pairs"
            );
            for [lower, upper] in &interface.pairs {
                assert_eq!(mesh.nodes[*lower], mesh.nodes[*upper], "{name}: pair apart");
            }
        }
        for sets in &mesh.bolts {
            assert!(!sets.head.is_empty(), "{name}: bolt without head ring");
            assert!(
                sets.nut.len() + sets.thread.len() > 0,
                "{name}: bolt without nut side"
            );
        }
    }
}
