// BoltJointCheck - crates/bjc-core/src/calc/single/span.rs
// The verification once more with the stress diameter in the free thread.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 1 takes the free loaded thread with the core diameter
//! d_3 for the resiliences delta_S and beta_S, and Blatt 2, 7.2.2.5, does
//! the same for a solid bolt of model class III. A real thread is somewhat
//! stiffer; the stress diameter d_S is the next candidate. The bending
//! stress of an eccentric bolting point and the bolt loads of a finite
//! element model hang on this choice. The verification keeps d_3; the
//! same values with d_S stand next to it for information and show whether
//! the safety hangs on the assumption.
//!
//! For the eccentric bolting point of the model calculation the variant
//! recomputes delta_S, beta_S and with them Phi*_en and sigma_SAb of
//! Eq. (188). For the loads of a model the variant takes the F_SA and
//! M_SA that the model gives with d_S.

use super::supplied::Supplied;
use super::{report_eccentric, verify_variant, Verification};
use crate::calc::rigid::BoltLoad;
use crate::model::Joint;
use crate::table::Cell;

const UNIT_STRESS: &str = "MPa";

/// The variant with d_S of the verification `found`; none where the bolt
/// loads do not depend on the thread section or the variant fails.
pub(super) fn span(
    joint: &Joint,
    kind: usize,
    loads: &[BoltLoad],
    supplied: Option<&Supplied>,
    found: &Verification,
) -> Option<Box<Verification>> {
    let variant = match supplied {
        Some(supplied) => {
            let [forces, moments] = supplied.stress_thread.clone()?;
            let changed = Supplied {
                forces,
                moments,
                stress_thread: None,
                lower: supplied.lower_thread.clone(),
                lower_thread: None,
                ..supplied.clone()
            };
            verify_variant(joint, kind, loads, Some(&changed), false)
        }
        None => {
            found.eccentric?;
            verify_variant(joint, kind, loads, None, true)
        }
    };
    variant.ok().map(Box::new)
}

fn row(step: &str, key: &'static str, value: Option<f64>, unit: &str) -> Vec<Cell> {
    vec![
        Cell::text(step),
        Cell::Label(key),
        value.map_or(Cell::Label("verdict.no_load"), Cell::Number),
        Cell::text(unit),
        Cell::Label("verdict.information"),
    ]
}

/// Rows of R8 and R9 with d_S for information: the bending stress of the
/// model, sigma_SAb and the safety against fatigue.
pub(super) fn rows(result: &Verification) -> Vec<Vec<Cell>> {
    let Some(variant) = &result.span else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    let fatigue = || {
        row(
            "R9",
            "sym.fatigue_thread",
            variant.checks.fatigue_safety,
            "",
        )
    };
    match (&result.taken, &variant.taken, &variant.eccentric) {
        (Some(taken), Some(other), _) => {
            if taken.bending_stress > 0.0 {
                let value = Some(other.bending_stress);
                rows.push(row("R8", "sym.bending_thread", value, UNIT_STRESS));
            }
            rows.push(row(
                "R9",
                "sym.added_thread",
                Some(other.stress),
                UNIT_STRESS,
            ));
            if other.fatigue && variant.checks.fatigue_limit.is_some() {
                rows.push(fatigue());
            }
        }
        (None, None, Some(eccentric)) => {
            let stress = eccentric.stress(report_eccentric::largest_axial(variant));
            rows.push(row("R9", "sym.added_thread", Some(stress), UNIT_STRESS));
            if variant.checks.fatigue_limit.is_some() {
                rows.push(fatigue());
            }
        }
        _ => {}
    }
    rows
}
