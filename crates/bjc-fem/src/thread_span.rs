// BoltJointCheck - crates/bjc-fem/src/thread_span.rs
// The bolt loads once more with the stress diameter in the free thread.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 takes the free loaded thread with the core diameter d_3; the
//! stress diameter d_S is the next candidate. The second solve gives F_SA
//! and M_SA of every bolt with d_S and keeps the contact state of the main
//! run: the closed pairs and their friction state at the end of each step.
//! A chain of Blatt 1 changes only its beam matrices, which act in both
//! steps, under preload without their axial part (see `bolt_entries`).
//! A solid bolt changes the radius of its free thread, which acts in both
//! steps: the difference of the element stiffness of the bolts with both
//! radii joins each solve. Pairs that would change their state under the
//! loads of the second solve, where they keep it under the main run, are
//! counted. With a load ratio other than zero a third solve takes the lower
//! working loads with the contact state of the lower step of the main run.

use std::time::Instant;

use bjc_core::calc::single::point::Point;
use bjc_core::data::thread::lookup;
use bjc_core::fem_solid::ThreadDiameter;
use fem_contact::friction::Slide;
use fem_contact::kernel::{gap, springs, Contact, Run, HOLD};
use fem_contact::{Model, Pair};
use serde::{Deserialize, Serialize};

use crate::bolt_entries::{beams, preload_entries};
use crate::fem_bolts::{stiffnesses, BoltMode, FemBolt};
use crate::finding::Finding;
use crate::mesh::Mesh;
use crate::outcome::bolt_results;
use crate::seal::Seals;
use crate::solid_span::solid_variant;
use crate::steps::{tighten, working_loads, Stage, Steps};
use crate::watch::Watch;

/// F_SA and M_SA of every bolt with d_S in the free thread.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ThreadSpan {
    pub added: Vec<f64>,
    pub bending: Vec<f64>,
    /// F_SA and M_SA of every bolt under the lower working loads; none for
    /// a load ratio of zero.
    pub lower: Option<[Vec<f64>; 2]>,
    /// Pairs that would change their state under the second solve.
    pub changed: usize,
    pub seconds: f64,
}

/// What the second solve starts from.
pub struct Span<'a> {
    pub contact: &'a Contact<'a>,
    pub stage: &'a Stage<'a>,
    pub steps: &'a Steps,
    pub model: &'a Model,
    /// Watch of the calculation.
    pub watch: &'a Watch,
    pub mesh: &'a Mesh,
    pub points: &'a [Option<Point>],
    pub mode: BoltMode,
}

/// The state every pair wants after `run`, as the rounds of a step decide it.
fn wanted(pairs: &[Pair], closed: &[bool], run: &Run) -> Vec<bool> {
    let gaps: Vec<f64> = pairs.iter().map(|pair| gap(pair, &run.moves)[1]).collect();
    let reach = gaps.iter().fold(0.0_f64, |most, gap| most.max(gap.abs()));
    let hold = HOLD * reach;
    let want = |(gap, closed): (&f64, &bool)| if *closed { *gap < hold } else { *gap < -hold };
    gaps.iter().zip(closed).map(want).collect()
}

fn changed(pairs: &[Pair], closed: &[bool], main: &Run, variant: &Run) -> usize {
    let before = wanted(pairs, closed, main);
    let after = wanted(pairs, closed, variant);
    before.iter().zip(&after).filter(|(a, b)| a != b).count()
}

/// The beams of the chain with d_S in the free thread.
fn chain_variant(span: &Span) -> Result<Vec<FemBolt>, Finding> {
    let joint = span.stage.joint;
    let mut bolts = span.stage.bolts.to_vec();
    for bolt in &mut bolts {
        let fastener = &joint.fasteners[bolt.fastener];
        let missing = Finding::Fastener {
            fastener: bolt.fastener,
        };
        let thread = lookup(fastener.diameter, fastener.pitch).ok_or(missing.clone())?;
        let known = span.points.get(bolt.fastener).and_then(Option::as_ref);
        let mut point = known.ok_or(missing)?.clone();
        point.resilience.pieces = point.resilience.pieces.with_stress_thread(&thread);
        let length = bolt.head[1] - bolt.foot[1];
        let tapped = !joint.assembly.has_nut();
        bolt.matrix = stiffnesses(&point, length, BoltMode::Guideline, tapped).1;
    }
    Ok(bolts)
}

