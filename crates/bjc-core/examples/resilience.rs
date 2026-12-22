// BoltJointCheck - crates/bjc-core/examples/resilience.rs
// Prints the resiliences, load factors and eccentric values of every fastener type of a project.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: resilience <project file>
//!
//! One line `name = value` per quantity, lengths in mm, resiliences in mm/N;
//! an eccentric type adds its distances, bending body and stress per newton.
//! The lines serve comparisons with other calculations of the same joint.

use std::path::Path;
use std::process::ExitCode;

use bjc_core::calc::single;
use bjc_core::project::Project;

fn main() -> ExitCode {
    let Some(file) = std::env::args().nth(1) else {
        eprintln!("usage: resilience <project file>");
        return ExitCode::FAILURE;
    };
    let project = match Project::load(Path::new(&file)) {
        Ok(project) => project,
        Err(error) => {
            eprintln!("no project {file}: {error:?}");
            return ExitCode::FAILURE;
        }
    };
    let verifications = match single::verify_all(&project.joint) {
        Ok(verifications) => verifications,
        Err(error) => {
            eprintln!("no verification: {error:?}");
            return ExitCode::FAILURE;
        }
    };
    for verification in verifications {
        let resilience = verification.resilience;
        println!("fastener = {}", verification.fastener);
        println!("clamp_length = {:e}", resilience.clamp_length);
        println!("bolt = {:e}", resilience.bolt);
        println!("parts = {:e}", resilience.parts);
        println!("load_factor = {:e}", resilience.load_factor);
        println!("factor_bolt = {:e}", resilience.factor_bolt);
        let Some(eccentric) = verification.eccentric else {
            continue;
        };
        let layout = eccentric.layout;
        println!("offset = {:e}", layout.offset);
        println!("lever = {:e}", layout.lever);
        println!("edge = {:e}", layout.edge);
        println!("width = {:e}", layout.width);
        println!("breadth = {:e}", layout.breadth);
        println!("area = {:e}", layout.area);
        println!("inertia = {:e}", layout.inertia);
        println!("bending_inertia = {:e}", eccentric.body.inertia);
        println!("bending_inertia_net = {:e}", eccentric.body.inertia_net);
        println!("parts_clamping = {:e}", eccentric.parts_clamping);
        println!("parts_loading = {:e}", eccentric.parts_loading);
        println!("stress_per_force = {:e}", eccentric.stress(1.0));
        println!("opening_per_force = {:e}", eccentric.opening.per_axial);
        let demand = &verification.preload.demands[verification.preload.governing];
        println!("axial = {:e}", demand.axial);
        println!("bending_upper = {:e}", eccentric.stress(demand.axial));
        println!("clamp_opening = {:e}", demand.clamp_opening);
        println!("clamp_required = {:e}", demand.clamp_required);
        println!("amplitude = {:e}", verification.checks.amplitude);
        if let Some(limit) = verification.lifting.and_then(|found| found.limit) {
            println!("opening_limit = {limit:e}");
        }
    }
    ExitCode::SUCCESS
}
