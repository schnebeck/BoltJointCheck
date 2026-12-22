// BoltJointCheck - crates/bjc-core/tests/bolt_by_bolt.rs
// Every bolt of a type is verified with its own values and both load states.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Expected values by hand from VDI 2230 Blatt 1:2015-11, (R5/1), (R8/1),
//! (R9/1), Eq. (164) and (166), and Blatt 2:2014-12, Eq. (23) and (93).

use bjc_core::calc::rigid::distribute;
use bjc_core::calc::single::supplied::Supplied;
use bjc_core::calc::single::{verify, verify_supplied, Verification};
use bjc_core::data::thread::{self, Thread};
use bjc_core::model::{Joint, Pattern};
use bjc_core::shank::ShankSection;
use bjc_core::yielding::BeyondYield;

const MOMENT: f64 = 1.0e6;

fn close(found: f64, expected: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (found - expected).abs() <= 1e-9 * scale,
        "{found} against {expected}"
    );
}

fn thread_of(joint: &Joint) -> Thread {
    let fastener = &joint.fasteners[0];
    thread::lookup(fastener.diameter, fastener.pitch).expect("thread")
}

/// Plates of 120 x 200 mm with two bolts at x = 40 mm under a moment about
/// z that turns around in full, tilting about the edges x = -60 and 60 mm.
fn off_centre() -> Joint {
    let mut joint = Joint::example();
    joint.patterns = vec![
        Pattern::single("A", 40.0, -75.0),
        Pattern::single("B", 40.0, 75.0),
    ];
    for load in &mut joint.loads {
        load.force = [0.0; 3];
        load.moment = [0.0; 3];
    }
    joint.loads[0].moment = [0.0, 0.0, MOMENT];
    joint.assembly.tilt_edge = true;
    joint.assembly.load_ratio = -1.0;
    joint
}

/// The bolts stand 100 mm from the one edge and 20 mm from the other: the
/// turned moment pulls them five times as hard.
#[test]
fn a_turned_moment_tilts_about_the_opposite_edge() {
    let joint = off_centre();
    let (_, loads) = distribute(&joint).unwrap();
    for load in &loads {
        close(load.axial, MOMENT / 200.0);
        close(load.axial_lower, MOMENT / 40.0);
    }
    let found = verify(&joint).unwrap();
    close(found.preload.demands[0].axial, MOMENT / 40.0);
    let added = found.resilience.factor_bolt * MOMENT / 40.0;
    close(found.checks.additional_load, added);
    // Both states pull; between them the load passes through zero.
    let area = thread_of(&joint).stress_area();
    close(found.checks.amplitude, added / area / 2.0);
}

/// The example joint with a D_A of its own at every bolt. Bolt A stands
/// free, B and C stand so close that their holes limit D_A; `loads` pull
/// at the axes of the three bolts, which therefore carry just these loads.
fn own_diameters(loads: [f64; 3]) -> Joint {
    let mut joint = Joint::example();
    joint.patterns = vec![
        Pattern::single("A", -40.0, 0.0),
        Pattern::single("B", 30.0, 60.0),
        Pattern::single("C", 30.0, 80.0),
    ];
    joint.fasteners[0].outer_derived = true;
    joint.assembly.load_ratio = 0.0;
    let mut load = joint.loads[0].clone();
    load.force = [0.0; 3];
    load.moment = [0.0; 3];
    let places = [[-40.0, 0.0, 0.0], [30.0, 0.0, 60.0], [30.0, 0.0, 80.0]];
    joint.loads = places
        .iter()
        .zip(loads)
        .map(|(point, pull)| {
            let mut own = load.clone();
            own.point = *point;
            own.force = [0.0, pull, 0.0];
            own
        })
        .collect();
    joint
}

fn phi(found: &Verification, bolt: usize) -> f64 {
    found.outer[bolt].load_factor
}

/// The bolt with the smaller load has the larger load factor and takes the
/// larger additional load.
#[test]
fn the_largest_additional_load_is_searched_over_all_bolts() {
    let even = verify(&own_diameters([5000.0; 3])).unwrap();
    let gain = phi(&even, 1) / phi(&even, 0);
    assert!(gain > 1.05, "load factors differ by {gain}");
    let joint = own_diameters([5000.0 * (1.0 + gain) / 2.0, 5000.0, 4000.0]);
    let found = verify(&joint).unwrap();
    let axial = found.preload.demands.iter().map(|demand| demand.axial);
    let axial: Vec<f64> = axial.collect();
    assert!(axial[0] > axial[1]);
    close(found.checks.additional_load, phi(&found, 1) * axial[1]);
    assert_eq!(found.checks.loads.load_bolt, Some(1));
}

/// Beyond the yield point every bolt keeps F_V1min with its own F_Z.
#[test]
fn each_bolt_beyond_yield_has_its_own_residual_clamp_load() {
    let mut joint = own_diameters([5000.0; 3]);
    joint.fasteners[0].tightening_factor = 1.0;
    joint.fasteners[0].beyond_yield = Some(BeyondYield::for_friction(0.12));
    let found = verify(&joint).unwrap();
    let [a, b] = [0, 1].map(|bolt| found.preload.demands[bolt]);
    assert!((a.embedding_loss - b.embedding_loss).abs() > 1.0);
    let apart = (a.preload_service() - b.preload_service()).abs();
    assert!(apart > 0.0, "both bolts share one preload");
}

fn supplied(forces: Vec<f64>, moments: Vec<f64>) -> Supplied {
    Supplied {
        preload: 20_000.0,
        forces,
        moments,
        clamp: 60_000.0,
        stress_thread: None,
        lower: None,
        lower_thread: None,
        clamps: None,
        opened: Some(0.0),
        shears: None,
    }
}

/// R8 divides M_SA by the section modulus of the waist, R9 by the one of
/// the thread.
#[test]
fn the_bending_of_a_model_acts_on_the_waist() {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = 0.0;
    let waist = 8.87;
    joint.fasteners[0].shank_length = 20.0;
    joint.fasteners[0].shank_sections = vec![ShankSection {
        length: 20.0,
        diameter: waist,
    }];
    let count = joint.bolts().len();
    let loads = supplied(vec![0.0; count], vec![5000.0; count]);
    let found = verify_supplied(&joint, 0, &loads).unwrap();
    let modulus = |diameter: f64| std::f64::consts::PI / 32.0 * diameter.powi(3);
    close(found.checks.bending, 5000.0 / modulus(waist));
    let thread = modulus(thread_of(&joint).stress_diameter());
    close(found.checks.amplitude, 5000.0 / thread / 2.0);
}

/// The bore takes its area and its section modulus from the thread in R9.
#[test]
fn a_bore_raises_the_alternating_stress() {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = 0.0;
    joint.fasteners[0].bore = Some(6.0);
    let found = verify(&joint).unwrap();
    let ring = thread_of(&joint).stress_area() - std::f64::consts::PI / 4.0 * 36.0;
    close(
        found.checks.amplitude,
        found.checks.additional_load / ring / 2.0,
    );
    let count = joint.bolts().len();
    let loads = supplied(vec![1000.0; count], vec![0.0; count]);
    let modelled = verify_supplied(&joint, 0, &loads).unwrap();
    close(modelled.checks.amplitude, 1000.0 / ring / 2.0);
}
