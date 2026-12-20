// BoltJointCheck - crates/bjc-core/src/calc/single/report_eccentric.rs
// Result rows of an eccentrically clamped and loaded bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::eccentric::Eccentricity;
use super::report::quantity_columns;
use super::report_checks::verdict;
use super::Verification;
use crate::table::{Cell, ResultTable};

const N_PER_KN: f64 = 1000.0;
const NMM_PER_NM: f64 = 1000.0;
/// Resiliences are reported in millionths of mm/N; the caret marks the exponent.
const RESILIENCE_SCALE: f64 = 1e6;
const UNIT_RESILIENCE: &str = "10^-6\u{202f}mm/N";
const UNIT_STRESS: &str = "MPa";

fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

/// Largest axial load F_Amax of the bolts of the type.
pub(super) fn largest_axial(result: &Verification) -> f64 {
    let loads = result.preload.demands.iter().map(|demand| demand.axial);
    loads.fold(0.0, f64::max)
}

/// Name of the alternating stress: sigma_ab of (R9/2) at an eccentric
/// bolting point, sigma_a of (R9/1) otherwise.
pub(super) fn amplitude_key(result: &Verification) -> &'static str {
    match result.eccentric {
        Some(_) => "sym.amplitude_bending",
        None => "sym.amplitude",
    }
}

/// Name of the load factor in the table of the resiliences.
pub(super) fn load_factor_key(result: &Verification) -> &'static str {
    match result.eccentric {
        Some(_) => "sym.load_factor_eccentric",
        None => "sym.load_factor",
    }
}

/// Check of the opening limit, (R2/3) and Eq. (104): F_Amax must not
/// exceed F_Aab. None for a concentric bolting point.
pub(super) fn opening_row(result: &Verification) -> Option<Vec<Cell>> {
    let found = result.eccentric?;
    let axial = largest_axial(result);
    let row = |value: Cell, fulfilled: bool| {
        vec![
            Cell::text("R2"),
            Cell::Label("sym.opening_ratio"),
            value,
            Cell::text(""),
            verdict(fulfilled),
        ]
    };
    Some(match found.opening_limit {
        Some(limit) if axial > 0.0 => row(Cell::Number(limit / axial), limit >= axial),
        Some(limit) if limit < axial => row(Cell::Label("verdict.opens"), false),
        _ => row(Cell::Label("verdict.no_opening"), true),
    })
}

fn layout_rows(found: &Eccentricity) -> Vec<Vec<Cell>> {
    let layout = found.layout;
    vec![
        quantity("sym.interface_width", layout.width, "mm"),
        quantity("sym.width_limit", found.limit, "mm"),
        quantity("sym.interface_breadth", layout.breadth, "mm"),
        quantity("sym.clamping_offset", layout.offset, "mm"),
        quantity("sym.load_lever", layout.lever, "mm"),
        quantity("sym.opening_edge", layout.edge, "mm"),
        quantity("sym.interface_area", layout.area, "mm^2"),
        quantity("sym.interface_inertia", layout.inertia, "mm^4"),
    ]
}

/// The table of the eccentric values; none for a concentric bolting point.
/// `load_ratio` is F_Amin / F_Amax.
pub(super) fn table(result: &Verification, load_ratio: f64) -> Option<ResultTable> {
    let found = result.eccentric?;
    let axial = largest_axial(result);
    let mut rows = layout_rows(&found);
    let governing = result.preload.demands.get(result.preload.governing);
    let opening = governing.map_or(0.0, |demand| demand.clamp_opening);
    rows.extend([
        quantity("sym.bending_inertia", found.body.inertia, "mm^4"),
        quantity("sym.bending_inertia_net", found.body.inertia_net, "mm^4"),
        quantity(
            "sym.parts_clamping",
            found.parts_clamping * RESILIENCE_SCALE,
            UNIT_RESILIENCE,
        ),
        quantity(
            "sym.parts_loading",
            found.parts_loading * RESILIENCE_SCALE,
            UNIT_RESILIENCE,
        ),
        quantity("sym.load_factor_eccentric", found.load_factor, ""),
        quantity("sym.clamp_opening", opening / N_PER_KN, "kN"),
    ]);
    if found.moment != 0.0 {
        rows.extend([
            quantity("sym.working_moment", found.moment / NMM_PER_NM, "Nm"),
            quantity("sym.moment_factor", found.moment_factor, ""),
            quantity("sym.moment_load", found.moment_load / N_PER_KN, "kN"),
        ]);
    }
    if let Some(limit) = found.opening_limit {
        rows.push(quantity("sym.opening_limit", limit / N_PER_KN, "kN"));
    }
    rows.extend([
        quantity(
            "sym.bolt_moment",
            found.bolt_moment(axial) / NMM_PER_NM,
            "Nm",
        ),
        quantity("sym.bending_upper", found.stress(axial), UNIT_STRESS),
        quantity(
            "sym.bending_lower",
            found.stress(axial) * load_ratio,
            UNIT_STRESS,
        ),
    ]);
    Some(ResultTable {
        title: "table.eccentric",
        subject: String::new(),
        columns: quantity_columns(),
        rows,
    })
}
