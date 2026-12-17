// MCalc - crates/mcalc-app/src/fem_compare.rs
// Bolt forces of the finite element calculation beside those of rigid body mechanics.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Both methods are set side by side in the same quantities:
//!
//! - F_A: rigid body mechanics gives the axial working load at each bolt.
//!   In the FE model the same load splits into the additional bolt force
//!   F_SA and the relief of the interface around the bolt F_PA, so their
//!   sum is its F_A.
//! - F_Q: the transverse load at each bolt. In the FE model the interface
//!   carries it by friction around the bolt; the shear in the shank is a
//!   different quantity.
//! - F_SA: the additional bolt force; rigid body mechanics takes it as
//!   Phi_n F_A with the load introduction of the verification.
//!
//! Every bolt has three rows, FE, rigid body mechanics and their
//! deviation, so the values of one quantity stand below each other. The
//! deviation is FE minus rigid in percent of the magnitude of the rigid
//! value of the same bolt; a small rigid value gives a large percentage.
//! A rigid value that is zero but for rounding, below a billionth of the
//! largest one of its column, counts as zero and leaves it empty. The table
//! exists only for a joint inside the coverage of rigid body mechanics.

use mcalc_core::calc::rigid::{distribute, BoltLoad};
use mcalc_core::calc::single::point::point;
use mcalc_core::coverage::covered;
use mcalc_core::model::Joint;
use mcalc_core::table::{Cell, Column, ResultTable};
use mcalc_fem::result::{Analysis, BoltResult};

const PERCENT: f64 = 100.0;
const NMM_PER_NM: f64 = 1000.0;
/// Share of the largest rigid value of a column below which a rigid value
/// counts as zero.
const ROUNDING: f64 = 1e-9;

/// Rigid body mechanics at one bolt: its loads and Phi_n.
struct Rigid {
    load: BoltLoad,
    factor: f64,
}

/// Loads and Phi_n of every bolt, in the order of the joint; nothing where
/// that calculation does not hold or has no result.
fn rigid(joint: &Joint) -> Option<Vec<Rigid>> {
    if !covered(joint) {
        return None;
    }
    let (_, loads) = distribute(joint).ok()?;
    let bolts = joint.bolts();
    let at = |(index, load): (usize, &BoltLoad)| -> Option<Rigid> {
        let found = point(joint, bolts.get(index)?.fastener).ok()?;
        let factor = found.resilience.factor_bolt;
        Some(Rigid {
            load: *load,
            factor,
        })
    };
    loads.iter().enumerate().map(at).collect()
}

/// One quantity at one bolt: the FE value and that of rigid body mechanics.
type Pair = (f64, f64);

/// Deviation of the FE value from the rigid one in percent of the
/// magnitude of the rigid one; empty where that is zero.
pub fn deviation((found, reference): Pair) -> Cell {
    if reference != 0.0 {
        Cell::Number((found - reference) / reference.abs() * PERCENT)
    } else {
        Cell::text("")
    }
}

/// The quantities as columns; the unit stands in its own column, since the
/// row of deviations holds percentages.
fn columns() -> Vec<Column> {
    vec![
        Column::text("col.bolt"),
        Column::text("col.compare_source"),
        Column::number("col.compare_axial", "N", 1),
        Column::number("col.compare_shear", "N", 1),
        Column::number("col.fem_added", "N", 1),
        Column::number("col.compare_torque", "N m", 2),
    ]
}

/// The three rows of one bolt: FE, rigid body mechanics and deviation, so
/// that the values of one quantity stand below each other.
fn rows(name: &str, quantities: [Pair; 4]) -> Vec<Vec<Cell>> {
    let mut fem = vec![Cell::text(name), Cell::Label("compare.fem")];
    let mut rigid = vec![Cell::text(""), Cell::Label("compare.rigid")];
    let mut delta = vec![Cell::text(""), Cell::Label("compare.delta")];
    for pair in quantities {
        fem.push(Cell::Number(pair.0));
        rigid.push(Cell::Number(pair.1));
        delta.push(deviation(pair));
    }
    vec![fem, rigid, delta]
}

/// The comparison, when both methods hold for the joint.
pub fn table(joint: &Joint, analysis: &Analysis) -> Option<ResultTable> {
    let rigid = rigid(joint)?;
    if rigid.len() != analysis.bolts.len() {
        return None;
    }
    let quantities = |(bolt, rigid): (&BoltResult, &Rigid)| -> [Pair; 4] {
        let axial = rigid.load.axial;
        [
            (bolt.added + bolt.plate_relief, axial),
            (bolt.interface_shear, rigid.load.shear_magnitude()),
            (bolt.added, rigid.factor * axial),
            (
                bolt.interface_torque / NMM_PER_NM,
                rigid.load.torque.abs() / NMM_PER_NM,
            ),
        ]
    };
    let mut found: Vec<[Pair; 4]> = analysis.bolts.iter().zip(&rigid).map(quantities).collect();
    for column in 0..4 {
        let largest = found.iter().map(|pairs| pairs[column].1.abs());
        let floor = ROUNDING * largest.fold(0.0, f64::max);
        for pairs in &mut found {
            if pairs[column].1.abs() <= floor {
                pairs[column].1 = 0.0;
            }
        }
    }
    let names = analysis.bolts.iter().map(|bolt| bolt.name.as_str());
    let rows = names
        .zip(&found)
        .flat_map(|(name, pairs)| rows(name, *pairs))
        .collect();
    Some(ResultTable {
        title: "table.fem_compare",
        subject: String::new(),
        columns: columns(),
        rows,
    })
}
