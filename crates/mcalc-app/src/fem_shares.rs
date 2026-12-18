// MCalc - crates/mcalc-app/src/fem_shares.rs
// Shares of the axial forces of the bolts in both methods: even, tilting and rest.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rigid body mechanics gives every bolt an axial force that is linear in
//! its position about the centroid of the bolts: an even share a and the
//! shares s_x x and s_z z of the tilting moments, VDI 2230 Blatt 2,
//! Eq. (19). A fit by least squares splits the forces of either method
//! into these shares; what the fit leaves of the FE forces is a rest that
//! a rigid plate cannot have. Each share is compared with its counterpart,
//! large ones with large ones, and the tilting shares are taken at the
//! outermost bolt.
//!
//! The same split judges a single value. Where large shares nearly cancel,
//! a small difference of the shares makes a large difference of the value
//! in percent. The spread of a value is the sum of the magnitudes of its
//! shares, for a transverse force of the magnitudes of their vectors.

use mcalc_core::calc::rigid::BoltLoad;
use mcalc_core::model::{Bolt, Joint};
use mcalc_core::table::{Cell, Column, ResultTable};
use mcalc_fem::result::Analysis;

use crate::fem_compare::rigid_loads;

/// Second moment of an axis below this share of the polar one counts as
/// none: the bolts stand on a line across it.
const DEGENERATE: f64 = 1e-9;
/// Share of the largest rigid share below which a share counts as too
/// small for a percentage.
const SMALL_SHARE: f64 = 0.1;
const PERCENT: f64 = 100.0;
/// Share of the largest rigid load of a bolt below which the axial shares
/// count as none: the load acts across the bolts alone.
const NO_AXIAL: f64 = 1e-9;

/// The linear fit `even + slope . offset` of values at the bolts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    pub even: f64,
    pub slope: [f64; 2],
}

impl Fit {
    fn linear(&self, offset: [f64; 2]) -> f64 {
        self.slope[0] * offset[0] + self.slope[1] * offset[1]
    }
}

/// Positions x and z of the bolts about their centroid.
pub fn offsets(joint: &Joint) -> Vec<[f64; 2]> {
    let bolts = joint.bolts();
    let count = bolts.len().max(1) as f64;
    let centroid = [
        bolts.iter().map(|bolt| bolt.x).sum::<f64>() / count,
        bolts.iter().map(|bolt| bolt.z).sum::<f64>() / count,
    ];
    let offset = |bolt: &Bolt| [bolt.x - centroid[0], bolt.z - centroid[1]];
    bolts.iter().map(offset).collect()
}

/// Fit by least squares in the principal axes of the bolts; an axis
/// without spread, as across a bolt row, carries no slope.
pub fn fit(offsets: &[[f64; 2]], values: &[f64]) -> Fit {
    let count = values.len().max(1) as f64;
    let even = values.iter().sum::<f64>() / count;
    let sum = |term: fn([f64; 2]) -> f64| offsets.iter().map(|o| term(*o)).sum::<f64>();
    let (sxx, szz, sxz) = (
        sum(|o| o[0] * o[0]),
        sum(|o| o[1] * o[1]),
        sum(|o| o[0] * o[1]),
    );
    let moment: [f64; 2] = [0, 1].map(|axis| {
        let pairs = offsets.iter().zip(values);
        pairs.map(|(offset, value)| offset[axis] * value).sum()
    });
    let (sin, cos) = (0.5 * (2.0 * sxz).atan2(sxx - szz)).sin_cos();
    let mut slope = [0.0; 2];
    for axis in [[cos, sin], [-sin, cos]] {
        let second =
            axis[0] * axis[0] * sxx + 2.0 * axis[0] * axis[1] * sxz + axis[1] * axis[1] * szz;
        if second > DEGENERATE * (sxx + szz) && second > 0.0 {
            let along = (moment[0] * axis[0] + moment[1] * axis[1]) / second;
            slope[0] += along * axis[0];
            slope[1] += along * axis[1];
        }
    }
    Fit { even, slope }
}

