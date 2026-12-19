// BoltJointCheck - crates/bjc-fem/examples/sizes.rs
// Prints sizes and times of the flange sample on two mesh sizes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use bjc_core::project::Project;
use bjc_fem::{joint_model, mesh_joint, solve, Dof, Limits, MeshSettings};

/// Peak memory of the process in megabytes, read from the system; zero
/// where the system does not tell.
fn peak_megabytes() -> f64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find(|line| line.starts_with("VmHWM:"));
    let kilobytes = line
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|text| text.parse::<f64>().ok());
    kilobytes.unwrap_or(0.0) / 1024.0
}

fn main() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let joint = match Project::load(&folder.join("flange-circle.bjc")) {
        Ok(project) => project.joint,
        Err(error) => {
            println!("the flange sample does not load: {error:?}");
            return;
        }
    };
    let cases = [
        ("coarse", MeshSettings::coarse(&joint)),
        ("fine", MeshSettings::fine(&joint)),
    ];
    for (name, settings) in cases {
        let mesh = match mesh_joint(&joint, &settings) {
            Ok(mesh) => mesh,
            Err(finding) => {
                println!("{name}: mesh refused, {finding:?}");
                continue;
            }
        };
        let mut model = joint_model(&mesh, &joint);
        for faces in &mesh.faces {
            for axis in 0..3 {
                model.hold(&faces.bottom, axis, 0.0);
            }
        }
        let top = mesh
            .bodies
            .last()
            .and_then(|body| body.levels.last().copied())
            .unwrap_or(0.0);
        for (bolt, sets) in mesh.bolts.iter().enumerate() {
            let center = mesh.frame.bolts[bolt].hole.center;
            let head = model.couple([center[0], top, center[1]], &sets.head);
            model.loads.push((
                Dof::Reference {
                    coupling: head,
                    component: 1,
                },
                -10_000.0,
            ));
        }
        let pairs: usize = mesh
            .interfaces
            .iter()
            .map(|interface| interface.pairs.len())
            .sum();
        println!(
            "{name}: size {:.2} mm, {} nodes, {} elements, {} interface pairs, meshing {:.2} s, aspect {:.1}, plan angle {:.1}",
            settings.size, mesh.report.nodes, mesh.report.elements, pairs, mesh.report.seconds, mesh.report.aspect, mesh.report.plan_angle
        );
        match solve(&model, &Limits::default()) {
            Ok(solution) => {
                let stats = solution.stats;
                println!(
                    "{name}: {} unknowns, {} entries, assembly {:.2} s, factorisation {:.2} s, solve {:.3} s, residual {:.1e}, peak memory {:.0} MB",
                    stats.unknowns, stats.entries, stats.assemble_seconds, stats.factor_seconds, stats.solve_seconds, stats.residual, peak_megabytes()
                );
            }
            Err(finding) => println!("{name}: solution refused, {finding:?}"),
        }
    }
}
