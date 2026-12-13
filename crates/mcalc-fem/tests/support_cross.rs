// MCalc - crates/mcalc-fem/tests/support_cross.rs
// The held face with its cross-section held or free: kinematics and results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! One body of a sample is held at a face and loaded through another face
//! by a force and two moments. With the cross-section free the held nodes
//! must keep exactly the directions the support holds and move along the
//! others; no face kind may leave a rigid body mode.

use std::path::PathBuf;

use mcalc_core::fem::{BodyFace, CrossSection, Face};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::element::Elastic;
use mcalc_fem::mesh::BodyFaces;
use mcalc_fem::{analyse, mesh_joint, solve, support, Dof, Limits, MeshSettings, Model, Options};

/// Share of the largest displacement below which a held direction counts as zero.
const HELD: f64 = 1e-9;
/// Share of the largest displacement a free direction must reach somewhere.
const MOVES: f64 = 1e-3;

fn sample(name: &str) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    Project::load(&folder.join(name))
        .expect("sample file")
        .joint
}

fn nodes(faces: &BodyFaces, face: Face) -> &[usize] {
    match face {
        Face::Bottom => &faces.bottom,
        Face::Top => &faces.top,
        Face::Outer => &faces.outer,
        Face::End => &faces.end,
        Face::AdjoiningOuter => &faces.adjoining_outer,
        Face::AdjoiningInner => &faces.adjoining_inner,
    }
}

/// Displacements of the held nodes and the largest displacement of the body.
fn run(joint: &Joint, held: BodyFace, loaded: Face, cut: CrossSection) -> (Vec<[f64; 6]>, f64) {
    let mesh = mesh_joint(joint, &MeshSettings::coarse(joint)).expect("mesh");
    let part = &mesh.bodies[held.body];
    let material = Elastic {
        modulus: joint.bodies[held.body].material.modulus,
        poisson: 0.3,
    };
    let elements = mesh.elements[part.elements.clone()].to_vec();
    let mut model = Model::uniform(mesh.nodes.clone(), elements, material);
    let faces = &mesh.faces[held.body];
    let fixed = nodes(faces, held.face).to_vec();
    assert!(!fixed.is_empty(), "no nodes on {held:?}");
    support::hold(&mut model, joint, held, &fixed, cut).expect("support");
    let driven: Vec<usize> = nodes(faces, loaded)
        .iter()
        .copied()
        .filter(|node| !fixed.contains(node))
        .collect();
    let body = &joint.bodies[held.body];
    let coupling = model.couple([body.x, 0.0, body.z], &driven);
    for (component, value) in [(1, -1000.0), (3, 2.0e5), (4, 1.0e5)] {
        model.loads.push((
            Dof::Reference {
                coupling,
                component,
            },
            value,
        ));
    }
    let solution = solve(&model, &Limits::default()).expect("no rigid body mode");
    let largest = solution
        .moves
        .iter()
        .flatten()
        .fold(0.0_f64, |most, value| most.max(value.abs()));
    assert!(
        largest.is_finite() && largest < 1.0,
        "largest move {largest} mm"
    );
    let with_place = |node: &usize| {
        let [x, y, z] = mesh.nodes[*node];
        let [u, v, w] = solution.moves[*node];
        [x, y, z, u, v, w]
    };
    (fixed.iter().map(with_place).collect(), largest)
}

/// Largest radial, axial and circumferential displacement about `center`.
fn round_parts(moved: &[[f64; 6]], center: [f64; 2]) -> [f64; 3] {
    let mut most = [0.0_f64; 3];
    for [x, _, z, u, v, w] in moved {
        let [dx, dz] = [x - center[0], z - center[1]];
        let length = dx.hypot(dz);
        let radial = (u * dx + w * dz) / length;
        let around = (w * dx - u * dz) / length;
        for (slot, value) in most.iter_mut().zip([radial, *v, around]) {
            *slot = slot.max(value.abs());
        }
    }
    most
}

fn flange() -> Joint {
    sample("flange-circle.mcalc")
}

