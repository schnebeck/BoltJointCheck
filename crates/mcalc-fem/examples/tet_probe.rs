// MCalc - crates/mcalc-fem/examples/tet_probe.rs
// Builds the kernel's mesh with the free tetrahedral mesher for project
// files and prints its size, quality and node sets.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: MCALC_FEM_TRACE=1 tet_probe <project.mcalc>...

use std::path::PathBuf;

use mcalc_core::fem::MeshLevel;
use mcalc_core::project::Project;
use mcalc_fem::tet::build::tet_mesh;

fn main() {
    for path in std::env::args().skip(1) {
        let mut joint = match Project::load(&PathBuf::from(&path)) {
            Ok(project) => project.joint,
            Err(error) => {
                println!("{path}: does not load: {error:?}");
                continue;
            }
        };
        for level in [MeshLevel::Coarse, MeshLevel::Fine] {
            joint.fem.mesh = level;
            let mesh = match tet_mesh(&joint) {
                Ok(mesh) => mesh,
                Err(finding) => {
                    println!("{path} {level:?}: {finding:?}");
                    continue;
                }
            };
            let pairs: usize = mesh.interfaces.iter().map(|side| side.pairs.len()).sum();
            println!(
                "{path} {level:?}: {} nodes, {} elements, {pairs} pairs, {:.3} s, aspect {:.1}, volume effects {:?}",
                mesh.nodes.len(),
                mesh.elements.len(),
                mesh.report.seconds,
                mesh.report.aspect,
                mesh.report.circle_effect
            );
            for (bolt, sets) in mesh.bolts.iter().enumerate() {
                let counts = [sets.head.len(), sets.thread.len(), sets.nut.len()];
                println!("  bolt {bolt}: head, thread, nut nodes {counts:?}");
            }
            for (body, faces) in mesh.faces.iter().enumerate() {
                let counts = [
                    faces.bottom.len(),
                    faces.top.len(),
                    faces.outer.len(),
                    faces.bore.len(),
                    faces.end.len(),
                    faces.adjoining_outer.len(),
                    faces.adjoining_inner.len(),
                ];
                println!("  body {body}: bottom, top, outer, bore, end, adjoining outer, inner {counts:?}");
            }
        }
    }
}
