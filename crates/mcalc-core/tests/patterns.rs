// MCalc - crates/mcalc-core/tests/patterns.rs
// Tests of the bolt patterns: positions and names of their bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::CalcKind;
use mcalc_core::model::{Joint, Layout, Pattern};
use mcalc_core::project::Project;

fn pattern(layout: Layout) -> Pattern {
    Pattern {
        name: "K".to_string(),
        x: 10.0,
        z: -5.0,
        fastener: 0,
        layout,
    }
}

fn assert_near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn a_single_bolt_keeps_the_name_of_its_pattern() {
    let bolts = Pattern::single("S7", 3.0, 4.0).bolts(&[]);
    assert_eq!(bolts.len(), 1);
    assert_eq!(bolts[0].name, "S7");
    assert_eq!([bolts[0].x, bolts[0].z], [3.0, 4.0]);
}

#[test]
fn a_circle_spreads_its_bolts_evenly_from_the_start_angle() {
    let bolts = pattern(Layout::Circle {
        count: 8,
        diameter: 180.0,
        angle: 0.0,
    })
    .bolts(&[]);
    assert_eq!(bolts.len(), 8);
    assert_eq!(bolts[0].name, "K-1");
    assert_eq!(bolts[7].name, "K-8");
    assert_near(bolts[0].x, 100.0);
    assert_near(bolts[0].z, -5.0);
    // The second bolt lies at 45 degrees towards z.
    assert_near(bolts[1].x, 10.0 + 90.0 * 0.5f64.sqrt());
    assert_near(bolts[1].z, -5.0 + 90.0 * 0.5f64.sqrt());
    assert_near(bolts[2].x, 10.0);
    assert_near(bolts[2].z, 85.0);
    let turned = pattern(Layout::Circle {
        count: 4,
        diameter: 40.0,
        angle: 90.0,
    })
    .bolts(&[]);
    assert_near(turned[0].x, 10.0);
    assert_near(turned[0].z, 15.0);
}

#[test]
fn a_line_runs_from_the_reference_point_along_its_angle() {
    let bolts = pattern(Layout::Line {
        count: 3,
        spacing: 25.0,
        angle: 90.0,
    })
    .bolts(&[]);
    let places: Vec<[f64; 2]> = bolts.iter().map(|bolt| [bolt.x, bolt.z]).collect();
    for (place, expected) in places
        .iter()
        .zip([[10.0, -5.0], [10.0, 20.0], [10.0, 45.0]])
    {
        assert_near(place[0], expected[0]);
        assert_near(place[1], expected[1]);
    }
}

#[test]
fn a_grid_fills_rows_along_x_and_columns_along_z() {
    let bolts = pattern(Layout::Grid {
        count_x: 2,
        count_z: 3,
        spacing_x: 40.0,
        spacing_z: 30.0,
    })
    .bolts(&[]);
    assert_eq!(bolts.len(), 6);
    assert_eq!([bolts[0].x, bolts[0].z], [10.0, -5.0]);
    assert_eq!([bolts[2].x, bolts[2].z], [10.0, 55.0]);
    assert_eq!([bolts[5].x, bolts[5].z], [50.0, 55.0]);
    assert_eq!(bolts[5].name, "K-6");
}

#[test]
fn the_joint_lists_the_bolts_of_all_patterns_in_order() {
    let mut joint = Joint::example();
    joint.patterns.push(pattern(Layout::Circle {
        count: 3,
        diameter: 20.0,
        angle: 0.0,
    }));
    let names: Vec<String> = joint.bolts().into_iter().map(|bolt| bolt.name).collect();
    assert_eq!(names, ["S1", "S2", "S3", "S4", "K-1", "K-2", "K-3"]);
}

/// The joint with every pattern replaced by its single bolts.
fn as_singles(joint: &Joint) -> Joint {
    let patterns = joint.patterns.iter().flat_map(Pattern::singles).collect();
    Joint {
        patterns,
        ..joint.clone()
    }
}

/// A pattern is only a short way to write its bolts: every calculation
/// gives the same tables for the pattern and for the single bolts.
#[test]
fn patterns_and_their_single_bolts_calculate_alike() {
    let circle = include_str!("../../../samples/flange-circle.mcalc");
    let line = include_str!("../../../samples/bolt-row.mcalc");
    let mut grid = Joint::example();
    grid.patterns = vec![Pattern {
        layout: Layout::Grid {
            count_x: 2,
            count_z: 2,
            spacing_x: 80.0,
            spacing_z: 150.0,
        },
        ..Pattern::single("G", -40.0, -75.0)
    }];
    let joints = [
        Project::from_text(circle).expect("sample").joint,
        Project::from_text(line).expect("sample").joint,
        grid,
    ];
    for joint in &joints {
        let singles = as_singles(joint);
        assert!(singles.patterns.len() > 1);
        assert!(singles
            .patterns
            .iter()
            .all(|row| row.layout == Layout::Single));
        assert_eq!(singles.bolts(), joint.bolts());
        for kind in CalcKind::ALL {
            assert_eq!(kind.run(&singles), kind.run(joint), "{kind:?}");
        }
    }
}
