// BoltJointCheck - crates/bjc-fem/tests/solid_bolt.rs
// Tests of the mesh of a solid bolt on its own.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bolt is the M10 of the case `sleeve-joint` of tools/fem_reference:
//! socket head, shank 28 mm, clamp length 40 mm, nut M10. Its nut bearing
//! face is held and its head bearing face follows a reference point
//! rigidly, as between two rigid plates.

use std::path::PathBuf;

use bjc_core::calc::single::point::point;
use bjc_core::data::thread::{circle_area, lookup};
use bjc_core::fem::MeshLevel;
use bjc_core::fem_solid::{SolidSettings, ThreadDiameter};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_fem::element::{gradients, Elastic, POINTS};
use bjc_fem::solid_mesh::{solid_mesh, SolidMesh};
use bjc_fem::solid_shape::{shape, Seat, Shape};
use bjc_fem::{solve, Dof, Limits, Model};

const CLAMP: f64 = 40.0;

fn sleeve_joint() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("sleeve-joint.bjc")).expect("case file");
    let mut joint = project.joint;
    joint.fasteners[0].head_diameter = 14.0;
    joint.fasteners[0].nut.bearing_diameter = 14.0;
    joint
}

fn outline(joint: &Joint, settings: &SolidSettings) -> Shape {
    let fastener = &joint.fasteners[0];
    let thread = lookup(fastener.diameter, fastener.pitch).expect("thread");
    let seat = Seat {
        axis: [0.0, 0.0],
        turn: 0.0,
        head: CLAMP,
        nut: Some(0.0),
        engaged: None,
        cone: None,
    };
    shape(fastener, &thread, settings, MeshLevel::Coarse, seat).expect("outline")
}

fn volume(mesh: &SolidMesh) -> f64 {
    let mut total = 0.0;
    for element in &mesh.elements {
        let places = element.map(|node| mesh.nodes[node]);
        for point in POINTS {
            let (_, determinant) = gradients(&places, point).expect("positive volume");
            total += determinant / 24.0;
        }
    }
    total
}

