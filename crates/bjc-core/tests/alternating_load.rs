// BoltJointCheck - crates/bjc-core/tests/alternating_load.rs
// Loads that reverse: every check takes the worse one of both states.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! At a load ratio of -1 the upper and the lower loads differ only in
//! their sign. A joint and its twin with all loads turned around are then
//! the same case, so every result has to agree.

use std::path::PathBuf;

use bjc_core::calc::single::supplied::{ClampAt, Supplied};
use bjc_core::calc::single::{verify, verify_supplied, Verification};
use bjc_core::data::thread;
use bjc_core::model::Joint;
use bjc_core::project::Project;

fn sample(name: &str) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    Project::load(&folder.join(name)).expect("sample").joint
}

/// The joint with all loads and working moments turned around.
fn turned(joint: &Joint) -> Joint {
    let mut twin = joint.clone();
    for load in &mut twin.loads {
        load.force = load.force.map(|part| -part);
        load.moment = load.moment.map(|part| -part);
    }
    for fastener in &mut twin.fasteners {
        if let Some(eccentric) = &mut fastener.eccentric {
            eccentric.moment = eccentric.moment.map(|moment| -moment);
        }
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

fn smallest(found: &Verification, value: fn(&Verification) -> Vec<f64>) -> f64 {
    value(found).into_iter().fold(f64::INFINITY, f64::min)
}

fn same_result(joint: &Joint) {
    let [one, other] = [joint.clone(), turned(joint)].map(|joint| verify(&joint).expect("result"));
    close(one.checks.additional_load, other.checks.additional_load);
    close(one.checks.yield_safety, other.checks.yield_safety);
    close(one.checks.amplitude, other.checks.amplitude);
    close(one.checks.pressure_safety, other.checks.pressure_safety);
    close(one.preload.required_min, other.preload.required_min);
    let residual = |found: &Verification| {
        let demands = found.preload.demands.iter();
        demands.map(|demand| demand.clamp_residual).collect()
    };
    close(smallest(&one, residual), smallest(&other, residual));
    let slip = |found: &Verification| found.checks.slip.map_or(0.0, |(_, safety)| safety);
    close(slip(&one), slip(&other));
    let limit = |found: &Verification| found.lifting.and_then(|found| found.limit);
    close(limit(&one).unwrap_or(0.0), limit(&other).unwrap_or(0.0));
}

#[test]
fn turning_all_loads_around_changes_nothing_at_full_reversal() {
    for name in ["bolt-pattern.bjc", "flange-circle.bjc", "vdi-2230-1-b5.bjc"] {
        let mut joint = sample(name);
        joint.assembly.load_ratio = -1.0;
        same_result(&joint);
    }
}

#[test]
fn a_working_moment_reverses_with_the_loads() {
    let mut joint = sample("vdi-2230-1-b5.bjc");
    joint.assembly.load_ratio = -1.0;
    let eccentric = joint.fasteners[0].eccentric.as_mut().expect("eccentric");
    eccentric.moment = Some(20_000.0);
    same_result(&joint);
}

/// A central pull: the bolts swing twice as far as under a load that
/// swells from zero, and nothing else changes.
#[test]
fn full_reversal_doubles_the_amplitude_of_a_central_pull() {
    let mut joint = sample("vdi-2230-1-b1.bjc");
    joint.assembly.load_ratio = 0.0;
    let swelling = verify(&joint).expect("result");
    joint.assembly.load_ratio = -1.0;
    let reversing = verify(&joint).expect("result");
    assert!(swelling.checks.amplitude > 0.0);
    close(reversing.checks.amplitude, 2.0 * swelling.checks.amplitude);
    close(
        reversing.checks.additional_load,
        swelling.checks.additional_load,
    );
    close(reversing.checks.yield_safety, swelling.checks.yield_safety);
}

/// Loads that press the joint: half of them pulls in the other state.
#[test]
fn a_pressing_load_pulls_in_the_lower_state() {
    let mut joint = turned(&sample("vdi-2230-1-b1.bjc"));
    joint.assembly.load_ratio = 0.0;
    let pressed = verify(&joint).expect("result");
    assert!(pressed.preload.demands[0].axial < 0.0);
    joint.assembly.load_ratio = -0.5;
    let reversing = verify(&joint).expect("result");
    let load = pressed.preload.demands[0].axial;
    close(reversing.preload.demands[0].axial, -0.5 * load);
    let factor = reversing.resilience.factor_bolt;
    close(reversing.checks.additional_load, -0.5 * factor * load);
    let fastener = &joint.fasteners[0];
    let area = thread::lookup(fastener.diameter, fastener.pitch)
        .expect("thread")
        .stress_area();
    close(
        reversing.checks.amplitude,
        0.75 * factor * load.abs() / area,
    );
}

/// The model gives two bolts: the upper loads pull the first one, the
/// lower loads the second one harder.
fn supplied() -> (Joint, Supplied) {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = -1.0;
    let count = joint.bolts().len();
    let with = |first: f64, second: f64| {
        let mut values = vec![0.0; count];
        values[0] = first;
        values[1] = second;
        values
    };
    let loads = Supplied {
        preload: 20_000.0,
        forces: with(500.0, -650.0),
        moments: with(2000.0, 1000.0),
        clamp: 60_000.0,
        stress_thread: None,
        lower: Some([with(-450.0, 700.0), with(1900.0, 1100.0)]),
        lower_thread: None,
        clamps: None,
        opened: Some(0.0),
        shears: None,
    };
    (joint, loads)
}

#[test]
fn the_range_of_a_model_adds_the_amounts_of_both_moments() {
    let (joint, loads) = supplied();
    let fastener = &joint.fasteners[0];
    let thread = thread::lookup(fastener.diameter, fastener.pitch).expect("thread");
    let area = thread.stress_area();
    let modulus = std::f64::consts::PI / 32.0 * thread.stress_diameter().powi(3);
    let nominal = |force: f64, moment: f64| force / area + moment / modulus;
    let result = verify_supplied(&joint, 0, &loads).expect("result");
    let taken = result.taken.expect("model");
    let upper = [nominal(500.0, 2000.0), nominal(700.0, 1100.0)];
    let bolt = usize::from(upper[1] > upper[0]);
    assert_eq!(taken.bolt, bolt);
    close(taken.stress, upper[bolt]);
    let ranges = [nominal(950.0, 3900.0) / 2.0, nominal(1350.0, 2100.0) / 2.0];
    close(result.checks.amplitude, ranges[0].max(ranges[1]));
}

#[test]
fn without_the_lower_state_of_the_model_r9_stays_open() {
    let (joint, mut loads) = supplied();
    loads.lower = None;
    let result = verify_supplied(&joint, 0, &loads).expect("result");
    assert!(!result.taken.expect("model").fatigue);
}

#[test]
fn the_worse_clamp_loads_of_both_states_count() {
    let state = |residual: f64, relief: f64, friction: f64, slip: f64| ClampAt {
        residual,
        relief,
        friction,
        slip,
    };
    let upper = state(9000.0, 500.0, 3000.0, 3.0);
    let lower = state(8000.0, -400.0, 4000.0, 2.0);
    let worse = state(8000.0, 500.0, 4000.0, 2.0);
    assert_eq!(upper.worse(lower), worse);
    assert_eq!(lower.worse(upper), worse);
}
