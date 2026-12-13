// MCalc - crates/mcalc-core/tests/stack.rs
// Tests of the clamped layers: materials, washers and counterbore.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::{Counterbore, JointKind};
use mcalc_core::calc::single::resilience::clamp_length;
use mcalc_core::calc::single::stack::{layers, Layer, Solid};
use mcalc_core::calc::single::verify;
use mcalc_core::fittings::Washer;
use mcalc_core::model::Joint;

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

fn solid(coefficient: f64) -> Solid {
    Solid {
        bearing: 16.6,
        hole: 13.5,
        outer: 30.0,
        tangent: 0.5,
        coefficient,
    }
}

#[test]
fn layers_run_from_the_head_downwards() {
    let mut joint = Joint::example();
    joint.bodies[0].material.modulus = 70_000.0;
    joint.fasteners[0].washer_head = Some(Washer::for_size(12.0, 900.0));
    let found = layers(&joint, &joint.fasteners[0]);
    let thicknesses: Vec<f64> = found.iter().map(|layer| layer.thickness).collect();
    assert_eq!(thicknesses, [2.5, 15.0, 20.0]);
    assert_eq!(found[2].modulus, 70_000.0);
    joint.assembly.joint_kind = JointKind::Tapped;
    assert_eq!(layers(&joint, &joint.fasteners[0]).len(), 2);
}

#[test]
fn a_counterbore_shortens_the_clamp_length() {
    let mut joint = Joint::example();
    assert_eq!(clamp_length(&joint, &joint.fasteners[0]), 35.0);
    joint.fasteners[0].counterbore = Some(Counterbore {
        depth: 6.0,
        diameter: 20.0,
    });
    assert_eq!(clamp_length(&joint, &joint.fasteners[0]), 29.0);
    let resilience = verify(&joint).unwrap().resilience;
    assert_eq!(resilience.clamp_length, 29.0);
}

#[test]
fn cutting_a_part_into_layers_of_one_modulus_changes_nothing() {
    for coefficient in [1.0, 2.0] {
        let solid = solid(coefficient);
        let whole = solid.resilience(&[Layer {
            thickness: 40.0,
            modulus: 205_000.0,
        }]);
        let cut: Vec<Layer> = [3.0, 9.0, 14.0, 8.0, 6.0]
            .iter()
            .map(|thickness| Layer {
                thickness: *thickness,
                modulus: 205_000.0,
            })
            .collect();
        assert_within(solid.resilience(&cut), whole, 1e-12);
    }
}

#[test]
fn every_layer_counts_with_its_own_modulus() {
    let solid = solid(1.0);
    let layer = |thickness: f64, modulus: f64| Layer { thickness, modulus };
    let steel = solid.resilience(&[layer(20.0, 200_000.0), layer(20.0, 200_000.0)]);
    let soft = solid.resilience(&[layer(20.0, 100_000.0), layer(20.0, 100_000.0)]);
    assert_within(soft, 2.0 * steel, 1e-12);
    // Head and nut side are alike, so each half carries half the resilience.
    let mixed = solid.resilience(&[layer(20.0, 200_000.0), layer(20.0, 100_000.0)]);
    assert_within(mixed, 1.5 * steel, 1e-12);
}

#[test]
fn a_tapped_thread_joint_has_its_cone_under_the_head_only() {
    use std::f64::consts::PI;
    let solid = solid(2.0);
    let layer = |thickness: f64, modulus: f64| Layer { thickness, modulus };
    // Cone height (30 - 16.6) / (2 * 0.5) = 13.4 mm, then a sleeve of 26.6 mm.
    let all = solid.resilience(&[layer(13.4, 200_000.0), layer(26.6, 100_000.0)]);
    let ratio: f64 = (16.6 + 13.5) * (30.0 - 13.5) / ((16.6 - 13.5) * (30.0 + 13.5));
    let cone = ratio.ln() / (200_000.0 * 13.5 * PI * 0.5);
    let sleeve = 4.0 * 26.6 / (100_000.0 * PI * (900.0 - 13.5 * 13.5));
    assert_within(all, cone + sleeve, 1e-12);
}

#[test]
fn a_soft_body_under_the_head_raises_the_parts_resilience() {
    let steel = verify(&Joint::example()).unwrap().resilience.parts;
    let mut joint = Joint::example();
    joint.bodies[1].material.modulus = 75_000.0;
    let mixed = verify(&joint).unwrap().resilience.parts;
    let mut soft = Joint::example();
    soft.bodies[0].material.modulus = 75_000.0;
    soft.bodies[1].material.modulus = 75_000.0;
    let aluminium = verify(&soft).unwrap().resilience.parts;
    assert!(steel < mixed && mixed < aluminium);
    assert_within(aluminium, steel * 205_000.0 / 75_000.0, 1e-12);
}
