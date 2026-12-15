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
//! A deviation is taken against the largest magnitude of its quantity, so
//! a bolt with a small force does not show a large percentage. The table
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

/// Deviation of `found` from `reference` in percent of `scale`.
fn deviation(found: f64, reference: f64, scale: f64) -> Cell {
    if scale > 0.0 {
        Cell::Number((found - reference) / scale * PERCENT)
    } else {
        Cell::text("")
    }
}

/// Largest magnitude of a quantity over both methods.
fn scale(pairs: &[(f64, f64)]) -> f64 {
    let magnitude = |pair: &(f64, f64)| pair.0.abs().max(pair.1.abs());
    pairs.iter().map(magnitude).fold(0.0, f64::max)
}

fn columns() -> Vec<Column> {
    vec![
        Column::text("col.bolt"),
        Column::number("col.compare_axial_fem", "N", 0),
        Column::number("col.compare_axial_rigid", "N", 0),
        Column::number("col.compare_axial_delta", "%", 1),
        Column::number("col.compare_shear_fem", "N", 0),
        Column::number("col.compare_shear_rigid", "N", 0),
        Column::number("col.compare_shear_delta", "%", 1),
        Column::number("col.fem_added", "N", 1),
        Column::number("col.compare_added_rigid", "N", 1),
    ]
}

/// The comparison, when both methods hold for the joint.
pub fn table(joint: &Joint, analysis: &Analysis) -> Option<ResultTable> {
    let rigid = rigid(joint)?;
    if rigid.len() != analysis.bolts.len() {
        return None;
    }
    let axial_of = |bolt: &BoltResult| bolt.added + bolt.plate_relief;
    let both = analysis.bolts.iter().zip(&rigid);
    let axial: Vec<(f64, f64)> = both
        .clone()
        .map(|(bolt, rigid)| (axial_of(bolt), rigid.load.axial))
        .collect();
    let shear: Vec<(f64, f64)> = both
        .clone()
        .map(|(bolt, rigid)| (bolt.interface_shear, rigid.load.shear_magnitude()))
        .collect();
    let axial_scale = scale(&axial);
    let shear_scale = scale(&shear);
    let row = |(index, (bolt, rigid)): (usize, (&BoltResult, &Rigid))| {
        let (axial_fem, axial_rigid) = axial[index];
        let (shear_fem, shear_rigid) = shear[index];
        vec![
            Cell::text(&bolt.name),
            Cell::Number(axial_fem),
            Cell::Number(axial_rigid),
            deviation(axial_fem, axial_rigid, axial_scale),
            Cell::Number(shear_fem),
            Cell::Number(shear_rigid),
            deviation(shear_fem, shear_rigid, shear_scale),
            Cell::Number(bolt.added),
            Cell::Number(rigid.factor * rigid.load.axial),
        ]
    };
    Some(ResultTable {
        title: "table.fem_compare",
        subject: String::new(),
        columns: columns(),
        rows: both.enumerate().map(row).collect(),
    })
}
