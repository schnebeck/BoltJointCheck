// MCalc - crates/mcalc-core/tests/countersunk_data.rs
// Tests of the tables and of the cone geometry of countersunk heads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use mcalc_core::assembly::{HeadKind, StrengthClass};
use mcalc_core::countersunk::Countersunk;
use mcalc_core::data::countersunk::{breaking_force, countersink, head, sizes};
use mcalc_core::data::fastener::hole_medium;
use mcalc_core::fastener::Fastener;

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0),
        "expected {expected}, got {actual}"
    );
}

/// DIN EN ISO 10642:2026-06, Tables 1 to 3, read at the first, a middle
/// and the last size.
#[test]
fn head_sizes_follow_iso_10642() {
    assert_eq!(head(3.0), Some([6.72, 5.81, 5.54, 1.86, 3.30]));
    assert_eq!(head(10.0), Some([22.40, 20.69, 19.22, 6.20, 10.62]));
    assert_eq!(head(20.0), Some([40.32, 36.75, 35.40, 10.16, 22.00]));
    assert_eq!(head(6.0), Some([13.44, 12.16, 11.34, 3.72, 6.60]));
    assert_eq!(head(2.0), None);
    assert_eq!(head(24.0), None);
}

/// DIN 74-1:2000-11, Table 3, form F; its hole d_1 is the medium clearance
/// hole of DIN EN 20273 for every size.
#[test]
fn countersinks_follow_din_74_form_f() {
    assert_eq!(countersink(3.0), Some([3.4, 7.5, 1.8]));
    assert_eq!(countersink(10.0), Some([11.0, 23.5, 6.0]));
    assert_eq!(countersink(20.0), Some([22.0, 41.5, 9.5]));
    for d in sizes() {
        let [hole, sink, _] = countersink(d).expect("countersink");
        assert_eq!(hole_medium(d), Some(hole), "M{d}");
        let theoretical = head(d).expect("head")[0];
        assert!(sink > theoretical, "M{d}: the head sinks below the surface");
    }
}

/// DIN EN ISO 10642:2026-06, Table 5, with the corrected value M3 / 12.9.
#[test]
fn breaking_forces_follow_table_5() {
    assert_eq!(breaking_force(StrengthClass::Class88, 3.0), Some(3_220.0));
    assert_eq!(breaking_force(StrengthClass::Class129, 3.0), Some(4_910.0));
    assert_eq!(
        breaking_force(StrengthClass::Class109, 10.0),
        Some(48_300.0)
    );
    assert_eq!(breaking_force(StrengthClass::Class88, 14.0), Some(73_900.0));
    assert_eq!(
        breaking_force(StrengthClass::Class129, 20.0),
        Some(239_000.0)
    );
    assert_eq!(breaking_force(StrengthClass::Class88, 24.0), None);
}

/// Cone of M10 by hand: hole 11, countersink 23.5, head 19.22 actual min.
#[test]
fn the_cone_of_m10_has_its_hand_values() {
    let cone = Countersunk::standard(10.0).expect("M10").cone(11.0);
    near(cone.inner, 11.0);
    near(cone.outer, 19.22);
    near(cone.bearing_diameter(), 15.11);
    near(cone.depth(), 6.25);
    near(cone.bearing_depths()[0], 2.14);
    near(cone.bearing_depths()[1], 6.25);
    near(cone.bearing_depth(), 4.195);
    near(cone.head_top, 0.55);
    near(
        cone.projected_area(),
        PI / 4.0 * (19.22 * 19.22 - 11.0 * 11.0),
    );
    near(cone.friction_factor(), 2.0_f64.sqrt());
    let frustum = PI * 6.25 / 3.0 * (11.75 * 11.75 + 11.75 * 5.5 + 5.5 * 5.5);
    near(cone.removed_volume(), frustum - PI * 5.5 * 5.5 * 6.25);
}

/// The transition D_a bounds the bearing ring where it exceeds the hole.
#[test]
fn the_larger_of_hole_and_transition_bounds_the_ring() {
    let head = Countersunk::standard(10.0).expect("M10");
    near(head.cone(10.5).inner, 10.62);
    near(head.cone(11.0).inner, 11.0);
}

#[test]
fn standard_sizes_fill_head_and_countersink() {
    let mut fastener = Fastener {
        diameter: 10.0,
        pitch: 1.5,
        head_kind: HeadKind::Countersunk,
        ..Fastener::example()
    };
    assert!(fastener.apply_standard_sizes());
    assert_eq!(fastener.countersunk, Countersunk::standard(10.0));
    near(fastener.hole_diameter, 11.0);
    near(fastener.head_diameter, 15.11);
    near(fastener.bearing_diameter(), 15.11);
    near(fastener.sunk_depth(), 4.195);
    fastener.bolt_length = 30.0;
    near(fastener.length_below_bearing(), 30.0 - (4.195 - 0.55));
    fastener.diameter = 24.0;
    assert!(fastener.standard_sizes().is_none());
}
