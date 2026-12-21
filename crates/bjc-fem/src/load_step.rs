// BoltJointCheck - crates/bjc-fem/src/load_step.rs
// A load step from the state after the preload.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every load step starts from the settled state after the preload: the
//! working loads and the lower working loads of a load ratio other than zero.

use fem_contact::friction::Slide;
use fem_contact::kernel::{Contact, Settled, State};

use crate::bolt_entries::beams;
use crate::contact::JointRounds;
use crate::finding::Finding;
use crate::settle_gauge::Gauge;
use crate::steps::{tighten, working_loads, Stage};
use crate::watch::Watch;

/// The step under the lower working loads with the contact state at its
/// end and the O-ring forces of its last round.
#[derive(Debug, Clone)]
pub struct Lower {
    /// The load ratio, the factor on the loads.
    pub ratio: f64,
    pub settled: Settled,
    pub closed: Vec<bool>,
    pub slide: Slide,
    pub seal: Vec<(usize, f64)>,
}

/// A load step from the state after the preload.
pub(crate) struct Loading<'a> {
    pub contact: &'a Contact<'a>,
    pub watch: &'a Watch,
    pub stage: &'a Stage<'a>,
    pub gauge: &'a Gauge<'a>,
    pub first: &'a Settled,
}

impl Loading<'_> {
    /// Settles the contact under the working loads times `scale`, starting
    /// from `state`; returns the settled state and the O-ring forces.
    pub fn settle(
        &self,
        state: &mut State,
        scale: f64,
    ) -> Result<(Settled, Vec<(usize, f64)>), Finding> {
        let base = self.contact.base;
        let mut loaded = tighten(base, self.stage)?;
        let entries = beams(base, self.stage.bolts, &self.first.run, &mut loaded)?;
        working_loads(base, self.stage, scale, &mut loaded)?;
        let start = Some(self.first.run.moves.as_slice());
        let mut rounds = JointRounds::new(self.watch, self.gauge, self.stage.seal, start);
        let settled = self
            .contact
            .settle_with(state, &entries, &loaded, &mut rounds);
        let found = settled.map_err(|error| rounds.finding(error))?;
        Ok((found, rounds.seal))
    }

    /// The step under the loads times the load ratio `ratio`.
    pub fn lower(&self, state: &mut State, ratio: f64) -> Result<Lower, Finding> {
        let (settled, seal) = self.settle(state, ratio)?;
        Ok(Lower {
            ratio,
            settled,
            closed: state.closed.clone(),
            slide: state.slide.clone(),
            seal,
        })
    }
}
