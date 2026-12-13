// MCalc - crates/mcalc-fem/examples/grade_probe.rs
// Node counts of the kernel's mesh from the free tetrahedral mesher for
// factors of the size field given on the command line.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: grade_probe <low> <high> <growth> <segments> <project.mcalc>...

use std::path::PathBuf;

use mcalc_core::model::{Joint, ShapeKind};
use mcalc_core::project::Project;
use mcalc_fem::imported::from_msh;
use mcalc_fem::tet::export::to_msh;
use mcalc_fem::tet::{surface, volume, Grade, Part};
use tet_mesher::shape::volume6;
use tet_mesher::{improve, Block};

/// Volume of the block over its points.
fn block_volume(points: &[[f64; 3]], block: &Block) -> f64 {
    let six: f64 = block
        .tets
        .iter()
        .map(|tet| volume6(tet.map(|at| points[at])).abs())
        .sum();
    six / 6.0
}

/// Volume of the part with true circles, without counterbores.
fn round_volume(joint: &Joint, part: Part) -> f64 {
    use std::f64::consts::PI;
    match part {
        Part::Body(index) => {
            let body = &joint.bodies[index];
            let outer = match body.shape {
                ShapeKind::Rectangle => body.size_a * body.size_b,
                ShapeKind::Disc => PI * body.size_a.powi(2) / 4.0,
                ShapeKind::Ring => PI * (body.size_a.powi(2) - body.size_b.powi(2)) / 4.0,
            };
            let holes: f64 = joint
                .bolts()
                .iter()
                .map(|bolt| PI * joint.fasteners[bolt.fastener].hole_diameter.powi(2) / 4.0)
                .sum();
            (outer - holes) * body.thickness
        }
        Part::Adjoining(index) => {
            let body = &joint.bodies[index];
            body.adjoining
                .map_or(0.0, |given| given.area(body.shape) * given.height)
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let factor = |at: usize| args.get(at).and_then(|text| text.parse::<f64>().ok());
    let (Some(low), Some(high), Some(growth), Some(segments)) =
        (factor(0), factor(1), factor(2), factor(3))
    else {
        println!("usage: grade_probe <low> <high> <growth> <segments> <project.mcalc>...");
        return;
    };
    let grade = Grade {
        low,
        high,
        growth,
        ..Grade::FINE
    };
    for path in &args[4..] {
        let joint = match Project::load(&PathBuf::from(path)) {
            Ok(project) => project.joint,
            Err(error) => {
                println!("{path}: does not load: {error:?}");
                continue;
            }
        };
        let shells = match surface(&joint, grade, segments as usize) {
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
        let report = improve(&mut solid.mesh);
        for block in &solid.mesh.blocks {
            let part = solid.parts[block.part];
            let found = block_volume(&solid.mesh.points, block);
            let round = round_volume(&joint, part);
            let share = 100.0 * (found - round) / round;
            println!("  {part:?}: volume {found:.0}, round {round:.0}, {share:+.3} %");
        }
        match from_msh(&to_msh(&solid), &joint) {
            Ok(mesh) => println!(
                "grade {low} {high} {growth} {segments} {path}: {} nodes, {} elements, {report}",
                mesh.nodes.len(),
                mesh.elements.len()
            ),
            Err(finding) => println!("{path}: kernel mesh {finding:?}"),
        }
    }
}
