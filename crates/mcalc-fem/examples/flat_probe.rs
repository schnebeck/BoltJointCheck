// MCalc - crates/mcalc-fem/examples/flat_probe.rs
// Finds the flattest tetrahedra of the free mesher after the volume step
// and after the improvement, with their corners and boundary faces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: MCALC_FEM_TET_GRADE="..." flat_probe <project.mcalc>

use std::collections::HashMap;
use std::path::PathBuf;

use mcalc_core::project::Project;
use mcalc_fem::tet::build::grade;
use mcalc_fem::tet::surface::surface;
use mcalc_fem::tet::volume::{volume, Volume};
use tet_mesher::improve;
use tet_mesher::shape::{smallest_dihedral, volume6};

/// Tetrahedra shown per stage.
const SHOWN: usize = 6;

fn face(tet: [usize; 4], skip: usize) -> [usize; 3] {
    let mut corners: Vec<usize> = (0..4)
        .filter(|slot| *slot != skip)
        .map(|slot| tet[slot])
        .collect();
    corners.sort_unstable();
    [corners[0], corners[1], corners[2]]
}

fn show(stage: &str, solid: &Volume) {
    let volume = &solid.mesh;
    let mut counts: HashMap<[usize; 3], usize> = HashMap::new();
    for block in &volume.blocks {
        for tet in &block.tets {
            for skip in 0..4 {
                *counts.entry(face(*tet, skip)).or_insert(0) += 1;
            }
        }
    }
    let mut all = Vec::new();
    for (index, block) in volume.blocks.iter().enumerate() {
        for tet in &block.tets {
            let corners = tet.map(|corner| volume.points[corner]);
            let longest = (0..4)
                .flat_map(|a| (a + 1..4).map(move |b| (a, b)))
                .map(|(a, b)| {
                    let d = [0, 1, 2].map(|i| corners[a][i] - corners[b][i]);
                    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
                })
                .fold(0.0, f64::max);
            let relative = volume6(corners) / longest.powi(3);
            all.push((relative, smallest_dihedral(corners), index, *tet));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("{stage}: {} tets", all.len());
    for (relative, angle, block, tet) in all.iter().take(SHOWN) {
        let part = solid.parts[volume.blocks[*block].part];
        let free: Vec<usize> = (0..4).map(|skip| counts[&face(*tet, skip)]).collect();
        println!("  volume6/L^3 {relative:.3e}, angle {angle:.2}, {part:?}, face uses {free:?}");
        for corner in tet {
            let p = volume.points[*corner];
            println!("    {corner}: [{:.4}, {:.4}, {:.4}]", p[0], p[1], p[2]);
        }
    }
}

fn main() {
    for path in std::env::args().skip(1) {
        let joint = Project::load(&PathBuf::from(&path)).expect("loads").joint;
        let (grade, sides) = grade(joint.fem.mesh);
        let shells = match surface(&joint, grade, sides) {
            Ok(shells) => shells,
            Err(finding) => {
                println!("{path}: surface {finding:?}");
                continue;
            }
        };
        let mut solid = match volume(&shells) {
            Ok(solid) => solid,
            Err(finding) => {
                println!("{path}: volume {finding:?}");
                continue;
            }
        };
        show("after volume", &solid);
        let report = improve(&mut solid.mesh);
        println!("{report}");
        show("after improvement", &solid);
    }
}
