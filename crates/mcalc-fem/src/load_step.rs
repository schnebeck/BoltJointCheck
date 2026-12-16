// MCalc - crates/mcalc-fem/src/load_step.rs
// A load step from the state after the preload, and the step for slipping.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every load step starts from the settled state after the preload: the
//! working loads, the lower working loads of a load ratio above zero, and
//! the working loads times the required safety against slipping S_G,erf.
//!
//! VDI 2230 Blatt 2:2014-12, 7.4, R12, names among the ways to show the
//! safety against slipping with a model the working load raised by a
//! safety factor. The step with the loads times S_G,erf runs where the
//! loads hold a transverse force or a torque about the bolt axis and
//! S_G,erf exceeds one. A step that does not settle leaves the main result
//! as it is and is only marked.

use fem_contact::friction::Slide;
use fem_contact::kernel::{Contact, Settled, State};

use crate::bolt_entries::beams;
use crate::contact::JointRounds;
use crate::finding::Finding;
use crate::settle_gauge::Gauge;
use crate::steps::{tighten, working_loads, Stage};
use crate::watch::Watch;

/// The step under the loads times S_G,erf.
#[derive(Debug, Clone)]
pub enum Raised {
    /// The settled state and the closed pairs at its end.
    Settled {
        scale: f64,
        settled: Settled,
        closed: Vec<bool>,
    },
    /// The contact did not settle under the raised loads.
    Unsettled { scale: f64 },
}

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

/// S_G,erf where the step with raised loads runs; none otherwise.
pub fn raised_scale(stage: &Stage) -> Option<f64> {
    let joint = stage.joint;
    let required = joint.assembly.slip_required;
    let transverse = joint
        .loads
        .iter()
        .any(|load| load.force[0] != 0.0 || load.force[2] != 0.0 || load.moment[1] != 0.0);
    (stage.ends.is_none() && transverse && required > 1.0).then_some(required)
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

    /// The step under the loads times `scale`; a contact that does not
    /// settle is marked, other findings end the calculation.
    pub fn raised(&self, state: &mut State, scale: f64) -> Result<Raised, Finding> {
        match self.settle(state, scale) {
            Ok((settled, _)) => Ok(Raised::Settled {
                scale,
                settled,
                closed: state.closed.clone(),
            }),
            Err(Finding::Contact { .. }) => Ok(Raised::Unsettled { scale }),
            Err(other) => Err(other),
        }
    }
}
