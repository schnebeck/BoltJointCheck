// BoltJointCheck - crates/bjc-fem/tests/mesh_loads.rs
// O-rings and washers act on the meshed bodies where the input puts them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use bjc_core::fittings::Washer;
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_fem::seal::Seals;
use bjc_fem::tet::build::tet_mesh;
use bjc_fem::washers;

fn sample(name: &str) -> Joint {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    Project::load(&root.join(format!("samples/{name}.bjc")))
        .expect("sample")
        .joint
}

/// The ring pushes two bodies apart: its forces have no sum and no moment,
/// also where the ring is squeezed unevenly.
#[test]
fn the_forces_of_a_ring_cancel() {
    let mut joint = sample("flange-groove");
    let mesh = tet_mesh(&joint).expect("mesh");
    let tilted: Vec<[f64; 3]> = mesh
        .nodes
        .iter()
        .map(|[x, y, _]| [0.0, if *y > 0.0 { 1e-3 * x } else { 0.0 }, 0.0])
        .collect();
    for constant in [false, true] {
        if constant {
            for groove in joint
                .bodies
                .iter_mut()
                .filter_map(|body| body.groove.as_mut())
            {
                groove.ring = None;
                groove.force = 20.0;
            }
        }
        let seals = Seals::build(&mesh, &joint).expect("seals");
        assert!(!seals.list.is_empty());
        for moves in [None, Some(tilted.as_slice())] {
            let forces = seals.forces(moves);
            let size: f64 = forces.iter().map(|(_, force)| force.abs()).sum();
            assert!(size > 0.0);
            for arm in [0, 2] {
                let moment: f64 = forces
                    .iter()
                    .map(|(node, force)| mesh.nodes[*node][arm] * force)
                    .sum();
                assert!(moment.abs() < 1e-9 * size * 100.0, "{moment}");
            }
            let sum: f64 = forces.iter().map(|(_, force)| force).sum();
            assert!(sum.abs() < 1e-9 * size);
        }
    }
}

/// The constant force acts around the centre of the groove.
#[test]
fn a_constant_ring_force_is_centred() {
    let mut joint = sample("flange-groove");
    for groove in joint
        .bodies
        .iter_mut()
        .filter_map(|body| body.groove.as_mut())
    {
        groove.ring = None;
        groove.force = 20.0;
    }
    let mesh = tet_mesh(&joint).expect("mesh");
    let seals = Seals::build(&mesh, &joint).expect("seals");
    let body = &joint.bodies[seals.list[0].body];
    let forces = seals.forces(None);
    let lifting: Vec<&(usize, f64)> = forces.iter().filter(|(_, force)| *force > 0.0).collect();
    let total: f64 = lifting.iter().map(|(_, force)| force).sum();
    for (arm, center) in [(0, body.x), (2, body.z)] {
        let moment: f64 = lifting
            .iter()
            .map(|(node, force)| (mesh.nodes[*node][arm] - center) * force)
            .sum();
        assert!((moment / total).abs() < 0.05, "{}", moment / total);
    }
}

/// The washer lies on the plate from the chamfer of the hole to its rim,
/// and every node of it on a face of the plate.
#[test]
fn a_washer_bears_from_the_chamfer_to_its_rim() {
    for chamfer in [14.0, 15.0, 15.5] {
        let mut joint = sample("bolt-pattern");
        let kind = &mut joint.fasteners[0];
        kind.chamfer = Some(chamfer);
        let washer = Washer::for_size(12.0, 300.0);
        kind.washer_head = Some(washer);
        kind.washer_nut = Some(washer);
        let mut mesh = tet_mesh(&joint).expect("mesh");
        let parts = washers::append(&joint, &mut mesh).expect("washers");
        let bolt = &joint.bolts()[0];
        let radius = |node: &usize| {
            let [x, _, z] = mesh.nodes[*node];
            (x - bolt.x).hypot(z - bolt.z)
        };
        let radii: Vec<f64> = parts[0].lying.iter().map(radius).collect();
        let least = radii.iter().copied().fold(f64::MAX, f64::min);
        let most = radii.iter().copied().fold(0.0, f64::max);
        assert!((least - chamfer / 2.0).abs() < 0.12, "{chamfer}: {least}");
        assert!((most - washer.outer / 2.0).abs() < 1e-6, "{most}");
        let pairs = washers::pairs(&mesh, &parts[..1]);
        assert_eq!(pairs.len(), parts[0].lying.len());
        for pair in &pairs {
            let blend = pair.blend.as_ref().expect("face");
            let node = if blend.upper { pair.lower } else { pair.upper };
            let place = mesh.nodes[node];
            let on_plate: [f64; 3] = std::array::from_fn(|axis| {
                let parts = blend.nodes.iter().zip(blend.weights);
                parts
                    .map(|(node, weight)| weight * mesh.nodes[*node][axis])
                    .sum()
            });
            let off = (place[0] - on_plate[0]).hypot(place[2] - on_plate[2]);
            assert!(off < 0.12, "{chamfer}: node {off:.3} mm beside the plate");
        }
    }
}
