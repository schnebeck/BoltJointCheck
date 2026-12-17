// MCalc - crates/mcalc-fem/tests/free_plates.rs
// Plate resilience of free plates against the solid model of tools/fem_reference.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The case `free-plates` of tools/fem_reference: two round steel plates,
//! 15 and 20 mm thick, under one through bolt M12 in a hole of 13.5 mm with
//! d_W = 16.6 mm. `check_plates.py` solves the same plates, free, with
//! quadratic tetrahedra of 0.5 mm at the bearing rings: delta_P in 1e-6
//! mm/N is 0.693 under even pressure on the rings and 0.549 through rigid
//! rings at D_A = 120 mm, 0.741 under even pressure at D_A = 40 mm and
//! 0.662 with a chamfer of d_ha = 15 mm at D_A = 120 mm. The coarse mesh of
//! the kernel meets the even pressure, the distributing coupling, within
//! a few per cent; the rigid coupling keeps the plates a little stiffer.

use std::path::PathBuf;

use mcalc_core::fem::HeadCoupling;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Options};

/// Largest deviation from the reference with the distributing coupling.
const SPREAD_SHARE: f64 = 0.03;
/// Range of the deviation with the rigid coupling.
const RIGID_SHARE: [f64; 2] = [-0.08, 0.0];

fn plates(outer: f64, chamfer: Option<f64>, coupling: HeadCoupling) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("free-plates.mcalc")).expect("case file");
    let mut joint = project.joint;
    for body in &mut joint.bodies {
        body.size_a = outer;
    }
    let fastener = &mut joint.fasteners[0];
    fastener.outer_diameter = outer;
    fastener.base_diameter = outer;
    fastener.chamfer = chamfer;
    joint.fem.coupling = coupling;
    joint
}

fn deviation(joint: &Joint, reference: f64, label: &str) -> f64 {
    let analysis =
        analyse(joint, &Options::default()).unwrap_or_else(|finding| panic!("{finding:?}"));
    let found = analysis.types[0].parts_model;
    let off = found / (reference * 1e-6) - 1.0;
    println!(
        "{label}: delta_P {:.4e} mm/N, reference {reference:.3}e-6 mm/N, {:+.1} %",
        found,
        100.0 * off
    );
    off
}

#[test]
fn distributing_coupling_meets_free_plates() {
    let cases = [
        (120.0, None, 0.693, "D_A 120"),
        (40.0, None, 0.741, "D_A 40"),
        (120.0, Some(15.0), 0.662, "D_A 120, d_ha 15"),
    ];
    for (outer, chamfer, reference, label) in cases {
        let joint = plates(outer, chamfer, HeadCoupling::Distributing);
        let off = deviation(&joint, reference, label);
        assert!(off.abs() < SPREAD_SHARE, "{label}: {off:+.3}");
    }
}

#[test]
fn rigid_coupling_keeps_free_plates_a_little_stiffer() {
    let joint = plates(120.0, None, HeadCoupling::Rigid);
    let off = deviation(&joint, 0.549, "D_A 120, rigid");
    assert!(off > RIGID_SHARE[0] && off < RIGID_SHARE[1], "{off:+.3}");
}
