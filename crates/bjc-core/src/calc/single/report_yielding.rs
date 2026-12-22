// BoltJointCheck - crates/bjc-core/src/calc/single/report_yielding.rs
// Report of R8: stress in service, or the preload after yielding.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A bolt tightened within the elastic range shows sigma_red,B and S_F of
//! R8. A bolt tightened beyond the yield point passes the yield point on
//! purpose; R8 then shows the preload after the first loading F_V1, which
//! must reach F_Mmin, and the smallest residual clamp load F_KR1min of Eq.
//! (164), which must reach F_Kerf at every bolting point.

use super::preload::Demand;
use super::report::{quantity, quantity_columns};
use super::report_checks::check;
use super::yielding::{AfterYield, Yielding};
use super::Verification;
use crate::table::{Cell, ResultTable};

const UNIT_STRESS: &str = "MPa";
const NMM_PER_NM: f64 = 1000.0;

/// The rows of R8.
pub(super) fn rows(result: &Verification) -> Vec<Vec<Cell>> {
    let checks = &result.checks;
    let Some(found) = &checks.yielding else {
        let safety = checks.yield_safety;
        let mut rows = Vec::new();
        if checks.bending > 0.0 {
            let bending = checks.bending;
            rows.push(check(
                "R8",
                "sym.bending_working",
                bending,
                UNIT_STRESS,
                None,
            ));
        }
        rows.extend([
            check(
                "R8",
                "sym.working_stress",
                checks.working_stress,
                UNIT_STRESS,
                None,
            ),
            check(
                "R8",
                "sym.proof_stress_working",
                checks.proof_stress,
                UNIT_STRESS,
                None,
            ),
            check("R8", "sym.yield_safety", safety, "", Some(safety >= 1.0)),
        ]);
        return rows;
    };
    let ratio = found.smooth.preload / found.required;
    let mut rows = vec![
        check("R8", "sym.after_yield", found.smooth.preload, "N", None),
        check("R8", "sym.after_yield_ratio", ratio, "", Some(ratio >= 1.0)),
        check("R8", "sym.after_yield_min", found.preload_min, "N", None),
    ];
    if let Some((_, demand)) = least_clamped(result) {
        let residual = demand.clamp_residual;
        let fulfilled = Some(residual >= demand.clamp_required);
        rows.push(check("R8", "sym.clamp_yield_min", residual, "N", fulfilled));
    }
    rows
}

/// The bolt whose smallest residual clamp load F_KR1min lies lowest against
/// its F_Kerf, Eq. (164), with its clamp loads. A difference holds also
/// where the bolt needs no clamp load: the interface must not open there.
pub(super) fn least_clamped(result: &Verification) -> Option<(usize, &Demand)> {
    let room = |demand: &Demand| demand.clamp_residual - demand.clamp_required;
    let demands = result.preload.demands.iter().enumerate();
    demands.min_by(|a, b| room(a.1).total_cmp(&room(b.1)))
}

fn friction_rows(found: &AfterYield, keys: [&'static str; 4]) -> Vec<Vec<Cell>> {
    vec![
        quantity(keys[0], found.friction, ""),
        quantity(keys[1], found.assembly, "N"),
        quantity(keys[2], found.moment / NMM_PER_NM, "Nm"),
        quantity(keys[3], found.preload, "N"),
    ]
}

/// The values of 5.5.2.3 and 5.5.2.4; none within the elastic range.
pub(super) fn table(result: &Verification) -> Option<ResultTable> {
    let found: &Yielding = result.checks.yielding.as_ref()?;
    let mut rows = vec![
        quantity("sym.preload_tabulated", result.preload.tabulated, "N"),
        quantity("sym.hardening", found.hardening, ""),
        quantity("sym.plastic_modulus", found.plastic_modulus, "mm^3"),
        quantity("sym.added_force_max", found.additional, "N"),
    ];
    let smooth = [
        "sym.friction_thread_min",
        "sym.preload_permitted",
        "sym.thread_moment",
        "sym.after_yield",
    ];
    rows.extend(friction_rows(&found.smooth, smooth));
    let rough = [
        "sym.friction_thread_max",
        "sym.preload_yield_rough",
        "sym.thread_moment_rough",
        "sym.after_yield_rough",
    ];
    rows.extend(friction_rows(&found.rough, rough));
    rows.push(quantity("sym.after_yield_min", found.preload_min, "N"));
    Some(ResultTable {
        title: "table.yielding",
        subject: String::new(),
        columns: quantity_columns(),
        rows,
    })
}
