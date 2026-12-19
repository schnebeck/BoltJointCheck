// BoltJointCheck - crates/bjc-fem/src/contact.rs
// Contact in the interfaces: pairs along the bolt axis and what the joint adds to their rounds.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The kernel (`fem-contact`) holds a closed pair by three springs, one
//! along its normal and two in its plane that follow Coulomb's law, and
//! settles the state of the pairs in rounds. Every pair of a joint has the
//! bolt axis y as its normal and the interface it lies in as its group. The
//! joint takes part in the rounds of every load step: the O-ring forces of
//! the grooves (see `seal`) follow the motions of the round before and must
//! be steady before a step ends, and a step also ends when the results read
//! by the gauge have become steady while pairs at the edge of the closed
//! area still change (see `settle_gauge`).

use fem_contact::kernel::{Base, Round, Rounds, Verdict};
use fem_contact::{Blend, Error, Pair, DEFAULT_STIFFNESS};

use crate::finding::Finding;
use crate::seal::Seals;
use crate::settle_gauge::{Gauge, Reading, TOLERANCE as TOLERANCE_STEADY};
use crate::watch::Watch;

pub use crate::pair_areas::pairs;

/// Contact stiffness in N/mm^3, normal and in the plane.
pub const STIFFNESS: f64 = DEFAULT_STIFFNESS;

/// Frame of a pair whose normal is y: tangent x, normal y, tangent z.
const FRAME: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// A pair of the interface `interface` with the coefficient of friction
/// `friction`; a pair with a blend has a point of a face in place of one
/// node.
pub fn joint_pair(
    [lower, upper]: [usize; 2],
    area: f64,
    interface: usize,
    friction: f64,
    blend: Option<Blend>,
) -> Pair {
    Pair {
        lower,
        upper,
        frame: FRAME,
        area,
        stiffness: STIFFNESS,
        friction,
        blend,
        group: interface,
    }
}

/// What the joint adds to the rounds of one load step.
pub struct JointRounds<'a> {
    watch: &'a Watch,
    gauge: &'a Gauge<'a>,
    seals: &'a Seals,
    /// Node forces of the O-rings in the coming round; once the step has
    /// ended, those of its last round.
    pub seal: Vec<(usize, f64)>,
    last: Option<(Reading, usize)>,
    fault: Option<Finding>,
}

impl<'a> JointRounds<'a> {
    /// The part of the joint in a step whose O-ring forces start from the
    /// motions `start`; without motions the gap is the groove depth.
    pub fn new(
        watch: &'a Watch,
        gauge: &'a Gauge<'a>,
        seals: &'a Seals,
        start: Option<&[[f64; 3]]>,
    ) -> JointRounds<'a> {
        JointRounds {
            watch,
            gauge,
            seals,
            seal: seals.forces(start),
            last: None,
            fault: None,
        }
    }

    /// Keeps the finding of the joint; the kernel ends the rounds.
    fn keep(&mut self, finding: Finding) -> Error {
        self.fault = Some(finding);
        Error::Stopped
    }

    /// The finding that ended the rounds with `error`.
    pub fn finding(&mut self, error: Error) -> Finding {
        self.fault.take().unwrap_or(Finding::from(error))
    }
}

impl Rounds for JointRounds<'_> {
    fn forces(&mut self, base: &Base, forces: &mut [f64]) -> Result<(), Error> {
        if let Err(finding) = self.watch.check() {
            return Err(self.keep(finding));
        }
        Seals::apply(base, &self.seal, forces)
    }

    fn judge(&mut self, round: &Round) -> Result<Verdict, Error> {
        let gauge = self.gauge;
        let read = gauge.read(
            round.run,
            round.pairs,
            round.closed,
            round.stresses,
            round.slips,
        );
        let reading = match read {
            Ok(reading) => reading,
            Err(finding) => return Err(self.keep(finding)),
        };
        let changed = round.changed;
        let last = self.last.as_ref();
        let steady =
            last.is_some_and(|(values, count)| changed <= *count && gauge.steady(values, &reading));
        crate::trace::line(|| {
            let tolerance = gauge.tolerance.unwrap_or(TOLERANCE_STEADY);
            let changes = last.map(|(values, _)| gauge.changes(values, &reading, tolerance));
            let (number, apart) = (round.number, round.apart);
            format!("round {number}: {changed} pairs changed, shear apart {apart:.3e}, results {changes:?}")
        });
        let (change, percent) = gauge.progress(last.map(|(values, _)| values), &reading);
        self.watch.round(round.number, changed, change, percent);
        let renewed = self.seals.forces(Some(round.run.moves.as_slice()));
        let ring = Seals::steady(&self.seal, &renewed);
        if (round.settled || steady) && ring {
            return Ok(Verdict::End);
        }
        self.seal = renewed;
        self.last = Some((reading, changed));
        Ok(Verdict::Continue)
    }
}