#[test]
fn a_held_cross_section_keeps_every_node_in_place() {
    let joint = flange();
    let held = BodyFace {
        body: 1,
        face: Face::Outer,
    };
    let (moved, largest) = run(&joint, held, Face::Top, CrossSection::Held);
    let most = moved
        .iter()
        .flat_map(|row| row[3..].to_vec())
        .fold(0.0_f64, |a, b| a.max(b.abs()));
    assert!(
        most <= HELD * largest,
        "held node moved {most} mm of {largest} mm"
    );
}

#[test]
fn a_free_round_lateral_face_moves_only_radially() {
    let joint = flange();
    let held = BodyFace {
        body: 1,
        face: Face::Outer,
    };
    let (moved, largest) = run(&joint, held, Face::Top, CrossSection::Free);
    let [radial, axial, around] = round_parts(&moved, [joint.bodies[1].x, joint.bodies[1].z]);
    println!("radial {radial:.3e}, axial {axial:.3e}, around {around:.3e}, largest {largest:.3e}");
    assert!(axial <= HELD * largest && around <= HELD * largest);
    assert!(
        radial >= MOVES * largest,
        "radial {radial} mm of {largest} mm"
    );
}

#[test]
fn a_free_rectangular_lateral_face_moves_only_along_the_normal_of_each_side() {
    let joint = sample("bolt-pattern.mcalc");
    let body = &joint.bodies[0];
    let half = [body.size_a / 2.0, body.size_b / 2.0];
    let held = BodyFace {
        body: 0,
        face: Face::Outer,
    };
    let (moved, largest) = run(&joint, held, Face::Top, CrossSection::Free);
    let tolerance = 1e-6 * half[0].max(half[1]);
    let mut normal = 0.0_f64;
    for [x, _, z, u, v, w] in &moved {
        let on_x = ((x - body.x).abs() - half[0]).abs() <= tolerance;
        let on_z = ((z - body.z).abs() - half[1]).abs() <= tolerance;
        assert!(v.abs() <= HELD * largest, "axial {v} mm");
        if on_x {
            assert!(w.abs() <= HELD * largest, "along an x side {w} mm");
        }
        if on_z {
            assert!(u.abs() <= HELD * largest, "along a z side {u} mm");
        }
        if on_x != on_z {
            normal = normal.max(if on_x { u.abs() } else { w.abs() });
        }
    }
    assert!(
        normal >= MOVES * largest,
        "normal {normal} mm of {largest} mm"
    );
}

#[test]
fn a_free_lower_face_moves_only_in_its_plane() {
    let joint = flange();
    let held = BodyFace {
        body: 1,
        face: Face::Bottom,
    };
    let (moved, largest) = run(&joint, held, Face::Top, CrossSection::Free);
    let axial = moved
        .iter()
        .fold(0.0_f64, |most, row| most.max(row[4].abs()));
    let plane = moved
        .iter()
        .fold(0.0_f64, |most, row| most.max(row[3].hypot(row[5])));
    assert!(axial <= HELD * largest, "axial {axial} mm of {largest} mm");
    assert!(
        plane >= MOVES * largest,
        "in plane {plane} mm of {largest} mm"
    );
}

#[test]
fn no_face_kind_leaves_a_rigid_body_mode() {
    let joint = flange();
    let pairs = [
        (Face::Bottom, Face::Top),
        (Face::Top, Face::End),
        (Face::Outer, Face::Top),
        (Face::End, Face::Top),
        (Face::AdjoiningOuter, Face::Top),
        (Face::AdjoiningInner, Face::Top),
    ];
    for (held, loaded) in pairs {
        let place = BodyFace {
            body: 0,
            face: held,
        };
        for cut in [CrossSection::Held, CrossSection::Free] {
            let (_, largest) = run(&joint, place, loaded, cut);
            println!("{held:?} {cut:?}: largest move {largest:.3e} mm");
        }
    }
}

#[test]
fn a_free_cross_section_raises_the_added_force_of_the_flange() {
    let mut joint = flange();
    let added = |joint: &Joint| analyse(joint, &Options::default()).expect("result").bolts[0].added;
    let held = added(&joint);
    joint.fem.cross_section = CrossSection::Free;
    let free = added(&joint);
    println!("F_SA of S-1: held {held:.1} N, free {free:.1} N");
    assert!(free > held, "free {free} N, held {held} N");
}
