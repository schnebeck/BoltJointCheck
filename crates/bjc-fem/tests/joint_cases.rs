// BoltJointCheck - crates/bjc-fem/tests/joint_cases.rs
// Meshed bodies under load: a sleeve against its closed form and a mesh comparison.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;
use std::path::PathBuf;

use bjc_core::material::Material;
use bjc_core::model::{Body, Joint, ShapeKind};
use bjc_core::project::Project;
use bjc_fem::outline::area;
use bjc_fem::{joint_model, mesh_joint, solve, Dof, Limits, Mesh, MeshSettings};

const OUTER: f64 = 20.0;
const BORE: f64 = 10.0;
const LENGTH: f64 = 30.0;

fn sleeve() -> Joint {
    let mut joint = Joint::default();
    joint.bodies.push(Body {
        name: "sleeve".to_string(),
        shape: ShapeKind::Ring,
        size_a: OUTER,
        size_b: BORE,
        x: 0.0,
        z: 0.0,
        thickness: LENGTH,
        material: Material::steel(),
        adjoining: None,
        groove: None,
        temperature: bjc_core::model::ROOM_TEMPERATURE,
        modulus_hot: None,
        hot: Default::default(),
    });
    joint
}

fn sleeve_mesh(divisions: f64) -> (Joint, Mesh) {
    let joint = sleeve();
    let settings = MeshSettings::for_joint(&joint, divisions, 12);
    let mesh = mesh_joint(&joint, &settings).expect("sleeve mesh");
    (joint, mesh)
}

/// Resilience of the sleeve with true circles: 4 l / (E pi (D^2 - d^2)).
fn closed_form(modulus: f64) -> f64 {
    4.0 * LENGTH / (modulus * PI * (OUTER * OUTER - BORE * BORE))
}

#[test]
fn a_sleeve_between_smooth_plates_has_the_resilience_of_its_cross_section() {
    for divisions in [4.0, 8.0] {
        let (joint, mesh) = sleeve_mesh(divisions);
        let modulus = joint.bodies[0].material.modulus;
        let mut model = joint_model(&mesh, &joint);
        let faces = &mesh.faces[0];
        let squeeze = 0.01;
        model.hold(&faces.bottom, 1, 0.0);
        model.hold(&faces.top, 1, -squeeze);
        let first = faces.bottom[0];
        let apart =
            |node: &&usize| (mesh.nodes[**node][0] - mesh.nodes[first][0]).abs() > BORE / 4.0;
        let second = *faces.bottom.iter().find(apart).expect("second node");
        model.hold(&[first], 0, 0.0);
        model.hold(&[first, second], 2, 0.0);
        let solution = solve(&model, &Limits::default()).expect("solution");
        let force: f64 = solution.reactions[..faces.bottom.len()].iter().sum();
        let found = squeeze / force;
        let region = &mesh.frame.regions[0];
        let section = area(&region.outer) - region.bore.as_ref().map_or(0.0, |bore| bore.area());
        let of_polygons = LENGTH / (modulus * section);
        println!(
            "sleeve, {} nodes: resilience {found:.6e} mm/N, closed form {:.6e}, deviation {:.3} %, against the polygon section {:.2e}",
            mesh.report.nodes,
            closed_form(modulus),
            (found / closed_form(modulus) - 1.0) * 100.0,
            found / of_polygons - 1.0
        );
        assert!((found / of_polygons - 1.0).abs() < 1e-9);
        assert!((found / closed_form(modulus) - 1.0).abs() < 1e-9);
    }
}

#[test]
fn every_body_brings_its_own_poisson_ratio() {
    let (mut joint, mesh) = sleeve_mesh(4.0);
    joint.bodies[0].material.poisson = 0.26;
    let model = joint_model(&mesh, &joint);
    assert_eq!(model.materials[0].poisson, 0.26);
}

#[test]
fn a_sleeve_between_bonded_rigid_plates_is_slightly_stiffer() {
    let (joint, mesh) = sleeve_mesh(8.0);
    let modulus = joint.bodies[0].material.modulus;
    let mut model = joint_model(&mesh, &joint);
    let base = model.couple([0.0, -LENGTH, 0.0], &mesh.faces[0].bottom);
    let plate = model.couple([0.0, 0.0, 0.0], &mesh.faces[0].top);
    for component in 0..6 {
        model.supports.push((
            Dof::Reference {
                coupling: base,
                component,
            },
            0.0,
        ));
    }
    let force = 10_000.0;
    model.loads.push((
        Dof::Reference {
            coupling: plate,
            component: 1,
        },
        -force,
    ));
    let solution = solve(&model, &Limits::default()).expect("solution");
    let found = -solution.references[plate][1] / force;
    let reaction = solution.reactions[1];
    println!(
        "bonded sleeve: resilience {found:.6e} mm/N, closed form {:.6e}, deviation {:.2} %",
        closed_form(modulus),
        (found / closed_form(modulus) - 1.0) * 100.0
    );
    assert!((reaction - force).abs() < 1e-6 * force);
    assert!(found < closed_form(modulus) * 1.03);
    assert!(found > closed_form(modulus) * 0.90);
}

#[test]
fn the_resilience_under_a_bolt_head_changes_little_with_a_finer_mesh() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let joint = Project::load(&folder.join("flange-circle.bjc"))
        .expect("flange sample")
        .joint;
    let mut found = Vec::new();
    for settings in [MeshSettings::coarse(&joint), MeshSettings::fine(&joint)] {
        let mesh = mesh_joint(&joint, &settings).expect("mesh");
        let cover = &mesh.bodies[1];
        let mut model = joint_model(&mesh, &joint);
        model.elements = mesh.elements[cover.elements.clone()].to_vec();
        model.element_material = vec![1; cover.elements.len()];
        for axis in 0..3 {
            model.hold(&mesh.faces[1].bottom, axis, 0.0);
        }
        let center = mesh.frame.bolts[0].hole.center;
        let head = model.couple(
            [center[0], *cover.levels.last().expect("top"), center[1]],
            &mesh.bolts[0].head,
        );
        let force = 10_000.0;
        model.loads.push((
            Dof::Reference {
                coupling: head,
                component: 1,
            },
            -force,
        ));
        let solution = solve(&model, &Limits::default()).expect("solution");
        let resilience = -solution.references[head][1] / force;
        println!(
            "cover under one head: {} unknowns, resilience {resilience:.4e} mm/N, factorisation {:.2} s",
            solution.stats.unknowns, solution.stats.factor_seconds
        );
        found.push(resilience);
    }
    let change = found[1] / found[0] - 1.0;
    println!(
        "change from the coarse to the fine mesh: {:.2} %",
        change * 100.0
    );
    assert!(change > 0.0, "a finer mesh is softer");
    assert!(change < 0.15);
}
