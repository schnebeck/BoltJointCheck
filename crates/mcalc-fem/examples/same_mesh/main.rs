// MCalc - crates/mcalc-fem/examples/same_mesh/main.rs
// Writes kernel models as CalculiX input together with the kernel's results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: same_mesh <project file> <folder> [ends=<force>] [divisions=<count>]
//! [segments=<count>]
//!
//! Meshes the joint with the kernel and writes into the folder, each with
//! the kernel's own result as `<name>.kernel`:
//! `1-body.inp`, the first body with nodal loads;
//! `2-coupled.inp`, the first body with a rigid coupling;
//! `3-preload.inp` and `3-load.inp`, the two steps of the joint without
//! friction and with bolts that carry axial force only, in the state of
//! the pairs that the kernel found;
//! `4-*`, the same with the whole stiffness of the bolts;
//! `5-*`, that with the friction of the interface, its pairs sticking or
//! sliding as in the kernel;
//! `6-*`, the joint of `4-*` with gaps whose state CalculiX finds itself.
//! With `ends` an axial force pulls the ends of every bolt apart in place
//! of the loads of the joint. `divisions` sets the edge length as a share
//! of the longest extent of the joint, `segments` the corners of a hole
//! circle; without them the mesh level of the project file applies.

#![allow(clippy::needless_range_loop)]

mod body;
mod bolt_springs;
mod couplings;
mod deck;
mod frames;
mod joint;
mod joint_deck;
mod record;
mod springs;

use std::path::Path;
use std::process::ExitCode;

use mcalc_core::fem::MeshLevel;
use mcalc_core::project::Project;
use mcalc_fem::element::Elastic;
use mcalc_fem::joint_model::POISSON;
use mcalc_fem::{mesh_joint, MeshSettings};

use crate::joint::Variant;

fn run(arguments: &[String]) -> Result<(), String> {
    let [file, folder, words @ ..] = arguments else {
        return Err(
            "usage: same_mesh <project file> <folder> [ends=<force>] [divisions=<count>] [segments=<count>]"
                .to_string(),
        );
    };
    let project = Project::load(Path::new(file)).map_err(|error| format!("{file}: {error:?}"))?;
    let joint = project.joint;
    let mut pull = None;
    let mut divisions = None;
    let mut segments = 12.0;
    for word in words {
        let value = |text: &str| {
            text.parse::<f64>()
                .map_err(|_| format!("no number in {word}"))
        };
        if let Some(text) = word.strip_prefix("ends=") {
            pull = Some(value(text)?);
        } else if let Some(text) = word.strip_prefix("divisions=") {
            divisions = Some(value(text)?);
        } else if let Some(text) = word.strip_prefix("segments=") {
            segments = value(text)?;
        } else {
            return Err(format!("unknown word {word}"));
        }
    }
    let settings = match divisions {
        Some(count) => MeshSettings::for_joint(&joint, count, segments.max(6.0) as usize),
        None => match joint.fem.mesh {
            MeshLevel::Coarse => MeshSettings::coarse(&joint),
            MeshLevel::Fine => MeshSettings::fine(&joint),
        },
    };
    let mesh = mesh_joint(&joint, &settings).map_err(|finding| format!("{finding:?}"))?;
    let folder = Path::new(folder);
    std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let first = joint.bodies.first().ok_or("a joint without bodies")?;
    let material = Elastic {
        modulus: first.material.modulus,
        poisson: POISSON,
    };
    body::write_both(&mesh, material, folder)?;
    let friction = joint.assembly.friction_interface;
    let variants = [
        ("3", false, false, 0.0),
        ("4", true, false, 0.0),
        ("5", true, false, friction),
        ("6", true, true, 0.0),
    ];
    for (name, bending, free, friction) in variants {
        let variant = Variant {
            name,
            bending,
            free,
            friction,
        };
        joint::write_joint(&mesh, &joint, pull, folder, &variant)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
