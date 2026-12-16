// MCalc - crates/mcalc-core/tests/supplied_lower.rs
// Alternating stress from the upper and the lower state of a model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! sigma_a = (sigma_SAbo - sigma_SAbu) / 2 with both states of VDI 2230
//! Blatt 2:2014-12, Eq. (93), by hand from the thread data of the joint.

use std::f64::consts::PI;

use mcalc_core::calc::single::supplied::{SlipShares, Supplied};
use mcalc_core::calc::single::{supplied_tables, verify_supplied};
use mcalc_core::data::thread;
use mcalc_core::model::Joint;
use mcalc_core::table::Cell;

fn close(found: f64, expected: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (found - expected).abs() <= 1e-9 * scale,
        "{found} against {expected}"
    );
}

/// The example joint with a load ratio of 0.4; the third bolt carries the
/// largest stress, and the model gives its lower state as well.
fn case() -> (Joint, Supplied) {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = 0.4;
    let count = joint.bolts().len();
    let mut forces = vec![100.0; count];
    let mut moments = vec![0.0; count];
    forces[2] = 600.0;
    moments[2] = -4000.0;
    let mut lower_forces = vec![40.0; count];
    let mut lower_moments = vec![0.0; count];
    lower_forces[2] = 250.0;
    lower_moments[2] = 1500.0;
    let loads = Supplied {
        preload: 20_000.0,
        forces,
        moments,
        clamp: 60_000.0,
        stress_thread: None,
        lower: Some([lower_forces, lower_moments]),
        sliding: None,
    };
    (joint, loads)
}

#[test]
fn the_amplitude_runs_between_both_states_of_the_model() {
    let (joint, loads) = case();
    let fastener = &joint.fasteners[0];
    let thread = thread::lookup(fastener.diameter, fastener.pitch).unwrap();
    let area = thread.stress_area();
    let modulus = PI / 32.0 * thread.stress_diameter().powi(3);
    let result = verify_supplied(&joint, 0, &loads).unwrap();
    let taken = result.taken.unwrap();
    assert!(taken.fatigue);
    let upper = 600.0 / area + 4000.0 / modulus;
    let lower = 250.0 / area + 1500.0 / modulus;
    close(taken.lower.unwrap()[0], 250.0);
    close(taken.lower.unwrap()[1], lower);
    close(result.checks.amplitude, (upper - lower) / 2.0);
    let expected = result.checks.fatigue_limit.unwrap() / result.checks.amplitude;
    close(result.checks.fatigue_safety.unwrap(), expected);
}

#[test]
fn the_tables_name_the_lower_state() {
    let (joint, loads) = case();
    let tables = supplied_tables(&joint, &[(0, loads)]).unwrap();
    let has = |key: &str| {
        let is_key = |cell: &Cell| matches!(cell, Cell::Label(label) if *label == key);
        tables
            .iter()
            .any(|table| table.rows.iter().any(|row| row.iter().any(is_key)))
    };
    assert!(has("sym.added_force_lower"));
    assert!(has("sym.added_stress_lower"));
    assert!(has("sym.fatigue_safety"));
    assert!(!has("verdict.second_case"));
}

/// The R12 row from the sliding of the model, with its verdict.
fn sliding_verdict(sliding: SlipShares) -> (&'static str, Cell) {
    let (mut joint, mut loads) = case();
    joint.assembly.load_ratio = 0.0;
    loads.lower = None;
    loads.sliding = Some(sliding);
    let tables = supplied_tables(&joint, &[(0, loads)]).unwrap();
    let keys = ["sym.slip_share_working", "sym.slip_share_raised"];
    for row in tables.iter().flat_map(|table| &table.rows) {
        for key in keys {
            if row
                .iter()
                .any(|cell| matches!(cell, Cell::Label(label) if *label == key))
            {
                return (key, row.last().unwrap().clone());
            }
        }
    }
    panic!("no sliding row");
}

#[test]
fn sliding_as_a_whole_under_the_raised_loads_is_below_the_required_safety() {
    let (key, verdict) = sliding_verdict(SlipShares {
        working: 0.4,
        raised: Some((1.2, Some(1.0))),
    });
    assert_eq!(key, "sym.slip_share_raised");
    assert_eq!(verdict, Cell::Label("verdict.below_required"));
    let (_, held) = sliding_verdict(SlipShares {
        working: 0.4,
        raised: Some((1.2, Some(0.7))),
    });
    assert_ne!(held, Cell::Label("verdict.below_required"));
}

#[test]
fn sliding_as_a_whole_under_the_working_loads_fails() {
    let (key, verdict) = sliding_verdict(SlipShares {
        working: 1.0,
        raised: Some((1.2, None)),
    });
    assert_eq!(key, "sym.slip_share_working");
    let (_, held) = sliding_verdict(SlipShares {
        working: 0.4,
        raised: Some((1.2, Some(0.7))),
    });
    assert_ne!(verdict, held);
}
