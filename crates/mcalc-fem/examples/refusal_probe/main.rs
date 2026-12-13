// MCalc - crates/mcalc-fem/examples/refusal_probe/main.rs
// Runs the stages of the free tetrahedral mesher on stored joints and
// prints where and on which part a joint is refused.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: MCALC_FEM_TRACE=1 refusal_probe <project.mcalc>...
//! The level is the one stored in the file. Per part the probe prints the
//! height, the median size of the field on its surface and their ratio,
//! and the smallest angle of its surface triangles.

mod shells;
mod solid;

use std::path::PathBuf;
use std::time::Instant;

use mcalc_core::project::Project;
use mcalc_fem::tet::build::{grade, tet_mesh};
use mcalc_fem::tet::{surface, volume};
use tet_mesher::improve;

use shells::parts;
use solid::flats;

fn probe(path: &str) {
    let joint = match Project::load(&PathBuf::from(path)) {
        Ok(project) => project.joint,
        Err(error) => {
            println!("{path}: does not load: {error:?}");
            return;
        }
    };
    let level = joint.fem.mesh;
    let start = Instant::now();
    let (grade, segments) = grade(level);
    let estimated = mcalc_fem::tet::thin::estimate(&joint, grade).0;
    println!("  estimate {estimated:.0} surface points");
    let shells = match surface(&joint, grade, segments) {
        Ok(shells) => shells,
        Err(finding) => {
            println!("{path} {level:?}: surface {finding:?}");
            whole(&joint);
            return;
        }
    };
    println!(
        "{path} {level:?}: surface {} points in {:.2} s",
        shells.points.len(),
        start.elapsed().as_secs_f64()
    );
    parts(&shells);
    match volume(&shells) {
        Ok(mut solid) => {
            println!(
                "  volume ok: {} points, {} recovered in {} rounds",
                solid.mesh.points.len(),
                solid.mesh.recovered,
                solid.mesh.rounds
            );
            improve(&mut solid.mesh);
            flats(&solid, shells.points.len());
        }
        Err(finding) => println!("  volume {finding:?}"),
    }
    whole(&joint);
}

/// The whole mesher with its tries over the point limit.
fn whole(joint: &mcalc_core::model::Joint) {
    let start = Instant::now();
    match tet_mesh(joint) {
        Ok(mesh) => println!(
            "  mesh ok: {} nodes in {:.1} s",
            mesh.nodes.len(),
            start.elapsed().as_secs_f64()
        ),
        Err(finding) => println!(
            "  mesh {finding:?}, verdict {:?}",
            mcalc_fem::tet::justify::judge(joint, &finding)
        ),
    }
}

fn main() {
    for path in std::env::args().skip(1) {
        probe(&path);
    }
}
