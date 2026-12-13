// MCalc - crates/mcalc-fem/tests/tet_surface.rs
// The surface mesh of the free mesher is closed, outward, shared and graded.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{has_errors, validate};
use mcalc_fem::tet::check::{couplings, interface_mismatches};
use mcalc_fem::tet::quality::{closed, size_ratios, smallest_angle, volume};
use mcalc_fem::tet::{surface, Face, Grade, Part, Shell, Surface};

const SAMPLES: [&str; 5] = [
    "bolt-pattern",
    "bolt-row",
    "flange-circle",
    "vdi-2230-1-b1",
    "vdi-2230-1-b2",
];

fn sample(name: &str) -> Option<Joint> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join(format!("{name}.mcalc"))).ok()?;
    (!has_errors(&validate(&project.joint))).then_some(project.joint)
}

/// Volume of the stepped prism from its horizontal faces alone: the
/// projected area of every upper face times its height above the bottom.
/// Walls on circles join rims of different division, so the shell differs
/// from this prism by little. Also checks that upper and lower faces cover
/// the same plan area within that measure.
fn prism_volume(mesh: &Surface, shell: &Shell) -> f64 {
    let bottom = shell
        .triangles
        .iter()
        .flatten()
        .map(|point| mesh.points[*point][1])
        .fold(f64::MAX, f64::min);
    let projected = |triangle: &[usize; 3]| {
        let [a, b, c] = triangle.map(|point| mesh.points[point]);
        ((b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])).abs() / 2.0
    };
    let (mut volume, mut upper, mut lower) = (0.0, 0.0, 0.0);
    for (triangle, face) in shell.triangles.iter().zip(&shell.faces) {
        let area = projected(triangle);
        match face {
            Face::Top => {
                volume += area * (mesh.points[triangle[0]][1] - bottom);
                upper += area;
            }
            Face::Bottom => lower += area,
            Face::Wall => {}
        }
    }
    assert!(
        (upper - lower).abs() <= 1e-7 * upper,
        "{:?}: {upper} != {lower}",
        shell.part
    );
    volume
}

fn verify(name: &str, joint: &Joint, grade: Grade, segments: usize) {
    let mesh =
        surface(joint, grade, segments).unwrap_or_else(|finding| panic!("{name}: {finding:?}"));
    let mut ratios = size_ratios(&mesh);
    ratios.sort_by(f64::total_cmp);
    let largest = ratios.last().copied().unwrap_or(0.0);
    let angle = smallest_angle(&mesh);
    println!(
        "{name}: {} points, {:.3} s, angle {angle:.1}, size ratio {largest:.2}",
        mesh.points.len(),
        mesh.seconds
    );
    assert_eq!(
        mesh.shells
            .iter()
            .filter(|shell| matches!(shell.part, Part::Body(_)))
            .count(),
        joint.bodies.len()
    );
    for shell in &mesh.shells {
        assert!(closed(shell), "{name}: {:?} is not closed", shell.part);
        let found = volume(&mesh, shell);
        let expected = prism_volume(&mesh, shell);
        assert!(found > 0.0, "{name}: {:?} points inward", shell.part);
        let deviation = (found - expected).abs() / expected;
        println!(
            "  {:?}: volume {found:.1}, deviation {deviation:.2e}",
            shell.part
        );
        assert!(
            deviation < 2e-2,
            "{name}: {:?} {found} != {expected}",
            shell.part
        );
    }
    assert_eq!(
        interface_mismatches(&mesh, joint),
        0,
        "{name}: interfaces differ"
    );
    for (bolt, [head, nut, thread]) in couplings(&mesh, joint).into_iter().enumerate() {
        assert!(
            head > 0 && nut + thread > 0,
            "{name}: bolt {bolt} lacks a coupling ring"
        );
    }
    assert!(angle > 5.0, "{name}: angle {angle}");
    assert!(largest < 2.0, "{name}: size ratio {largest}");
}

#[test]
fn the_example_joints_get_closed_graded_shells() {
    verify("example", &Joint::example(), Grade::COARSE, 8);
    verify("example row", &Joint::example_row(), Grade::FINE, 16);
}

#[test]
fn every_valid_sample_gets_closed_graded_shells() {
    for name in SAMPLES {
        let Some(joint) = sample(name) else {
            println!("{name}: skipped, the joint is absent or does not validate");
            continue;
        };
        verify(name, &joint, Grade::COARSE, 8);
        verify(name, &joint, Grade::FINE, 16);
    }
}
