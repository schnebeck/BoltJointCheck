// BoltJointCheck - crates/bjc-fem/src/steps.rs
// The two load steps of a joint: preload, then working loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Step 1 pulls the two reference points of every bolt together with the
//! preload and settles the contact; the bolts act in it free only along
//! their axis (see `bolt_entries`). Step 2 adds the whole bolts, which carry
//! the preload in the state of step 1, applies the working loads and
//! settles the contact again, starting from the slip of step 1. A solid
//! bolt takes the preload at the faces of its cut and locks the cut in
//! step 2 (see `solid_cut`).
//!
//! A joint whose lower working load is a share of the upper one, the load
//! ratio of the assembly other than zero, runs a further load step from the
//! state after step 1 with the loads times that ratio. It gives the lower
//! state of the alternating stress, VDI 2230 Blatt 2:2014-12, Eq. (93).

use bjc_core::model::Joint;
use fem_contact::friction::Slide;
use fem_contact::kernel::{Base, Contact, Settled, State};
use fem_contact::Dof;

use crate::bolt_clamp::nearest;
use crate::bolt_entries::preload_entries;
use crate::contact::JointRounds;
use crate::fem_bolts::FemBolt;
use crate::fem_setup::Setup;
use crate::finding::Finding;
use crate::load_step::{Loading, Lower};
use crate::outcome::ends;
use crate::seal::Seals;
use crate::settle_gauge::{wanted, Gauge};
use crate::watch::{Step, Watch};

/// The joint as the load steps see it.
#[derive(Clone, Copy)]
pub struct Stage<'a> {
    pub joint: &'a Joint,
    pub bolts: &'a [FemBolt],
    pub setup: &'a Setup,
    /// Axial force that pulls the ends of every bolt apart in place of the loads.
    pub ends: Option<f64>,
    /// The O-rings of the grooves, see `seal`.
    pub seal: &'a Seals,
}

/// The settled states under preload and under load with their closed
/// pairs, the friction state of the pairs at the end of each step and the
/// node forces of the O-rings in the last round of each step.
#[derive(Debug, Clone)]
pub struct Steps {
    pub settled: [Settled; 2],
    /// The step under the lower working loads; none for a load ratio of
    /// zero, where the lower state is the preload alone.
    pub lower: Option<Lower>,
    pub closed: [Vec<bool>; 2],
    pub slides: [Slide; 2],
    pub seals: [Vec<(usize, f64)>; 2],
}

impl Steps {
    /// The preload and the lower working loads as the two load steps; none
    /// without the step of the lower loads.
    pub fn lower_view(&self) -> Option<Steps> {
        let lower = self.lower.as_ref()?;
        Some(Steps {
            settled: [self.settled[0].clone(), lower.settled.clone()],
            lower: None,
            closed: [self.closed[0].clone(), lower.closed.clone()],
            slides: [self.slides[0].clone(), lower.slide.clone()],
            seals: [self.seals[0].clone(), lower.seal.clone()],
        })
    }
}

fn reference(coupling: usize, component: usize) -> Dof {
    Dof::Reference {
        coupling,
        component,
    }
}

/// Adds the working loads times `scale` to the forces.
pub(crate) fn working_loads(
    base: &Base,
    stage: &Stage,
    scale: f64,
    forces_out: &mut [f64],
) -> Result<(), Finding> {
    let sense = stage.setup.sense;
    if let Some(pull) = stage.ends {
        for index in 0..stage.bolts.len() {
            base.load(forces_out, reference(2 * index, 1), -pull)?;
            base.load(forces_out, reference(2 * index + 1, 1), pull)?;
        }
        return Ok(());
    }
    let Some((coupling, point)) = stage.setup.load else {
        return Err(Finding::Setup);
    };
    for load in &stage.joint.loads {
        let arm = [0, 1, 2].map(|axis| load.point[axis] - point[axis]);
        let force = load.force.map(|part| scale * part);
        let turn = [
            arm[1] * force[2] - arm[2] * force[1],
            arm[2] * force[0] - arm[0] * force[2],
            arm[0] * force[1] - arm[1] * force[0],
        ];
        for axis in 0..3 {
            base.load(forces_out, reference(coupling, axis), sense * force[axis])?;
            let moment = sense * (scale * load.moment[axis] + turn[axis]);
            base.load(forces_out, reference(coupling, 3 + axis), moment)?;
        }
    }
    Ok(())
}

