// MCalc - crates/mcalc-app/tests/fem_basis.rs
// The basis of the FE calculation follows the FE settings and stands on its own.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_app::fem_basis::paragraphs;
use mcalc_core::fem::{BoltModel, HeadCoupling};
use mcalc_core::fem_solid::{Bearing, ThreadDiameter};
use mcalc_core::model::Joint;

fn basis(change: impl FnOnce(&mut Joint)) -> String {
    let mut joint = Joint::example();
    change(&mut joint);
    paragraphs(&joint).join("\n")
}

#[test]
fn every_choice_gives_its_own_basis() {
    let chain = basis(|_| {});
    let rigid = basis(|joint| joint.fem.coupling = HeadCoupling::Rigid);
    let cylinder = basis(|joint| joint.fem.bolt = BoltModel::Cylinder);
    let solid = basis(|joint| joint.fem.bolt = BoltModel::Solid);
    let nominal = basis(|joint| {
        joint.fem.bolt = BoltModel::Solid;
        joint.fem.solid.thread = ThreadDiameter::Nominal;
    });
    let contact = basis(|joint| {
        joint.fem.bolt = BoltModel::Solid;
        joint.fem.solid.bearing = Bearing::Contact;
    });
    let all = [&chain, &rigid, &cylinder, &solid, &nominal, &contact];
    for (index, text) in all.iter().enumerate() {
        for other in &all[index + 1..] {
            assert_ne!(text, other);
        }
    }
    assert!(chain.contains("Modellklasse II"), "{chain}");
    assert!(solid.contains("Modellklasse III"), "{solid}");
    assert!(solid.contains("d_3"), "{solid}");
    assert!(nominal.contains("Nenndurchmesser d"), "{nominal}");
    assert!(contact.contains("Kontakt"), "{contact}");
}

#[test]
fn the_basis_names_no_outside_document() {
    for model in BoltModel::ALL {
        let text = basis(|joint| joint.fem.bolt = model);
        assert!(!text.contains("README"), "{text}");
        assert!(!text.contains("basis."), "missing text: {text}");
    }
}
