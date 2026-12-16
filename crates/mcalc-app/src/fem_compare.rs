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
//! deviation, so the values of one quantity stand below each other. A
//! deviation is taken against the largest magnitude of its quantity, so a
//! bolt with a small force does not show a large percentage. The table
//! exists only for a joint inside the coverage of rigid body mechanics.

use mcalc_core::calc::rigid::{distribute, BoltLoad};
use mcalc_core::calc::single::point::point;
use mcalc_core::coverage::covered;
use mcalc_core::model::Joint;
use mcalc_core::table::{Cell, Column, ResultTable};
use mcalc_fem::result::{Analysis, BoltResult};

const PERCENT: f64 = 100.0;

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

/// Deviation of the FE value from the rigid one in percent of `scale`.
fn deviation((found, reference): Pair, scale: f64) -> Cell {
    if scale > 0.0 {
        Cell::Number((found - reference) / scale * PERCENT)
    } else {
        Cell::text("")
    }
}

/// Largest magnitude of a quantity over both methods.
fn scale(pairs: &[Pair]) -> f64 {
    let magnitude = |pair: &Pair| pair.0.abs().max(pair.1.abs());
    pairs.iter().map(magnitude).fold(0.0, f64::max)
}

/// The quantities as columns; the unit stands in its own column, since the
/// row of deviations holds percentages.
fn columns() -> Vec<Column> {
    vec![
        Column::text("col.bolt"),
        Column::text("col.compare_source"),
        Column::number("col.compare_axial", "", 1),
        Column::number("col.compare_shear", "", 1),
        Column::number("col.fem_added", "", 1),
        Column::text("col.unit"),
    ]
}

/// The three rows of one bolt: FE, rigid body mechanics and deviation, so
/// that the values of one quantity stand below each other.
fn rows(name: &str, quantities: [Pair; 3], scales: [f64; 3]) -> Vec<Vec<Cell>> {
    let mut fem = vec![Cell::text(name), Cell::Label("compare.fem")];
    let mut rigid = vec![Cell::text(""), Cell::Label("compare.rigid")];
    let mut delta = vec![Cell::text(""), Cell::Label("compare.delta")];
    for (pair, scale) in quantities.into_iter().zip(scales) {
        fem.push(Cell::Number(pair.0));
        rigid.push(Cell::Number(pair.1));
        delta.push(deviation(pair, scale));
    }
    fem.push(Cell::text("N"));
    rigid.push(Cell::text("N"));
    delta.push(Cell::text("%"));
    vec![fem, rigid, delta]
}

/// The comparison, when both methods hold for the joint.
pub fn table(joint: &Joint, analysis: &Analysis) -> Option<ResultTable> {
    let rigid = rigid(joint)?;
    if rigid.len() != analysis.bolts.len() {
        return None;
    }
    let quantities = |(bolt, rigid): (&BoltResult, &Rigid)| -> [Pair; 3] {
        let axial = rigid.load.axial;
        [
            (bolt.added + bolt.plate_relief, axial),
            (bolt.interface_shear, rigid.load.shear_magnitude()),
            (bolt.added, rigid.factor * axial),
        ]
    };
    let found: Vec<[Pair; 3]> = analysis.bolts.iter().zip(&rigid).map(quantities).collect();
    let column = |at: usize| -> Vec<Pair> { found.iter().map(|pairs| pairs[at]).collect() };
    let scales = [0, 1, 2].map(|at| scale(&column(at)));
    let names = analysis.bolts.iter().map(|bolt| bolt.name.as_str());
    let rows = names
        .zip(&found)
        .flat_map(|(name, pairs)| rows(name, *pairs, scales))
        .collect();
    Some(ResultTable {
        title: "table.fem_compare",
        subject: String::new(),
        columns: columns(),
        rows,
    })
}
