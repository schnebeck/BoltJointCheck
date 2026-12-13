// MCalc - crates/mcalc-core/tests/fastener.rs
// Tests of the tables for clearance holes and head bearing diameters.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::HeadKind;
use mcalc_core::data::fastener::{bearing_diameter, head_height, hole_medium};
use mcalc_core::data::thread;
use mcalc_core::fastener::Fastener;

const SIZES: [f64; 9] = [4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 24.0];

#[test]
fn table_values_of_m12() {
    assert_eq!(hole_medium(12.0), Some(13.5));
    assert_eq!(bearing_diameter(HeadKind::Hexagon, 12.0), Some(16.63));
    assert_eq!(bearing_diameter(HeadKind::Socket, 12.0), Some(17.23));
}

#[test]
fn hexagon_grade_changes_above_m24() {
    assert_eq!(bearing_diameter(HeadKind::Hexagon, 24.0), Some(33.61));
    assert_eq!(bearing_diameter(HeadKind::Hexagon, 30.0), Some(42.75));
    assert_eq!(bearing_diameter(HeadKind::Hexagon, 14.0), Some(19.64));
}

/// Head heights k, nominal size, of DIN EN ISO 4014:2022-10, Tables 1 to 6.
#[test]
fn hexagon_head_heights_follow_the_standard() {
    let listed = [
        (1.6, 1.1),
        (5.0, 3.5),
        (12.0, 7.5),
        (14.0, 8.8),
        (24.0, 15.0),
        (27.0, 17.0),
        (30.0, 18.7),
        (64.0, 40.0),
    ];
    for (d, k) in listed {
        assert_eq!(head_height(HeadKind::Hexagon, d), Some(k), "M{d}");
    }
    assert_eq!(head_height(HeadKind::Socket, 12.0), Some(12.0));
    assert_eq!(head_height(HeadKind::Hexagon, 15.0), None);
    assert_eq!(head_height(HeadKind::Countersunk, 12.0), None);
}

#[test]
fn unknown_sizes_have_no_value() {
    assert_eq!(hole_medium(11.0), None);
    assert_eq!(bearing_diameter(HeadKind::Hexagon, 15.0), None);
    assert_eq!(bearing_diameter(HeadKind::Socket, 68.0), None);
}

#[test]
fn bearing_face_reaches_beyond_the_hole() {
    for d in SIZES {
        let hole = hole_medium(d).expect("hole");
        assert!(hole > d);
        assert!(thread::coarse(d).is_some());
        for head in [HeadKind::Hexagon, HeadKind::Socket] {
            let bearing = bearing_diameter(head, d).expect("bearing diameter");
            assert!(bearing > hole, "d = {d}");
        }
        assert_eq!(bearing_diameter(HeadKind::Countersunk, d), None);
    }
}

#[test]
fn a_fastener_type_takes_the_standard_sizes() {
    let mut fastener = Fastener::example();
    fastener.head_kind = HeadKind::Socket;
    fastener.diameter = 16.0;
    assert!(fastener.apply_standard_sizes());
    assert_eq!(fastener.head_diameter, 23.17);
    assert_eq!(fastener.hole_diameter, 17.5);
}

#[test]
fn a_fastener_type_stays_unchanged_without_table_entry() {
    let mut fastener = Fastener::example();
    fastener.diameter = 13.0;
    let before = fastener.clone();
    assert!(!fastener.apply_standard_sizes());
    assert_eq!(fastener, before);
}

/// Stress cross sections A_S of fine threads as listed in DIN 13-28.
#[test]
fn fine_threads_give_the_stress_areas_of_the_standard() {
    let listed = [
        (8.0, 1.0, 39.2),
        (10.0, 1.25, 61.2),
        (10.0, 1.0, 64.5),
        (12.0, 1.5, 88.1),
        (12.0, 1.25, 92.1),
        (16.0, 1.5, 167.0),
        (20.0, 1.5, 272.0),
        (24.0, 2.0, 384.0),
    ];
    for (d, pitch, area) in listed {
        let thread = thread::lookup(d, pitch).expect("fine thread");
        let deviation = (thread.stress_area() - area).abs() / area;
        assert!(deviation < 2e-3, "M{d}x{pitch}: {}", thread.stress_area());
    }
}

#[test]
fn fine_thread_diameters_agree_with_the_thread_standard() {
    // d_2 and d_3 of M8x1 and M12x1.25 in DIN 13-5, of M24x2 in DIN 13-7.
    let listed = [
        (8.0, 1.0, 7.350, 6.773),
        (12.0, 1.25, 11.188, 10.466),
        (24.0, 2.0, 22.701, 21.546),
    ];
    for (d, pitch, d2, d3) in listed {
        let thread = thread::fine(d, pitch).expect("fine thread");
        assert_eq!((thread.d2, thread.d3), (d2, d3));
    }
}

#[test]
fn lookup_tells_coarse_fine_and_unknown_threads() {
    assert_eq!(thread::lookup(12.0, 1.75), thread::coarse(12.0));
    assert_eq!(thread::lookup(12.0, 1.5), thread::fine(12.0, 1.5));
    assert!(thread::lookup(12.0, 1.0).is_none());
    assert!(thread::lookup(13.0, 1.75).is_none());
    assert_eq!(thread::pitches(12.0), vec![1.75, 1.5, 1.25]);
    assert_eq!(thread::pitches(5.0), vec![0.8]);
    assert!(thread::pitches(13.0).is_empty());
    assert!(thread::sizes().all(|d| !thread::pitches(d).is_empty()));
}
