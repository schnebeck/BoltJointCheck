// BoltJointCheck - crates/bjc-fem/src/analysis.rs
// The calculation of a joint: mesh, model, load steps and result.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The interface follows Coulomb's law with the friction of the joint. If
//! the sliding state does not settle within the rounds, the calculation
//! runs again with a sticking interface and says so in its result; a state
//! that has not settled is never a result.

use bjc_core::model::Joint;
use fem_contact::kernel::{places, Base, Contact};
use fem_contact::Limits;

use crate::balance::{balance, Cut};
use crate::bolt_clamp::bolt_clamps;
use crate::bolt_entries::beam_entries;
use crate::contact::pairs;
use crate::fem_bolts::{fem_bolts, points, BoltMode};
use crate::fem_setup::{build, Hold};
use crate::finding::Finding;
use crate::free_parts::{free_run, Free};
use crate::mesh::Mesh;
use crate::outcome::{bolt_results, interface_results, type_results};
use crate::result::{Analysis, Sizes};
use crate::run_parts::{on_pool, settled_steps};
use crate::solid_section::solid_results;
use crate::step_results::{lower_loads, wedges};
use crate::steps::Stage;
use crate::thread_span::{thread_span, Span};
use crate::watch::{Step, Stop, Watch};

/// How the closed parts of the interface take shear.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Friction {
    /// Coulomb's law with the interface friction of the joint.
    #[default]
    Joint,
    /// Coulomb's law with the given coefficient.
    Given(f64),
    /// Closed pairs stick.
    Sticking,
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub mode: BoltMode,
    /// Axial force that pulls the two ends of every bolt apart. With a
    /// value the loads, the held face and the load face of the joint are
    /// left out and the foot of the first bolt is held.
    pub ends: Option<f64>,
    pub limits: Limits,
    pub friction: Friction,
    /// Signal that ends the calculation at its next round.
    pub stop: Option<Stop>,
    /// Factor on the stiffness of the springs that tie solid bolts to the
    /// plates; without a value 1.
    pub solid_tie: Option<f64>,
    /// Mesh of the bodies built beforehand, for comparisons of meshers;
    /// without one the free tetrahedral mesher meshes the bodies.
    pub mesh: Option<Mesh>,
}

/// Calculates the joint with its settings for the finite element model.
/// The work runs on the thread pool of the kernel.
pub fn analyse(joint: &Joint, options: &Options) -> Result<Analysis, Finding> {
    on_pool(|| analyse_on_pool(joint, options))
}

