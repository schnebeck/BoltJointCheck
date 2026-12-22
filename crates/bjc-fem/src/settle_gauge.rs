// BoltJointCheck - crates/bjc-fem/src/settle_gauge.rs
// Steady results as the end of the contact rounds of a load step.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rounds of a load step end when no pair changes its state. They also
//! end when the results the report shows have become steady while pairs at
//! the edge of the closed area still change: between two rounds the section
//! forces and moments of every bolt, the clamp force of every interface at
//! every bolt and the clamp force, open share and sliding share of every
//! interface change by less than the tolerance, and
//! the number of changing pairs does not grow. The result is then the
//! equilibrium of the last round with the states that round used.
//!
//! A force or moment counts as steady when its change stays below the
//! tolerance times the largest value of its kind, and at least below a
//! floor of 1 N or 1 N*mm at a tolerance of 1 %, in proportion to the
//! tolerance. Under preload the
//! bolt values are the forces the beam would carry for the motion of its
//! ends, whose size is not a result; there only the floor applies. A share
//! is steady when it changes by less than the tolerance.
//!
//! A solid bolt has no beam. Under the working loads its values are the
//! values the report shows (see `solid_section`): the changes from the
//! preload of the forces and moments in the middle section, with F_SA and
//! M_Sb, and the largest change of the bending moment over the sections of
//! the clamp length, M_SA. Under preload it adds no values.

use fem_contact::beam::forces;
use fem_contact::kernel::Run;
use fem_contact::Model;
use fem_contact::Pair;

use crate::fem_bolts::FemBolt;
use crate::finding::Finding;
use crate::outcome::{ends, interface_state};
use crate::solid_bolts::SolidPart;
use crate::solid_section::section;

/// Relative tolerance of steady results.
pub const TOLERANCE: f64 = 1e-2;
/// Change in N or N*mm per unit of tolerance that counts as none.
const FLOOR: f64 = 100.0;
const FORCE: usize = 0;
const MOMENT: usize = 1;
const CLAMP: usize = 2;
const SHARE: usize = 3;
const BOLT_CLAMP: usize = 4;
const KINDS: usize = 5;

/// The tolerance of steady results: `BJC_FEM_SETTLE` gives another value,
/// `off` ends the rounds only when no pair changes.
pub fn wanted() -> Option<f64> {
    match std::env::var("BJC_FEM_SETTLE") {
        Ok(text) if text.trim() == "off" => None,
        Ok(text) => text.trim().parse().ok().filter(|value: &f64| *value > 0.0),
        Err(_) => Some(TOLERANCE),
    }
}

/// What the results of a round are read with.
#[derive(Debug, Clone)]
pub struct Gauge<'a> {
    pub bolts: &'a [FemBolt],
    pub model: &'a Model,
    pub faces: usize,
    /// The bolt that every pair belongs to, see `bolt_clamp`.
    pub owners: Vec<usize>,
    pub friction: f64,
    /// Motions of the bolt ends at the end of the preload step, in the load step.
    pub before: Option<Vec<[f64; 12]>>,
    /// Section values of every solid bolt at the end of the preload step,
    /// in the load step; empty for a bolt without a solid.
    pub sections: Option<Vec<Vec<[f64; 6]>>>,
    pub tolerance: Option<f64>,
}

/// The values of one round with their kinds.
pub type Reading = Vec<(usize, f64)>;

/// Section forces and moments of the solid in the sections of the clamp
/// length, from just above its start up to the head bearing, for the
/// displacements `moves`.
fn solid_sections(
    model: &Model,
    part: &SolidPart,
    moves: &[[f64; 3]],
) -> Result<Vec<[f64; 6]>, Finding> {
    let [base, _, _, _, head] = part.marks;
    (base + 1..=head)
        .map(|level| section(model, part, moves, level))
        .collect()
}

/// Changes of the middle section and the largest change of the bending
/// moment of a solid between the sections `before` and `now`.
fn solid_values(part: &SolidPart, before: &[[f64; 6]], now: &[[f64; 6]], values: &mut Reading) {
    let change =
        |at: usize| -> [f64; 6] { std::array::from_fn(|place| now[at][place] - before[at][place]) };
    let middle = change(part.marks[2] - part.marks[0] - 1);
    for (place, value) in middle.iter().enumerate() {
        let kind = if place < 3 { FORCE } else { MOMENT };
        values.push((kind, *value));
    }
    let bending = |at: usize| {
        let moved = change(at);
        moved[3].hypot(moved[5])
    };
    let largest = (0..now.len()).map(bending).fold(0.0, f64::max);
    values.push((MOMENT, largest));
}