/// The elements of the solid fill the outline: head, shank, free thread
/// and nut as cylinders. The cut pairs coincide.
#[test]
fn template_has_the_volume_of_its_outline() {
    let joint = sleeve_joint();
    let settings = SolidSettings::default();
    let shape = outline(&joint, &settings);
    let mesh = solid_mesh(&shape);
    let fastener = &joint.fasteners[0];
    let thread = lookup(fastener.diameter, fastener.pitch).expect("thread");
    let k = fastener.diameter;
    let m = bjc_core::data::parts::nut(10.0).expect("nut")[1];
    let expected = circle_area(14.0) * (k + m)
        + circle_area(10.0) * fastener.shank_length
        + circle_area(thread.d3) * (CLAMP - fastener.shank_length);
    let found = volume(&mesh);
    println!(
        "volume {found:.2}, outline {expected:.2}, nodes {}",
        mesh.nodes.len()
    );
    assert!(
        (found / expected - 1.0).abs() < 2e-3,
        "{found} against {expected}"
    );
    assert!(mesh.cut.len() >= 9);
    for [lower, upper] in &mesh.cut {
        let [a, b] = [mesh.nodes[*lower], mesh.nodes[*upper]];
        let distance = (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum::<f64>();
        assert!(distance.sqrt() < 1e-9);
    }
}

/// Corners of a tetrahedron, rounded to a micrometre and sorted, with z
/// mirrored where `mirror` says so.
fn corners(mesh: &SolidMesh, element: &[usize; 10], mirror: bool) -> Vec<[i64; 3]> {
    let sense = if mirror { -1.0 } else { 1.0 };
    let mut points: Vec<[i64; 3]> = element[..4]
        .iter()
        .map(|node| {
            let [x, y, z] = mesh.nodes[*node];
            [x, y, sense * z].map(|value| (value * 1e6).round() as i64)
        })
        .collect();
    points.sort_unstable();
    points
}

/// Mirrored at the plane through the axis and the first spoke, every
/// tetrahedron of the template is one of the template.
#[test]
fn template_is_mirror_symmetric_to_its_first_spoke() {
    let joint = sleeve_joint();
    let mesh = solid_mesh(&outline(&joint, &SolidSettings::default()));
    let mut plain = Vec::new();
    let mut mirrored = Vec::new();
    for element in &mesh.elements {
        plain.push(corners(&mesh, element, false));
        mirrored.push(corners(&mesh, element, true));
    }
    plain.sort_unstable();
    mirrored.sort_unstable();
    assert_eq!(plain, mirrored);
}

/// Stretch and rotation of the solid between rigid bearing faces under an
/// axial force and a bending moment at the head.
fn compliances(joint: &Joint, settings: &SolidSettings) -> [f64; 2] {
    let shape = outline(joint, settings);
    let mut mesh = solid_mesh(&shape);
    // The cut is closed: the elements below it take the twins above.
    let twin: std::collections::HashMap<usize, usize> =
        mesh.cut.iter().map(|[low, high]| (*low, *high)).collect();
    for element in &mut mesh.elements {
        *element = element.map(|node| *twin.get(&node).unwrap_or(&node));
    }
    let hole = joint.fasteners[0].hole_diameter / 2.0;
    let on = |height: f64| -> Vec<usize> {
        let at =
            |node: &&[f64; 3]| (node[1] - height).abs() < 1e-9 && node[0].hypot(node[2]) >= hole;
        let nodes = mesh.nodes.iter().enumerate();
        nodes
            .filter(|(_, node)| at(node))
            .map(|(index, _)| index)
            .collect()
    };
    let modulus = joint.fasteners[0].modulus_bolt;
    let material = Elastic {
        modulus,
        poisson: 0.3,
    };
    let held = on(0.0);
    let head = on(CLAMP);
    let mut found = [0.0; 2];
    for (slot, component) in [(0, 1), (1, 3)] {
        let mut model = Model::uniform(mesh.nodes.clone(), mesh.elements.clone(), material);
        for axis in 0..3 {
            model.hold(&held, axis, 0.0);
        }
        let reference = model.couple([0.0, CLAMP, 0.0], &head);
        let load = Dof::Reference {
            coupling: reference,
            component,
        };
        model.loads.push((load, 1000.0));
        let solution = solve(&model, &Limits::default()).expect("solution");
        found[slot] = solution.references[reference][component].abs() / 1000.0;
    }
    found
}

/// Between rigid bearing faces the solid with the core diameter in the
/// free thread is stiffer than the bolt of VDI 2230 Blatt 1, whose head,
/// engaged thread and nut add the substitute lengths 0.4 d, 0.5 d and
/// 0.4 d; the free length of the solid follows E A of its sections.
#[test]
fn solid_bolt_stretches_and_bends_as_its_sections() {
    let joint = sleeve_joint();
    let known = point(&joint, 0).expect("bolting point").resilience;
    let pieces = known.pieces;
    let free = pieces.shank.resilience() + pieces.thread.resilience();
    let free_bending = pieces.shank.bending() + pieces.thread.bending();
    let [axial, bending] = compliances(&joint, &SolidSettings::default());
    println!(
        "solid: delta {axial:.4e} mm/N, beta {bending:.4e} 1/(N mm); Blatt 1: delta_S {:.4e}, beta_S {:.4e}; free length {free:.4e}, {free_bending:.4e}",
        known.bolt,
        pieces.bending()
    );
    assert!(axial > free && axial < known.bolt, "{axial}");
    assert!(
        bending > free_bending && bending < pieces.bending(),
        "{bending}"
    );
    let nominal = SolidSettings {
        thread: ThreadDiameter::Nominal,
        ..SolidSettings::default()
    };
    let [stiff, _] = compliances(&joint, &nominal);
    assert!(stiff < axial);
}

/// The shank of a fitted bolt fills its hole.
#[test]
fn a_fitted_bolt_has_the_shank_of_its_hole() {
    let mut joint = sleeve_joint();
    let plain = outline(&joint, &SolidSettings::default());
    let hole = joint.fasteners[0].hole_diameter / 2.0;
    joint.fasteners[0].fitted = true;
    let fitted = outline(&joint, &SolidSettings::default());
    let widest = |shape: &Shape| {
        let layer = shape
            .levels
            .iter()
            .position(|level| *level >= shape.levels[shape.high]);
        shape.radii[shape.reach[layer.expect("layer")] - 1]
    };
    assert!(widest(&plain) < hole);
    assert!((widest(&fitted) - hole).abs() < 1e-9);
}
