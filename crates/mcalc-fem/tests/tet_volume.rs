// MCalc - crates/mcalc-fem/tests/tet_volume.rs
// The volume mesh of the free mesher fills every shell with positive tetrahedra.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;
use std::path::PathBuf;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{has_errors, validate};
use mcalc_fem::tet::{surface, volume, Grade};

const SAMPLES: [&str; 3] = ["bolt-pattern", "bolt-row", "flange-circle"];

fn sample(name: &str) -> Option<Joint> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join(format!("{name}.mcalc"))).ok()?;
    (!has_errors(&validate(&project.joint))).then_some(project.joint)
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn triple(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

fn sorted(mut face: [usize; 3]) -> [usize; 3] {
    face.sort_unstable();
    face
}

#[test]
fn every_shell_is_filled_exactly() {
    for name in SAMPLES {
        let Some(joint) = sample(name) else {
            panic!("sample {name} does not load");
        };
        let shells = surface(&joint, Grade::COARSE, 8).unwrap();
        let mesh = volume(&shells).unwrap().mesh;
        for (block, shell) in mesh.blocks.iter().zip(&mesh.shells) {
            let mut faces = HashSet::new();
            let mut total = 0.0;
            for tet in &block.tets {
                let [a, b, c, d] = tet.map(|at| mesh.points[at]);
                let size = triple(sub(b, a), sub(c, a), sub(d, a)) / 6.0;
                assert!(size > 0.0, "{name}: inverted tetrahedron");
                total += size;
                for skip in 0..4 {
                    let rest: Vec<usize> =
                        (0..4).filter(|at| *at != skip).map(|at| tet[at]).collect();
                    faces.insert(sorted([rest[0], rest[1], rest[2]]));
                }
            }
            for triangle in &shell.triangles {
                assert!(
                    faces.contains(&sorted(*triangle)),
                    "{name}: surface triangle missing"
                );
            }
            let enclosed: f64 = shell
                .triangles
                .iter()
                .map(|t| triple(mesh.points[t[0]], mesh.points[t[1]], mesh.points[t[2]]))
                .sum::<f64>()
                .abs()
                / 6.0;
            assert!(
                (total / enclosed - 1.0).abs() < 1e-9,
                "{name}: volume {total} of {enclosed}"
            );
        }
    }
}
