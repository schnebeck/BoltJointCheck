// MCalc - crates/mcalc-fem/examples/surface_probe.rs
// Surface mesh probe: points, triangles and time per body at both grades.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: surface_probe <project.mcalc>...

use std::collections::HashSet;
use std::path::PathBuf;

use mcalc_core::project::Project;
use mcalc_fem::tet::check::{couplings, interface_mismatches};
use mcalc_fem::tet::quality::{
    closed, open_edges, size_ratios, smallest_angle, volume, worst_triangle,
};
use mcalc_fem::tet::{surface, Face, Grade};

fn main() {
    for path in std::env::args().skip(1) {
        let joint = match Project::load(&PathBuf::from(&path)) {
            Ok(project) => project.joint,
            Err(error) => {
                println!("{path}: does not load: {error:?}");
                continue;
            }
        };
        for (name, grade, segments) in [("coarse", Grade::COARSE, 8), ("fine", Grade::FINE, 16)] {
            let mesh = match surface(&joint, grade, segments) {
                Ok(mesh) => mesh,
                Err(finding) => {
                    println!("{path} {name}: {finding:?}");
                    continue;
                }
            };
            let mut ratios = size_ratios(&mesh);
            ratios.sort_by(f64::total_cmp);
            let share = |limit: f64| {
                ratios.iter().filter(|ratio| **ratio > limit).count() as f64 / ratios.len() as f64
            };
            println!(
                "{path} {name}: {} points, {} levels with {} points, {:.3} s, h {:.2}..{:.2}, angle {:.1}, size ratio max {:.2} over1.5 {:.2} %, interface mismatches {}",
                mesh.points.len(),
                mesh.levels.len(),
                mesh.levels.iter().map(|level| level.points.len()).sum::<usize>(),
                mesh.seconds,
                mesh.field.smallest(),
                mesh.field.largest(),
                smallest_angle(&mesh),
                ratios.last().copied().unwrap_or(0.0),
                100.0 * share(1.5),
                interface_mismatches(&mesh, &joint)
            );
            for shell in &mesh.shells {
                let used: HashSet<usize> = shell.triangles.iter().flatten().copied().collect();
                println!(
                    "  {:?}: {} points, {} triangles ({} on walls), closed {}, volume {:.1}",
                    shell.part,
                    used.len(),
                    shell.triangles.len(),
                    shell
                        .faces
                        .iter()
                        .filter(|face| **face == Face::Wall)
                        .count(),
                    closed(shell),
                    volume(&mesh, shell)
                );
            }
            println!(
                "  couplings head/nut/thread per bolt: {:?}",
                couplings(&mesh, &joint)
            );
            println!("  worst triangle: {:?}", worst_triangle(&mesh));
            for shell in &mesh.shells {
                for edge in open_edges(shell).iter().take(4) {
                    let ends = edge.map(|point| mesh.points[point]);
                    println!("  open edge of {:?}: {ends:?}", shell.part);
                }
            }
        }
    }
}
