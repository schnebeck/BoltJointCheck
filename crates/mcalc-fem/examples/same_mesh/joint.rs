// MCalc - crates/mcalc-fem/examples/same_mesh/joint.rs
// The joint model as the kernel solves it in two steps.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A variant chooses the friction of the interface, whether the bolts keep
//! their bending stiffness and whether CalculiX takes the kernel's state
//! of the pairs or finds it with gaps of its own. Each load step
//! of the kernel is one problem in total displacements: the base model,
//! the springs of the pairs and, in the second step, the springs of the
//! bolts with the forces that keep them at their preload in the state of
//! the first step. The decks hold exactly these parts.

use std::path::Path;
use std::time::Instant;

use fem_contact::beam::{forces, stiffness};
use fem_contact::kernel::gap;
use fem_contact::kernel::{Base, Contact, Settled};
use fem_contact::{Dof, Limits, Pair};
use mcalc_core::model::Joint;
use mcalc_fem::bolt_entries::split;
use mcalc_fem::contact::{pairs, STIFFNESS};
use mcalc_fem::fem_bolts::{fem_bolts, points, FemBolt};
use mcalc_fem::fem_setup::{build, Hold, Setup};
use mcalc_fem::outcome::ends;
use mcalc_fem::seal::Seals;
use mcalc_fem::steps::{two_steps, Stage, Steps};
use mcalc_fem::watch::Watch;
use mcalc_fem::{BoltMode, Mesh};

use crate::joint_deck::{write_step, StepData};

fn reference(coupling: usize, component: usize) -> Dof {
    Dof::Reference {
        coupling,
        component,
    }
}

/// The forces of the first step: the preload pulls the ends together.
fn tighten(bolts: &[FemBolt]) -> Vec<(Dof, f64)> {
    let mut loads = Vec::new();
    for (index, bolt) in bolts.iter().enumerate() {
        loads.push((reference(2 * index, 1), bolt.preload));
        loads.push((reference(2 * index + 1, 1), -bolt.preload));
    }
    loads
}

/// The forces that the second step adds: those that keep the bolt springs
/// at their preload in the first state, and the working loads.
fn second_loads(
    joint: &Joint,
    bolts: &[FemBolt],
    setup: &Setup,
    pull: Option<f64>,
    first: &Settled,
) -> Result<Vec<(Dof, f64)>, String> {
    let mut loads = Vec::new();
    for (index, bolt) in bolts.iter().enumerate() {
        let (_, axial) = split(&bolt.matrix);
        let held = forces(&axial, &ends(&first.run, index));
        for place in 0..12 {
            loads.push((reference(2 * index + place / 6, place % 6), held[place]));
        }
        if let Some(pull) = pull {
            loads.push((reference(2 * index, 1), -pull));
            loads.push((reference(2 * index + 1, 1), pull));
        }
    }
    if pull.is_some() {
        return Ok(loads);
    }
    let (coupling, point) = setup.load.ok_or("no load face in the model")?;
    for load in &joint.loads {
        let arm = [0, 1, 2].map(|axis| load.point[axis] - point[axis]);
        let force = load.force;
        let turn = [
            arm[1] * force[2] - arm[2] * force[1],
            arm[2] * force[0] - arm[0] * force[2],
            arm[0] * force[1] - arm[1] * force[0],
        ];
        for axis in 0..3 {
            loads.push((reference(coupling, axis), setup.sense * force[axis]));
            let moment = setup.sense * (load.moment[axis] + turn[axis]);
            loads.push((reference(coupling, 3 + axis), moment));
        }
    }
    Ok(loads)
}

/// Stiffness per area that a sliding pair keeps in the plane, read from
/// the first step: there the shear stress of such a pair is this stiffness
/// times its relative displacement.
fn floor(pairs: &[Pair], first: &Settled) -> Option<f64> {
    let mut best: Option<(f64, f64)> = None;
    for (index, pair) in pairs.iter().enumerate() {
        if !first.slips[index] {
            continue;
        }
        let apart = gap(pair, &first.run.moves);
        let length = apart[0].hypot(apart[2]);
        let stress = first.stresses[index][1].hypot(first.stresses[index][2]);
        if length > best.map_or(0.0, |found| found.0) {
            best = Some((length, stress / length));
        }
    }
    best.map(|found| found.1)
}

/// What one comparison of the joint keeps of the kernel's model.
pub struct Variant {
    /// Start of the names of its decks.
    pub name: &'static str,
    /// Whether the bolts keep their bending, shear and torsion.
    pub bending: bool,
    /// Whether CalculiX decides the state of the pairs.
    pub free: bool,
    /// Coefficient of friction of the interface.
    pub friction: f64,
}

/// Solves the joint with the kernel and writes the decks of both steps.
pub fn write_joint(
    mesh: &Mesh,
    joint: &Joint,
    pull: Option<f64>,
    folder: &Path,
    variant: &Variant,
) -> Result<(), String> {
    let named = |finding: mcalc_fem::Finding| format!("{finding:?}");
    let limits = Limits::default();
    let points = points(joint).map_err(named)?;
    let mut bolts = fem_bolts(joint, mesh, &points, BoltMode::Guideline).map_err(named)?;
    for bolt in bolts.iter_mut().filter(|_| !variant.bending) {
        bolt.section.bending = 0.0;
        bolt.section.shear = 0.0;
        bolt.section.torsion = 0.0;
        bolt.matrix = stiffness(&bolt.section);
    }
    let hold = if pull.is_some() {
        Hold::Foot
    } else {
        Hold::Faces
    };
    let setup = build(mesh, joint, &bolts, hold).map_err(named)?;
    let base = Base::new(&setup.model, &limits).map_err(|error| named(error.into()))?;
    let pairs = pairs(mesh, variant.friction);
    let watch = Watch::new(None, limits.seconds);
    let quiet = fem_contact::kernel::Watch::new(None, f64::INFINITY);
    let contact = Contact {
        base: &base,
        pairs: &pairs,
        limits: &limits,
        watch: &quiet,
    };
    let stage = Stage {
        joint,
        bolts: &bolts,
        setup: &setup,
        ends: pull,
        seal: &Seals::default(),
    };
    let started = Instant::now();
    let steps: Steps =
        two_steps(&contact, &watch, &stage, Some(variant.friction)).map_err(named)?;
    let seconds = started.elapsed().as_secs_f64();
    let [first, second] = &steps.settled;
    let sliding = floor(&pairs, first);
    let mut loads = tighten(&bolts);
    let data = |step: usize, loads: &[(Dof, f64)]| StepData {
        model: &setup.model,
        pairs: &pairs,
        bolts: &bolts,
        settled: &steps.settled[step],
        closed: &steps.closed[step],
        before: (step == 1).then_some(first),
        loads: loads.to_vec(),
        sliding,
        normal: STIFFNESS,
        free: variant.free,
        friction: Some(variant.friction),
        seconds,
    };
    let name = variant.name;
    write_step(&data(0, &loads), folder, &format!("{name}-preload"))?;
    loads.extend(second_loads(joint, &bolts, &setup, pull, first)?);
    write_step(&data(1, &loads), folder, &format!("{name}-load"))?;
    println!(
        "{name}-joint: {} nodes, {} pairs, rounds {} + {}, undecided {} + {}, kernel {seconds:.2} s",
        mesh.nodes.len(),
        pairs.len(),
        first.rounds,
        second.rounds,
        first.undecided,
        second.undecided
    );
    Ok(())
}