/// Forces of step 1: the preload of every bolt. The O-ring forces follow
/// the motions and join in the contact rounds.
pub(crate) fn tighten(base: &Base, stage: &Stage) -> Result<Vec<f64>, Finding> {
    let mut tighten = vec![0.0; base.numbering.unknowns];
    for (index, bolt) in stage.bolts.iter().enumerate() {
        // A solid bolt takes its preload at the faces of its cut.
        let [foot, head] = bolt
            .solid
            .as_ref()
            .map_or([2 * index, 2 * index + 1], |part| part.couplings);
        base.load(&mut tighten, reference(foot, 1), bolt.preload)?;
        base.load(&mut tighten, reference(head, 1), -bolt.preload)?;
    }
    Ok(tighten)
}

/// The gauge of the load steps before the first step.
fn gauge<'a>(contact: &Contact, stage: &Stage<'a>, friction: Option<f64>) -> Gauge<'a> {
    let faces = contact
        .pairs
        .iter()
        .map(|pair| pair.group + 1)
        .max()
        .unwrap_or(0);
    let nodes = &stage.setup.model.nodes;
    let owner = |pair: &fem_contact::Pair| nearest(stage.bolts, nodes[pair.lower]);
    let owners = match stage.bolts {
        [] => Vec::new(),
        _ => contact.pairs.iter().map(owner).collect(),
    };
    Gauge {
        bolts: stage.bolts,
        owners,
        model: &stage.setup.model,
        faces,
        friction: friction.unwrap_or(stage.joint.assembly.friction_interface),
        before: None,
        sections: None,
        tolerance: wanted(),
    }
}

/// Runs the preload step alone, with sliding as in `two_steps`.
pub fn preload_step(
    contact: &Contact,
    watch: &Watch,
    stage: &Stage,
    friction: Option<f64>,
) -> Result<Settled, Finding> {
    let tighten = tighten(contact.base, stage)?;
    let mut state = State::new(contact.pairs.len(), friction.is_some());
    let gauge = gauge(contact, stage, friction);
    let preloaded = preload_entries(contact.base, stage.bolts)?;
    let mut rounds = JointRounds::new(watch, &gauge, stage.seal, None);
    let settled = contact.settle_with(&mut state, &preloaded, &tighten, &mut rounds);
    settled.map_err(|error| rounds.finding(error))
}

/// Runs both load steps. With a coefficient of friction the closed pairs
/// slide beyond Coulomb's limit; without one they stick. The coefficient
/// of every pair is its own; the one given here reads the sliding shares.
pub fn two_steps(
    contact: &Contact,
    watch: &Watch,
    stage: &Stage,
    friction: Option<f64>,
) -> Result<Steps, Finding> {
    let base = contact.base;
    let tighten = tighten(base, stage)?;
    let mut state = State::new(contact.pairs.len(), friction.is_some());
    let mut gauge = gauge(contact, stage, friction);
    let preloaded = preload_entries(base, stage.bolts)?;
    watch.step(Step::Preload);
    let mut rounds = JointRounds::new(watch, &gauge, stage.seal, None);
    let settled = contact.settle_with(&mut state, &preloaded, &tighten, &mut rounds);
    let first = settled.map_err(|error| rounds.finding(error))?;
    let seal_first = rounds.seal;
    let closed_first = state.closed.clone();
    let slide_first = state.slide.clone();
    let moves = &first.run.moves;
    state.slide.carry(contact.pairs, &state.closed, moves);
    state.rest();

    let count = stage.bolts.len();
    gauge.before = Some((0..count).map(|index| ends(&first.run, index)).collect());
    gauge.sections = Some(gauge.solid_start(&first.run)?);
    let ratio = stage.joint.assembly.load_ratio;
    let lower_state = (ratio != 0.0 && stage.ends.is_none()).then(|| state.clone());
    watch.step(Step::Load);
    let loading = Loading {
        contact,
        watch,
        stage,
        gauge: &gauge,
        first: &first,
    };
    let (second, seal_second) = loading.settle(&mut state, 1.0)?;
    let lower = match lower_state {
        Some(mut lower_state) => Some(loading.lower(&mut lower_state, ratio)?),
        None => None,
    };
    Ok(Steps {
        settled: [first, second],
        lower,
        closed: [closed_first, state.closed],
        slides: [slide_first, state.slide],
        seals: [seal_first, seal_second],
    })
}