impl Gauge<'_> {
    /// Section values of every solid bolt in the state `run`; none for a
    /// bolt without a solid.
    pub fn solid_start(&self, run: &Run) -> Result<Vec<Vec<[f64; 6]>>, Finding> {
        let start = |bolt: &FemBolt| match bolt.solid.as_ref() {
            Some(part) => solid_sections(self.model, part, &run.moves),
            None => Ok(Vec::new()),
        };
        self.bolts.iter().map(start).collect()
    }

    /// Section forces and moments of every bolt, then clamp force, open
    /// share and sliding share of every interface.
    pub fn read(
        &self,
        run: &Run,
        pairs: &[Pair],
        closed: &[bool],
        stresses: &[[f64; 3]],
        slips: &[bool],
    ) -> Result<Reading, Finding> {
        let mut values = Vec::new();
        for (index, bolt) in self.bolts.iter().enumerate() {
            if let Some(part) = bolt.solid.as_ref() {
                let Some(before) = self.sections.as_ref().map(|all| &all[index]) else {
                    continue;
                };
                let now = solid_sections(self.model, part, &run.moves)?;
                solid_values(part, before, &now, &mut values);
                continue;
            }
            let mut motion = ends(run, index);
            if let Some(before) = &self.before {
                for place in 0..12 {
                    motion[place] -= before[index][place];
                }
            }
            let raised = forces(&bolt.matrix, &motion);
            for place in [6, 7, 8] {
                values.push((FORCE, raised[place]));
            }
            for place in [3, 5, 9, 11] {
                values.push((MOMENT, raised[place]));
            }
        }
        for face in 0..self.faces {
            let state = interface_state(pairs, closed, stresses, slips, self.friction, face);
            values.push((CLAMP, state[0]));
            values.push((SHARE, state[1]));
            values.push((SHARE, state[2]));
        }
        let mut clamps = vec![0.0; self.bolts.len() * self.faces];
        for (index, pair) in pairs.iter().enumerate() {
            if closed[index] && pair.group < self.faces && !self.bolts.is_empty() {
                let place = self.owners[index] * self.faces + pair.group;
                clamps[place] += stresses[index][0] * pair.area;
            }
        }
        values.extend(clamps.into_iter().map(|clamp| (BOLT_CLAMP, clamp)));
        Ok(values)
    }

    /// Largest change of every kind between two readings and its limit.
    pub fn changes(&self, last: &Reading, now: &Reading, tolerance: f64) -> [[f64; 2]; KINDS] {
        let mut scale = [0.0_f64; KINDS];
        let mut change = [0.0_f64; KINDS];
        for ((kind, before), (_, after)) in last.iter().zip(now) {
            scale[*kind] = scale[*kind].max(after.abs());
            change[*kind] = change[*kind].max((after - before).abs());
        }
        if self.before.is_none() {
            scale[FORCE] = 0.0;
            scale[MOMENT] = 0.0;
        }
        let floor = FLOOR * tolerance;
        std::array::from_fn(|kind| {
            let limit = if kind == SHARE {
                tolerance
            } else {
                (tolerance * scale[kind]).max(floor)
            };
            [change[kind], limit]
        })
    }

    /// Largest change of the results from `last` to `now` and the
    /// tolerance, both in percent, for the progress of a round.
    pub fn progress(&self, last: Option<&Reading>, now: &Reading) -> (Option<f64>, Option<f64>) {
        let Some(tolerance) = self.tolerance else {
            return (None, None);
        };
        let change = last.map(|last| self.percent_change(last, now, tolerance));
        (change, Some(100.0 * tolerance))
    }

    /// Largest change of the results from `last` to `now` in percent: each
    /// kind's change against its limit, scaled to the tolerance.
    fn percent_change(&self, last: &Reading, now: &Reading, tolerance: f64) -> f64 {
        let ratio = |[change, limit]: &[f64; 2]| {
            if *limit > 0.0 {
                change / limit
            } else {
                0.0
            }
        };
        let changes = self.changes(last, now, tolerance);
        let worst = changes.iter().map(ratio).fold(0.0_f64, f64::max);
        100.0 * tolerance * worst
    }

    /// Whether the results stay within the tolerance from `last` to `now`.
    pub fn steady(&self, last: &Reading, now: &Reading) -> bool {
        let Some(tolerance) = self.tolerance else {
            return false;
        };
        let changes = self.changes(last, now, tolerance);
        changes.iter().all(|[change, limit]| change <= limit)
    }
}