/// Spread of every bolt: the magnitudes of its even, linear and remaining
/// share summed; `components` holds one list of values for a scalar
/// quantity and two for a vector.
pub fn spreads(offsets: &[[f64; 2]], components: &[Vec<f64>]) -> Vec<f64> {
    let fits: Vec<Fit> = components
        .iter()
        .map(|values| fit(offsets, values))
        .collect();
    let spread = |(index, offset): (usize, &[f64; 2])| {
        let mut squares = [0.0; 3];
        for (fit, values) in fits.iter().zip(components) {
            let linear = fit.linear(*offset);
            let rest = values[index] - fit.even - linear;
            for (square, term) in squares.iter_mut().zip([fit.even, linear, rest]) {
                *square += term * term;
            }
        }
        squares.iter().map(|square| square.sqrt()).sum()
    };
    offsets.iter().enumerate().map(spread).collect()
}

fn largest_rest(offsets: &[[f64; 2]], values: &[f64], fit: &Fit) -> f64 {
    let rests = offsets.iter().zip(values);
    let rest = |(offset, value): (&[f64; 2], &f64)| (value - fit.even - fit.linear(*offset)).abs();
    rests.map(rest).fold(0.0, f64::max)
}

/// Deviation of a share in percent of the rigid one, positive where the
/// share of the model is larger, unless the rigid share is small beside
/// the largest one.
fn share_row(key: &'static str, (found, reference): (f64, f64), largest: f64) -> Vec<Cell> {
    let delta = if reference != 0.0 && reference.abs() >= SMALL_SHARE * largest {
        Cell::Number((found / reference - 1.0) * PERCENT)
    } else {
        Cell::Label("compare.spread")
    };
    vec![
        Cell::Label(key),
        Cell::Number(found),
        Cell::Number(reference),
        delta,
    ]
}

fn load_size(load: &BoltLoad) -> f64 {
    load.axial.abs().max(load.shear_magnitude())
}

/// The shares of the axial forces, for a joint with two bolts or more
/// inside the coverage of rigid body mechanics whose load has an axial
/// part.
pub fn table(joint: &Joint, analysis: &Analysis) -> Option<ResultTable> {
    let rigid = rigid_loads(joint)?;
    if rigid.len() != analysis.bolts.len() || rigid.len() < 2 {
        return None;
    }
    let offsets = offsets(joint);
    let fem: Vec<f64> = analysis
        .bolts
        .iter()
        .map(|bolt| bolt.added + bolt.plate_relief)
        .collect();
    let scale = rigid.iter().map(load_size).fold(0.0, f64::max);
    let rigid: Vec<f64> = rigid.iter().map(|load| load.axial).collect();
    let (fem_fit, rigid_fit) = (fit(&offsets, &fem), fit(&offsets, &rigid));
    let reach = [0, 1].map(|axis| offsets.iter().map(|o| o[axis].abs()).fold(0.0, f64::max));
    let mut shares = vec![("compare.share_even", (fem_fit.even, rigid_fit.even))];
    let keys = ["compare.share_x", "compare.share_z"];
    for (axis, key) in keys.into_iter().enumerate() {
        if reach[axis] > 0.0 {
            let at = |fit: &Fit| fit.slope[axis] * reach[axis];
            shares.push((key, (at(&fem_fit), at(&rigid_fit))));
        }
    }
    let largest = shares
        .iter()
        .map(|(_, pair)| pair.1.abs())
        .fold(0.0, f64::max);
    if largest <= NO_AXIAL * scale {
        return None;
    }
    let mut rows: Vec<Vec<Cell>> = shares
        .into_iter()
        .map(|(key, pair)| share_row(key, pair, largest))
        .collect();
    rows.push(vec![
        Cell::Label("compare.share_rest"),
        Cell::Number(largest_rest(&offsets, &fem, &fem_fit)),
        Cell::Number(largest_rest(&offsets, &rigid, &rigid_fit)),
        Cell::text(""),
    ]);
    Some(ResultTable {
        title: "table.fem_shares",
        subject: String::new(),
        columns: vec![
            Column::text("col.compare_share"),
            Column::number("col.compare_fem", "N", 1),
            Column::number("col.compare_rigid", "N", 1),
            Column::number("col.compare_delta", "%", 1),
        ],
        rows,
    })
}
