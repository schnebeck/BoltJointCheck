// BoltJointCheck - crates/bjc-core/tests/pressed_bolt.rs
// Alternating stress of bolts that the working loads press.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The alternating stress of (R9/1) hangs on the range of the bolt load. A
//! bolt that a pulsating load presses swings as far as one that the same
//! load pulls, so turning all loads around leaves the amplitude as it is.

use std::path::PathBuf;

use bjc_core::calc::single::supplied::Supplied;
use bjc_core::calc::single::{tables, verify, verify_supplied};
use bjc_core::data::thread;
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::table::Cell;

fn sample(name: &str, ratio: f64) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let mut joint = Project::load(&folder.join(name)).expect("sample").joint;
    joint.assembly.load_ratio = ratio;
    joint
}

fn turned(joint: &Joint) -> Joint {
    let mut twin = joint.clone();
    for load in &mut twin.loads {
        load.force = load.force.map(|part| -part);
        load.moment = load.moment.map(|part| -part);
    }
    twin
}

fn close(found: f64, expected: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (found - expected).abs() <= 1e-9 * scale,
        "{found} against {expected}"
    );
}

/// Name of the bolt that decides the check of the fatigue strength.
fn fatigue_bolt(joint: &Joint) -> Cell {
    let found = tables(joint).expect("tables");
    let checks = found.iter().find(|table| table.title == "table.checks");
    let rows = &checks.expect("table of the checks").rows;
    let is_fatigue = |row: &&Vec<Cell>| row[1] == Cell::Label("sym.fatigue_safety");
    let row = rows.iter().find(is_fatigue).expect("row of R9");
    row.last().expect("governing bolt").clone()
}

#[test]
fn a_pressed_joint_swings_as_far_as_a_pulled_one() {
    for name in ["bolt-pattern.bjc", "vdi-2230-1-b1.bjc", "vdi-2230-1-b5.bjc"] {
        for ratio in [0.0, 0.4] {
            let pulled = sample(name, ratio);
            let found = verify(&pulled).expect("result").checks;
            let pressed = verify(&turned(&pulled)).expect("result").checks;
            assert!(found.amplitude > 0.0, "{name}");
            close(pressed.amplitude, found.amplitude);
            close(pressed.swing_axial, -found.swing_axial);
        }
    }
}

/// S2 takes the largest tension of the sample; with all loads turned
/// around it is pressed and S4 takes the largest tension.
#[test]
fn the_report_names_the_pressed_bolt() {
    let joint = sample("bolt-pattern.bjc", 0.0);
    assert_eq!(fatigue_bolt(&joint), Cell::text("S2"));
    let joint = turned(&joint);
    let result = verify(&joint).expect("result");
    assert_eq!(fatigue_bolt(&joint), Cell::text("S2"));
    let axial: Vec<f64> = result.preload.demands.iter().map(|at| at.axial).collect();
    let hardest = axial.iter().copied().fold(f64::MIN, f64::max);
    close(hardest, axial[3]);
    let additional = result.resilience.factor_bolt * hardest;
    close(result.checks.additional_load, additional);
}

/// Among bolts that swing alike the one that the loads pull counts.
#[test]
fn a_pulled_bolt_goes_before_a_pressed_one_of_the_same_range() {
    let joint = sample("flange-circle.bjc", 0.0);
    let result = verify(&joint).expect("result");
    assert_eq!(result.checks.swing_bolt, Some(0));
    assert_eq!(fatigue_bolt(&joint), Cell::text("S-1"));
}

#[test]
fn bolts_that_swing_alike_all_count() {
    let mut joint = sample("bolt-pattern.bjc", 0.0);
    for load in &mut joint.loads {
        load.force = [0.0, -9000.0, 0.0];
        load.moment = [0.0; 3];
        load.point = [0.0; 3];
    }
    let result = verify(&joint).expect("result");
    assert!(result.checks.amplitude > 0.0);
    assert_eq!(result.checks.swing_bolt, None);
    assert_eq!(fatigue_bolt(&joint), Cell::Label("verdict.every_bolt"));
}

/// With D_A from the geometry every bolt swings by its own load factor.
#[test]
fn every_bolt_swings_by_its_own_load_factor() {
    let mut joint = sample("bolt-pattern.bjc", 0.0);
    joint.fasteners[0].outer_derived = true;
    let result = verify(&joint).expect("result");
    let fastener = &joint.fasteners[0];
    let thread = thread::lookup(fastener.diameter, fastener.pitch).expect("thread");
    let share = joint
        .assembly
        .introduction
        .factors(result.resilience.clamp_length)[0];
    let bolts = result.outer.iter().zip(&result.preload.demands);
    let stresses =
        bolts.map(|(own, at)| share * own.load_factor * at.axial.abs() / thread.stress_area());
    let widest = stresses.fold(0.0, f64::max);
    close(result.checks.amplitude, widest / 2.0);
}

/// A model with two loaded bolts: one pulled, one pressed harder.
fn model(ratio: f64) -> (Joint, Supplied) {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = ratio;
    let count = joint.bolts().len();
    let with = |first: f64, second: f64| {
        let mut values = vec![0.0; count];
        values[0] = first;
        values[1] = second;
        values
    };
    let loads = Supplied {
        preload: 20_000.0,
        forces: with(500.0, -900.0),
        moments: with(2000.0, 1500.0),
        clamp: 60_000.0,
        stress_thread: None,
        lower: (ratio != 0.0).then(|| [with(200.0, -300.0), with(900.0, 600.0)]),
        lower_thread: None,
        clamps: None,
        opened: Some(0.0),
        shears: None,
    };
    (joint, loads)
}

#[test]
fn the_pressed_bolt_of_a_model_counts() {
    for (ratio, force, moment) in [(0.0, 900.0, 1500.0), (0.4, 600.0, 900.0)] {
        let (joint, loads) = model(ratio);
        let fastener = &joint.fasteners[0];
        let thread = thread::lookup(fastener.diameter, fastener.pitch).expect("thread");
        let modulus = std::f64::consts::PI / 32.0 * thread.stress_diameter().powi(3);
        let result = verify_supplied(&joint, 0, &loads).expect("result");
        let taken = result.taken.expect("model");
        assert_eq!(taken.bolt, 0, "the pulled bolt decides R8");
        assert_eq!(result.checks.swing_bolt, Some(1));
        let expected = (force / thread.stress_area() + moment / modulus) / 2.0;
        close(result.checks.amplitude, expected);
        close(result.checks.additional_load, 500.0);
    }
}