fn analyse_on_pool(joint: &Joint, options: &Options) -> Result<Analysis, Finding> {
    let watch = Watch::new(options.stop.clone(), options.limits.seconds);
    watch.step(Step::Mesh);
    let (mut mesh, refined) = crate::mesh_refine::body(joint, options.mesh.as_ref())?;
    let mesh_seconds = watch.seconds();
    watch.check()?;
    watch.step(Step::Assemble);
    let points = points(joint)?;
    crate::chamfers::trim(joint, &mut mesh)?;
    let washers = crate::washers::append(joint, &mut mesh)?;
    let solids = match options.mode {
        BoltMode::Solid => crate::solid_bolts::append(joint, &mut mesh)?,
        _ => Vec::new(),
    };
    let mut bolts = fem_bolts(joint, &mesh, &points, options.mode)?;
    for (bolt, part) in bolts.iter_mut().zip(solids) {
        bolt.solid = Some(Box::new(part));
    }
    let hold = if options.ends.is_some() {
        Hold::Foot
    } else {
        Hold::Faces
    };
    let mut setup = build(&mesh, joint, &bolts, hold)?;
    crate::washers::materials(&mut setup.model, &washers);
    crate::solid_couple::couple(&mut setup.model, &mut bolts);
    let mut base = Base::new(&setup.model, &options.limits)?;
    let scale = options.solid_tie.unwrap_or(1.0);
    let bearings = crate::solid_couple::tie(&mut base, &mesh, joint, &bolts, scale)?;
    watch.check()?;
    let given = joint.assembly.friction_interface;
    let friction = match options.friction {
        Friction::Joint => Some(given),
        Friction::Given(value) => Some(value),
        Friction::Sticking => None,
    };
    let mut pairs = pairs(&mesh, friction.unwrap_or(given));
    pairs.extend(bearings);
    pairs.extend(crate::washers::pairs(&mesh, &washers));
    let cone_start = pairs.len();
    pairs.extend(setup.cone_pairs.iter().map(|(_, pair)| *pair));
    let mut spots = places(&base, &pairs)?;
    spots.extend(beam_entries(&base, &bolts)?);
    base.prepare(&spots)?;
    drop(spots);
    let assemble_seconds = watch.seconds() - mesh_seconds;
    crate::trace::line(|| {
        format!("mesh {mesh_seconds:.3} s, numbering, assembly and pattern {assemble_seconds:.3} s")
    });
    watch.check()?;
    // The joint watches the rounds itself (see `contact::JointRounds`).
    let quiet = fem_contact::kernel::Watch::new(None, f64::INFINITY);
    let contact = Contact {
        base: &base,
        pairs: &pairs,
        limits: &options.limits,
        watch: &quiet,
    };
    let seal = crate::seal::Seals::build(&mesh, joint)?;
    let stage = Stage {
        joint,
        bolts: &bolts,
        setup: &setup,
        ends: options.ends,
        seal: &seal,
    };
    let (steps, sliding) = settled_steps(&contact, &watch, &stage, friction)?;
    let [first, second] = &steps.settled;
    // The plate resilience comes from free plates (see `free_parts`); a
    // joint pulled at its bolt ends is free already.
    let solid = bolts.iter().any(|bolt| bolt.solid.is_some());
    let free = if solid || options.ends.is_some() {
        None
    } else {
        let free = Free {
            joint,
            mesh: &mesh,
            bolts: &bolts,
            washers: &washers,
            limits: &options.limits,
            friction,
        };
        watch.step(Step::Plates);
        Some(free_run(&free, &watch)?)
    };
    watch.step(Step::Span);
    let span = thread_span(&Span {
        contact: &contact,
        stage: &stage,
        steps: &steps,
        model: &setup.model,
        watch: &watch,
        mesh: &mesh,
        points: &points,
        mode: options.mode,
    })?;

    let bodies: Vec<[usize; 2]> = mesh
        .interfaces
        .iter()
        .map(|interface| [interface.lower, interface.upper])
        .collect();
    let clamps = bolt_clamps(&mesh.nodes, &bolts, &pairs, &steps, bodies.len());
    let mut bolt_values = bolt_results(&bolts, &first.run, &second.run, &clamps);
    let mut types = type_results(joint, &points, &bolts, free.as_ref().unwrap_or(&first.run));
    let lower = lower_loads(&setup.model, &bolts, &steps, &types)?;
    let wedges = wedges(
        &pairs[cone_start..],
        &setup.cone_pairs,
        &first.stresses[cone_start..],
        bolts.len(),
    );
    let (before, after) = (&first.run, &second.run);
    solid_results(
        &setup.model,
        &bolts,
        before,
        after,
        &mut bolt_values,
        &mut types,
    )?;
    crate::slip_safety::fill(joint, &mut bolt_values, &clamps);
    let seals = crate::seal_result::seal_results(joint, &seal, &steps);
    let cut = Cut {
        joint,
        model: &setup.model,
        bolts: &bolts,
        pairs: &pairs,
        steps: &steps,
        seals: &seals,
    };
    let balance = match options.ends {
        Some(_) => None,
        None => balance(&cut, &bodies)?,
    };
    Ok(Analysis {
        mode: options.mode,
        sliding,
        friction: friction.unwrap_or(given),
        bolts: bolt_values,
        interfaces: interface_results(&bodies, &pairs, &steps, friction.unwrap_or(given)),
        types,
        rings: mesh.report.cut.clone(),
        sizes: Sizes {
            nodes: mesh.report.nodes,
            elements: mesh.report.elements,
            unknowns: base.numbering.unknowns,
            entries: base.entries.len(),
            pairs: pairs.len(),
            rounds: [first.rounds, second.rounds],
            undecided: [first.undecided, second.undecided],
            steady: [first.early, second.early],
            steady_tolerance: crate::settle_gauge::wanted().unwrap_or(0.0),
            mesh_seconds,
            assemble_seconds,
            factor_seconds: first.factor_seconds + second.factor_seconds,
            total_seconds: watch.seconds(),
            threads: rayon::current_num_threads(),
            coarsened: mesh.report.coarsened,
            above: mesh.report.above,
            welded: mesh.report.welded,
            pairs_per_bolt: crate::pair_count::at_bolts(&mesh.nodes, &bolts, &pairs, bodies.len()),
            refined,
        },
        span,
        lower,
        wedges,
        balance,
        seals,
        surface: crate::surface::surface(&setup, (&mesh, &washers, &bolts), (&steps, &pairs)),
    })
}