/// F_SA and M_SA with d_S in the free thread; none for a bolt model whose
/// free thread does not have d_3.
pub fn thread_span(span: &Span) -> Result<Option<ThreadSpan>, Finding> {
    let started = Instant::now();
    let joint = span.stage.joint;
    let (bolts, extra, nodes) = match span.mode {
        BoltMode::Guideline => (chain_variant(span)?, Vec::new(), None),
        BoltMode::Solid if joint.fem.solid.thread == ThreadDiameter::Core => {
            let Some((extra, nodes)) = solid_variant(span)? else {
                return Ok(None);
            };
            (span.stage.bolts.to_vec(), extra, Some(nodes))
        }
        _ => return Ok(None),
    };
    let Contact {
        base,
        pairs,
        limits,
        ..
    } = *span.contact;
    let steps = span.steps;
    let mut forces = tighten(base, span.stage)?;
    Seals::apply(base, &steps.seals[0], &mut forces)?;
    let mut added = extra.clone();
    added.extend(preload_entries(base, &bolts)?);
    added.extend(springs(
        base,
        pairs,
        &steps.closed[0],
        &steps.slides[0],
        &mut forces,
    )?);
    let first = base.run(&added, &forces, limits)?;
    span.watch.check()?;
    let stage = Stage {
        bolts: &bolts,
        ..*span.stage
    };
    // A step from the state under preload with the loads times `scale`
    // and the contact state at the end of the step of the main run.
    let step = |scale: f64, closed: &[bool], slide: &Slide, seal: &[(usize, f64)]| {
        let mut loaded = tighten(base, &stage)?;
        Seals::apply(base, seal, &mut loaded)?;
        let mut added = extra.clone();
        added.extend(beams(base, &bolts, &first, &mut loaded)?);
        working_loads(base, &stage, scale, &mut loaded)?;
        added.extend(springs(base, pairs, closed, slide, &mut loaded)?);
        Ok::<Run, Finding>(base.run(&added, &loaded, limits)?)
    };
    // F_SA and M_SA of every bolt after the step `run`.
    let values = |run: &Run| -> Result<[Vec<f64>; 2], Finding> {
        let mut values = bolt_results(&bolts, &first, run, &[]);
        if let Some(nodes) = &nodes {
            let model = Model {
                nodes: nodes.clone(),
                ..span.model.clone()
            };
            crate::solid_section::solid_results(&model, &bolts, &first, run, &mut values, &mut [])?;
        }
        let added = values.iter().map(|value| value.added).collect();
        Ok([added, values.iter().map(|value| value.bending).collect()])
    };
    let second = step(1.0, &steps.closed[1], &steps.slides[1], &steps.seals[1])?;
    let [main_first, main_second] = [&steps.settled[0].run, &steps.settled[1].run];
    let changed = changed(pairs, &steps.closed[0], main_first, &first)
        + changed(pairs, &steps.closed[1], main_second, &second);
    let [added, bending] = values(&second)?;
    let lower = match &steps.lower {
        Some(lower) => {
            span.watch.check()?;
            let run = step(lower.ratio, &lower.closed, &lower.slide, &lower.seal)?;
            Some(values(&run)?)
        }
        None => None,
    };
    let seconds = started.elapsed().as_secs_f64();
    crate::trace::line(|| format!("thread span: {changed} pairs would change, {seconds:.3} s"));
    for (index, bolt) in bolts.iter().enumerate() {
        let (name, force, moment) = (&bolt.name, added[index], bending[index]);
        crate::trace::line(|| {
            format!("thread span {name}: F_SA {force:.1} N, M_SA {moment:.1} N mm")
        });
    }
    Ok(Some(ThreadSpan {
        added,
        bending,
        lower,
        changed,
        seconds,
    }))
}
