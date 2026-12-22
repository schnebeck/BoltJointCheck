// BoltJointCheck - crates/bjc-core/src/calc/single/report_bounds.rs
// Required value and governing bolt of every check in the table of the checks.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A row with a verdict gets the value that the check asks for in front of
//! its unit and the bolt that decides it at its end. Checks that hold alike
//! for every bolt of the type name all bolts.

use super::shear::SHEAR_SAFETY_REQUIRED;
use super::supplied::OPENED_LIMIT;
use super::{report_yielding, supplied_report, Verification};
use crate::model::Bolt;
use crate::table::Cell;

/// Largest relative difference of values that count as the same.
const SAME: f64 = 1e-9;
/// Place of the required value in a row.
const REQUIRED_COLUMN: usize = 3;

/// The bolt that decides a check.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Governing {
    Every,
    One(usize),
    Unknown,
}

/// The bolt with the largest value; every bolt where all values agree.
fn largest(values: &[f64]) -> Governing {
    let by_value = |a: &(usize, &f64), b: &(usize, &f64)| a.1.total_cmp(b.1);
    let Some((index, most)) = values.iter().enumerate().max_by(by_value) else {
        return Governing::Unknown;
    };
    let least = values.iter().copied().fold(f64::INFINITY, f64::min);
    let alike = most - least <= SAME * most.abs().max(least.abs());
    if alike && values.len() > 1 {
        Governing::Every
    } else {
        Governing::One(index)
    }
}

/// The bolt of a check that knows it; every bolt where none stands out.
fn known(bolt: Option<usize>) -> Governing {
    bolt.map_or(Governing::Every, Governing::One)
}

/// The bolt of the preload after the first loading, and the one with the
/// least room of its residual clamp load.
fn yielding_bolt(result: &Verification, key: &str) -> Governing {
    let bolt = match key {
        "sym.after_yield_ratio" => result.checks.yielding.map(|found| found.bolt),
        _ => report_yielding::least_clamped(result).map(|(bolt, _)| bolt),
    };
    bolt.map_or(Governing::Unknown, Governing::One)
}

fn preload_bolt(result: &Verification) -> Governing {
    if let Some(taken) = &result.taken {
        let required = taken.required.map(|required| required.bolt);
        return required.map_or(Governing::Unknown, Governing::One);
    }
    let demands = result.preload.demands.iter();
    let needed: Vec<f64> = demands.map(|demand| demand.preload_min).collect();
    largest(&needed)
}

fn slip_bolt(result: &Verification) -> Governing {
    if let Some(taken) = &result.taken {
        let found = taken.slip_model.map(|(bolt, _)| bolt);
        return found.map_or(Governing::Unknown, Governing::One);
    }
    let demands = result.preload.demands.iter();
    // The smallest safety is the largest of the negative values.
    let safety = |found: Option<f64>| -found.unwrap_or(f64::INFINITY);
    let safeties: Vec<f64> = demands.map(|demand| safety(demand.slip_safety)).collect();
    largest(&safeties)
}

fn shear_bolt(result: &Verification) -> Governing {
    let demands = result.preload.demands.iter();
    let loads: Vec<f64> = demands.map(|demand| demand.shear).collect();
    if largest(&loads) == Governing::Every {
        return Governing::Every;
    }
    let shear = result.checks.shear.as_ref();
    shear.map_or(Governing::Unknown, |found| Governing::One(found.bolt))
}

fn governing(result: &Verification, key: &str) -> Governing {
    match key {
        "sym.preload_ratio" => preload_bolt(result),
        "sym.after_yield_ratio" | "sym.clamp_yield_min" => yielding_bolt(result, key),
        "sym.opening_ratio" => known(result.lifting.and_then(|found| found.bolt)),
        "sym.yield_safety" => known(result.checks.loads.tension_bolt),
        "sym.head_safety" => known(result.checks.loads.load_bolt),
        "sym.pressure_safety" | "sym.pressure_needed" => known(result.checks.loads.pressing_bolt),
        "sym.fatigue_safety" => known(result.checks.swing_bolt),
        "sym.nut_class" | "sym.engagement_ratio" | "sym.engagement_needed" | "sym.slip_global" => {
            Governing::Every
        }
        "sym.slip_safety" => slip_bolt(result),
        "sym.shear_safety" | "sym.shear_interaction" | "sym.hole_safety" | "sym.hole_needed" => {
            shear_bolt(result)
        }
        "sym.clamp_residual_min" => {
            let residual = result.taken.as_ref().and_then(|taken| taken.residual);
            residual.map_or(Governing::Unknown, |(bolt, _)| Governing::One(bolt))
        }
        _ => Governing::Unknown,
    }
}

/// The value that the check `key` asks for.
fn required(result: &Verification, key: &str) -> Cell {
    match key {
        "sym.slip_safety" | "sym.slip_global" => Cell::AtLeast(result.checks.slip_required),
        "sym.shear_safety" => Cell::AtLeast(SHEAR_SAFETY_REQUIRED),
        "sym.shear_interaction" => Cell::AtMost(1.0),
        "sym.clamp_residual_min" => {
            let taken = result.taken.as_ref();
            taken.map_or(Cell::text(""), |taken| {
                Cell::AtLeast(taken.clamp_required.max(taken.clamp_open))
            })
        }
        "sym.clamp_yield_min" => report_yielding::least_clamped(result)
            .map_or(Cell::text(""), |(_, demand)| {
                Cell::AtLeast(demand.clamp_required)
            }),
        "sym.opened_share" => Cell::AtMost(supplied_report::PERCENT * OPENED_LIMIT),
        "sym.nut_class" | "sym.pressure_needed" | "sym.engagement_needed" | "sym.hole_needed" => {
            Cell::text("")
        }
        _ => Cell::AtLeast(1.0),
    }
}

fn has_verdict(row: &[Cell]) -> bool {
    let verdicts = [
        "verdict.fulfilled",
        "verdict.failed",
        "verdict.below_required",
        "verdict.partly_open",
        "verdict.unproven",
    ];
    matches!(row.last(), Some(Cell::Label(key)) if verdicts.contains(key))
}

/// The row with the required value and the governing bolt; both cells stay
/// empty in a row without a verdict.
pub(super) fn complete(mut row: Vec<Cell>, result: &Verification, bolts: &[Bolt]) -> Vec<Cell> {
    let key = match row.get(1) {
        Some(Cell::Label(key)) if has_verdict(&row) => Some(*key),
        _ => None,
    };
    let bound = key.map_or(Cell::text(""), |key| required(result, key));
    let bolt = match key.map_or(Governing::Unknown, |key| governing(result, key)) {
        Governing::Every if bolts.len() > 1 => Cell::Label("verdict.every_bolt"),
        Governing::Every => Cell::text(bolts.first().map_or("", |bolt| bolt.name.as_str())),
        Governing::One(index) => Cell::text(bolts.get(index).map_or("", |bolt| bolt.name.as_str())),
        Governing::Unknown => Cell::text(""),
    };
    row.insert(REQUIRED_COLUMN, bound);
    row.push(bolt);
    row
}
