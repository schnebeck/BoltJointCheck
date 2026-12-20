// BoltJointCheck - crates/bjc-fem/examples/fem.rs
// Calculates a project with the finite element kernel and prints the result.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: fem <project file> [guideline|equivalent|cylinder|cylinder-ends|solid] [coarse|fine] [preload in N]
//! [ends=<force in N>] [stick|mu=<coefficient>] [free]
//! `free` lets the held face change its cross-section. For the solid bolt:
//! [thread=core|stress|nominal] [bearing=contact] [divisions=<count>] [head=<height in mm>]
//! [tie=<factor on the tie stiffness>].

use std::path::Path;
use std::process::ExitCode;

use bjc_core::fem::{CrossSection, MeshLevel};
use bjc_core::fem_solid::{Bearing, ThreadDiameter};
use bjc_core::project::Project;
use bjc_fem::{analyse, BoltMode, Friction, Options};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some(file) = arguments.first() else {
        eprintln!(
            "usage: fem <project file> [guideline|equivalent|cylinder|cylinder-ends|solid] [coarse|fine] [preload] [ends=<force>] [free] [bare-thread]"
        );
        return ExitCode::FAILURE;
    };
    let mut project = match Project::load(Path::new(file)) {
        Ok(project) => project,
        Err(error) => {
            eprintln!("no project {file}: {error:?}");
            return ExitCode::FAILURE;
        }
    };
    let mut options = Options::default();
    for word in &arguments[1..] {
        match word.as_str() {
            "guideline" => options.mode = BoltMode::Guideline,
            "equivalent" => options.mode = BoltMode::Equivalent,
            "cylinder" => options.mode = BoltMode::Cylinder,
            "cylinder-ends" => options.mode = BoltMode::CylinderEnds,
            "solid" => options.mode = BoltMode::Solid,
            "coarse" => project.joint.fem.mesh = MeshLevel::Coarse,
            "fine" => project.joint.fem.mesh = MeshLevel::Fine,
            "stick" => options.friction = Friction::Sticking,
            "free" => project.joint.fem.cross_section = CrossSection::Free,
            "thread=core" => project.joint.fem.solid.thread = ThreadDiameter::Core,
            "thread=stress" => project.joint.fem.solid.thread = ThreadDiameter::Stress,
            "thread=nominal" => project.joint.fem.solid.thread = ThreadDiameter::Nominal,
            "bearing=contact" => project.joint.fem.solid.bearing = Bearing::Contact,
            "bare-thread" => options.bare_thread = true,
            other if other.starts_with("tie=") => options.solid_tie = other[4..].parse().ok(),
            other if other.starts_with("divisions=") => {
                project.joint.fem.solid.divisions = other[10..].parse().ok()
            }
            other if other.starts_with("head=") => {
                project.joint.fem.solid.head_height = other[5..].parse().ok()
            }
            other => match (
                other.strip_prefix("ends="),
                other.strip_prefix("mu="),
                other.parse::<f64>(),
            ) {
                (Some(force), _, _) => options.ends = force.parse().ok(),
                (None, Some(value), _) => match value.parse() {
                    Ok(value) => options.friction = Friction::Given(value),
                    Err(_) => {
                        eprintln!("no coefficient in {other}");
                        return ExitCode::FAILURE;
                    }
                },
                (None, None, Ok(preload)) => project.joint.fem.preload = Some(preload),
                _ => {
                    eprintln!("unknown word {other}");
                    return ExitCode::FAILURE;
                }
            },
        }
    }
    let analysis = match analyse(&project.joint, &options) {
        Ok(analysis) => analysis,
        Err(finding) => {
            eprintln!("no result: {} ({finding:?})", finding.name());
            return ExitCode::FAILURE;
        }
    };
    let sizes = analysis.sizes;
    println!(
        "mode = {:?}, interface = {:?}, friction = {}",
        analysis.mode, analysis.sliding, analysis.friction
    );
    println!(
        "nodes = {}, unknowns = {}, entries = {}, pairs = {}",
        sizes.nodes, sizes.unknowns, sizes.entries, sizes.pairs
    );
    println!("rounds = {:?}, undecided = {:?}, seconds: mesh {:.2}, assemble {:.2}, factor {:.2}, total {:.2}", sizes.rounds, sizes.undecided, sizes.mesh_seconds, sizes.assemble_seconds, sizes.factor_seconds, sizes.total_seconds);
    for kind in &analysis.types {
        println!("type {}: preload {:.1} ({:?}), bolt {:.4e} (guideline {:.4e}), parts {:.4e} (guideline {:.4e})", kind.fastener, kind.preload, kind.source, kind.bolt_model, kind.bolt_guideline, kind.parts_model, kind.parts_guideline);
    }
    println!(
        "bolt, preload, force, added, bending, bending mid, shear, residual clamp, plate relief, F_KQ, S_G"
    );
    for bolt in &analysis.bolts {
        println!(
            "{}, {:.1}, {:.1}, {:.2}, {:.2}, {:.2}, {:.2}, {:.1}, {:.1}, {:.1}, {:.3}",
            bolt.name,
            bolt.preload,
            bolt.force,
            bolt.added,
            bolt.bending,
            bolt.bending_mid,
            bolt.shear,
            bolt.residual_clamp,
            bolt.plate_relief,
            bolt.slip.friction_clamp,
            bolt.slip.safety
        );
    }
    for face in &analysis.interfaces {
        println!("interface {:?}: clamp {:.1} (preload {:.1}), open {:.4} (preload {:.4}), friction force {:.1}, pressure up to {:.1}", face.bodies, face.clamp, face.clamp_preload, face.open_share, face.open_share_preload, face.friction_force, face.pressure_max);
    }
    for seal in &analysis.seals {
        println!("o-ring in body {}: force {:.1} N (preload {:.1} N), per length {:.3} N/mm (preload {:.3} N/mm), least squeeze {:?} (preload {:?}), installed and least of the norm {:?}", seal.body, seal.force[1], seal.force[0], seal.line[1], seal.line[0], seal.squeeze[1], seal.squeeze[0], seal.installed);
    }
    ExitCode::SUCCESS
}
