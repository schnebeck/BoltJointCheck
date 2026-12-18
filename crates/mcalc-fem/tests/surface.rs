// MCalc - crates/mcalc-fem/tests/surface.rs
// The outer surface of the mesh that the result carries for display.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The case `solid-plates` of tools/fem_reference: two round plates of
//! 120 mm, 15 and 20 mm thick, with the hole 13.5 mm, under one solid bolt
//! M12. The surface of every part is closed, its triangles face outwards,
//! so that they enclose the volume of the plate, and the stresses are
//! finite in both steps. The points of the interface carry its state:
//! closed with a pressure around the bolt under the preload, all in the
//! plane of the interface; the largest value, a mean over neighbouring
//! nodes, stays near the largest pressure of a pair. Held as a beam, the bolt comes as a rod.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::path::PathBuf;

use mcalc_core::project::Project;
use mcalc_fem::result::Analysis;
use mcalc_fem::surface::{Contact, Part, Surface};
use mcalc_fem::{analyse, BoltMode, Options};

/// Thickness of the plates, from the first.
const PLATES: [f64; 2] = [15.0, 20.0];

fn surface() -> Surface {
    analysed(BoltMode::Solid).surface
}

fn analysed(mode: BoltMode) -> Analysis {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let joint = Project::load(&folder.join("solid-plates.mcalc"))
        .expect("case file")
        .joint;
    let options = Options {
        mode,
        ..Options::default()
    };
    analyse(&joint, &options).unwrap_or_else(|finding| panic!("{finding:?}"))
}

/// Volume enclosed by the triangles of `part`, after the divergence theorem.
fn volume(surface: &Surface, part: Part) -> f64 {
    let place = |point: u32| surface.points[point as usize].map(f64::from);
    let mut total = 0.0;
    for (triangle, owner) in surface.triangles.iter().zip(&surface.parts) {
        if *owner != part {
            continue;
        }
        let [a, b, c] = triangle.map(place);
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        total += (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]) / 6.0;
    }
    total
}

#[test]
fn every_part_is_closed_and_encloses_its_volume() {
    let surface = surface();
    let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
    for triangle in &surface.triangles {
        for side in 0..3 {
            let [a, b] = [triangle[side], triangle[(side + 1) % 3]];
            *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
        }
    }
    assert!(
        edges.values().all(|count| *count == 0),
        "open or turned edges"
    );
    for (index, thickness) in PLATES.iter().enumerate() {
        let expected = PI * (60.0f64.powi(2) - 6.75f64.powi(2)) * thickness;
        let found = volume(&surface, Part::Body(index));
        println!("plate {index}: volume {found:.0} mm^3, expected {expected:.0} mm^3");
        assert!((found / expected - 1.0).abs() < 0.01, "{found} {expected}");
    }
    assert!(volume(&surface, Part::Bolt(0)) > 0.0);
    println!(
        "{} points, {} triangles",
        surface.points.len(),
        surface.triangles.len()
    );
}

#[test]
fn stresses_are_finite_in_both_steps() {
    let surface = surface();
    for step in 0..2 {
        assert_eq!(surface.stresses[step].len(), surface.points.len());
        assert_eq!(surface.moves[step].len(), surface.points.len());
        assert!(surface.stresses[step]
            .iter()
            .all(|value| value.is_finite() && *value >= 0.0));
    }
    let largest = |step: usize| {
        surface.stresses[step]
            .iter()
            .copied()
            .fold(0.0f32, f32::max)
    };
    println!(
        "largest stress {:.0} / {:.0} N/mm^2",
        largest(0),
        largest(1)
    );
    assert!(largest(0) > 100.0);
}

#[test]
fn interface_points_carry_their_state() {
    let analysis = analysed(BoltMode::Solid);
    let surface = &analysis.surface;
    let pair_largest = analysis.interfaces[0].pressure_max as f32;
    let contacts = &surface.contacts[0];
    assert_eq!(contacts.len(), surface.points.len());
    let mut closed = 0;
    let mut open = 0;
    let mut largest = 0.0f32;
    for (contact, point) in contacts.iter().zip(&surface.points) {
        match contact {
            Contact::None => continue,
            Contact::Open => open += 1,
            Contact::Sticking(pressure) | Contact::Sliding(pressure) => {
                closed += 1;
                largest = largest.max(*pressure);
            }
        }
        assert!(
            point[1].abs() < 1e-3,
            "interface point off its plane: {point:?}"
        );
    }
    println!(
        "interface points: {closed} closed, {open} open, largest pressure {largest:.0} N/mm^2, \
         of a pair {pair_largest:.0} N/mm^2"
    );
    assert!(closed > 0);
    assert!(largest > 0.5 * pair_largest && largest <= pair_largest);
    assert!(surface.rods.is_empty());
}

#[test]
fn beam_bolt_comes_as_a_rod() {
    let surface = analysed(BoltMode::default()).surface;
    assert_eq!(surface.rods.len(), 1);
    let rod = &surface.rods[0];
    assert!(rod.ends[0][1] < rod.ends[1][1]);
    // The preload presses the plates together, so head and foot, which
    // bear on them, come closer.
    let change = rod.moves[0][1][1] - rod.moves[0][0][1];
    println!(
        "rod from {:?} to {:?}, change of length under preload {change:.4} mm",
        rod.ends[0], rod.ends[1]
    );
    assert!(change < 0.0);
}
