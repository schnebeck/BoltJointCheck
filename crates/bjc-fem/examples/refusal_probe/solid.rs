// BoltJointCheck - crates/bjc-fem/examples/refusal_probe/solid.rs
// Volume diagnostics of the probe: block volumes and flat tetrahedra.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use tet_mesher::shape::volume6;

/// Tetrahedra without volume after the improvement: free faces, corners on
/// the surface and the smallest height over the longest edge.
pub fn flats(volume: &bjc_fem::tet::Volume, surface: usize) {
    let solid = &volume.mesh;
    let mut uses: HashMap<[usize; 3], usize> = HashMap::new();
    let mut owners: HashMap<[usize; 3], Vec<(usize, [usize; 4])>> = HashMap::new();
    let face = |tet: [usize; 4], skip: usize| {
        let mut corners: Vec<usize> = (0..4).filter(|at| *at != skip).map(|at| tet[at]).collect();
        corners.sort_unstable();
        [corners[0], corners[1], corners[2]]
    };
    for (index, block) in solid.blocks.iter().enumerate() {
        for tet in &block.tets {
            for skip in 0..4 {
                *uses.entry(face(*tet, skip)).or_insert(0) += 1;
                owners
                    .entry(face(*tet, skip))
                    .or_default()
                    .push((index, *tet));
            }
        }
    }
    for (index, block) in solid.blocks.iter().enumerate() {
        let total: f64 = block
            .tets
            .iter()
            .map(|tet| volume6(tet.map(|at| solid.points[at])) / 6.0)
            .sum();
        println!(
            "    block {index} {:?}: {} tets, volume {total:.1}",
            volume.parts[block.part],
            block.tets.len()
        );
    }
    let mut shown = 0;
    for (index, block) in solid.blocks.iter().enumerate() {
        for tet in &block.tets {
            let corners = tet.map(|at| solid.points[at]);
            let longest = (0..4)
                .flat_map(|a| (a + 1..4).map(move |b| (a, b)))
                .map(|(a, b)| {
                    let d = [0, 1, 2].map(|i| corners[a][i] - corners[b][i]);
                    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
                })
                .fold(0.0, f64::max);
            let six = volume6(corners);
            if six > 1e-12 * longest.powi(3) || shown >= 4 {
                continue;
            }
            shown += 1;
            let free = (0..4).filter(|skip| uses[&face(*tet, *skip)] == 1).count();
            let on = tet.iter().filter(|at| **at < surface).count();
            println!(
                "    flat tet in block {index}: {free} free faces, {on} corners on the surface, volume6/longest^3 {:.2e}, corners {corners:.4?}",
                six / longest.powi(3)
            );
            for skip in 0..4 {
                let others: Vec<String> = owners[&face(*tet, skip)]
                    .iter()
                    .filter(|(_, other)| other != tet)
                    .map(|(block, other)| {
                        let apex = other.iter().find(|at| !tet.contains(at)).copied();
                        format!(
                            "block {block} apex {apex:?} v6 {:.2e}",
                            volume6(other.map(|at| solid.points[at]))
                        )
                    })
                    .collect();
                println!("      face {skip}: {others:?}");
            }
        }
    }
}
