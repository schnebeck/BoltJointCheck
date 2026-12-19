// BoltJointCheck - crates/bjc-fem/tests/spread_coupling.rs
// Distributing couplings: a bar and a cantilever loaded through one.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use bjc_fem::element::Elastic;
use bjc_fem::{solve, Dof, Limits, Model};

const STEEL: Elastic = Elastic {
    modulus: 210_000.0,
    poisson: 0.3,
};

fn load(model: &mut Model, coupling: usize, component: usize, value: f64) {
    let dof = Dof::Reference {
        coupling,
        component,
    };
    model.loads.push((dof, value));
}

#[test]
fn a_bar_pulled_through_a_distributing_coupling_follows_hooke() {
    let [length, width] = [100.0, 10.0];
    let block = common::block([length, width, width], [10, 2, 2], 0.3);
    let mut model = Model::uniform(block.nodes.clone(), block.elements.clone(), STEEL);
    let fixed = block.plane(0, 0.0);
    for axis in 0..3 {
        model.hold(&fixed, axis, 0.0);
    }
    let end = block.plane(0, length);
    let tip = model.couple_spread([length, width / 2.0, width / 2.0], &end);
    let force = 10_000.0;
    load(&mut model, tip, 0, force);
    let solution = solve(&model, &Limits::default()).expect("solution");
    let found = solution.references[tip][0];
    let mean = end.iter().map(|node| solution.moves[*node][0]).sum::<f64>() / end.len() as f64;
    let hooke = force * length / (STEEL.modulus * width * width);
    println!("bar: reference {found:.6e} mm, mean of the face {mean:.6e} mm, Hooke {hooke:.6e} mm");
    assert!((found / hooke - 1.0).abs() < 0.02);
    assert!((found / mean - 1.0).abs() < 0.01);
    let turned = (0..3).map(|axis| solution.references[tip][3 + axis].abs());
    assert!(turned.fold(0.0, f64::max) * width < 1e-3 * hooke);
}

#[test]
fn a_distributing_coupling_is_softer_than_a_rigid_one() {
    let [length, height] = [100.0, 10.0];
    let block = common::block([length, height, height], [20, 2, 2], 0.0);
    let deflection = |spread: bool| {
        let mut model = Model::uniform(block.nodes.clone(), block.elements.clone(), STEEL);
        for axis in 0..3 {
            model.hold(&block.plane(0, 0.0), axis, 0.0);
        }
        let point = [length, height / 2.0, height / 2.0];
        let end = block.plane(0, length);
        let tip = if spread {
            model.couple_spread(point, &end)
        } else {
            model.couple(point, &end)
        };
        load(&mut model, tip, 1, 1000.0);
        let solution = solve(&model, &Limits::default()).expect("solution");
        solution.references[tip][1]
    };
    let [rigid, spread] = [deflection(false), deflection(true)];
    println!("cantilever: rigid {rigid:.5} mm, distributing {spread:.5} mm");
    assert!(spread >= rigid);
    assert!(spread / rigid - 1.0 < 0.02);
}
