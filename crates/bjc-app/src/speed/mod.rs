// BoltJointCheck - crates/bjc-app/src/speed/mod.rs
// Speed test: one sample calculated with each setting of the solver.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The test calculates the flange sample with the solid bolt and the fine
//! mesh once per setting and round. Each run is a process of its own: the
//! thread count of the solver is fixed once per process, and a failing
//! driver of a graphics card ends only that run. The report lists the
//! machine, the search for a card, the times and the deviation of the bolt
//! forces from the run on the processor in double precision.

#[cfg(test)]
mod checks;
pub mod child;
pub mod headless;
pub mod report;
pub mod runner;
pub mod system;
pub mod test;
pub mod text;

/// One setting of the solver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    /// A graphics card takes the large blocks.
    pub card: bool,
    /// The processor computes large blocks in single precision.
    pub single: bool,
    /// Threads of the solver.
    pub threads: usize,
    /// The large model: the same joint with a finer mesh far from the bolts.
    pub large: bool,
}

/// Mesh grade of the large model for `BJC_FEM_TET_GRADE`: finer far from
/// the bolts, about 730 000 unknowns in about 9 GB of memory.
pub const LARGE_GRADE: &str = "0.38 0.85 0.43";

fn setup(card: bool, single: bool, threads: usize, large: bool) -> Setup {
    Setup {
        card,
        single,
        threads,
        large,
    }
}

/// The settings of the large model on a machine with `cores` physical
/// cores, with or without a card. The first is the reference in double
/// precision; single precision and the card only act on models of this
/// size.
pub fn plan(cores: usize, card: bool) -> Vec<Setup> {
    let cores = cores.max(1);
    let half = (cores / 2).max(1);
    let mut setups = vec![
        setup(false, false, cores, true),
        setup(false, true, cores, true),
    ];
    if card {
        setups.push(setup(true, true, cores, true));
        setups.push(setup(true, false, cores, true));
        if half < cores {
            setups.push(setup(true, true, half, true));
        }
    }
    setups
}

/// The runs in their order: the program's mesh on the processor twice,
/// a warm-up run that no mean counts and the base of the machine, then
/// each setting of `plan` on the large model.
pub fn schedule(cores: usize, card: bool) -> Vec<Setup> {
    let base = setup(false, false, cores.max(1), false);
    let mut runs = vec![base, base];
    runs.extend(plan(cores, card));
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_starts_with_the_reference_and_adds_card_settings() {
        let without = plan(8, false);
        assert_eq!(without.len(), 2);
        assert!(!without[0].card && !without[0].single && without[0].threads == 8);
        assert_eq!(plan(8, true).len(), 5);
        assert_eq!(plan(1, true).len(), 4);
        assert!(plan(8, true).iter().all(|setup| setup.large));
    }

    #[test]
    fn schedule_warms_up_on_the_program_mesh() {
        let runs = schedule(4, true);
        assert_eq!(runs.len(), 2 + plan(4, true).len());
        assert!(!runs[0].large && !runs[1].large && runs[2].large);
    }
}
