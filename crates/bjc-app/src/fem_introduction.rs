// BoltJointCheck - crates/bjc-app/src/fem_introduction.rs
// Load introduction factor n of the finite element model beside that of the verification.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The verification takes the additional bolt force as F_SA = n Phi_K F_A
//! with n from the input: 1 for the loads of the rigid body model, else
//! the given value or that of Table 2 of VDI 2230 Blatt 1. In the model
//! the load enters where the load face lies and leaves through the held
//! face; how much of it reaches the bolt follows from them. The factor n
//! of the model is the one that turns its F_A into its F_SA with Phi_K of
//! Blatt 1, fitted by least squares over the bolts of a type whose F_A
//! pulls, so the most loaded bolts weigh most. A pressed bolt is left
//! out: Blatt 1 defines n for a load that pulls the joint apart. So is a
//! bolt whose F_A stays below a hundredth of its preload, as under loads
//! across the bolts, where F_A and F_SA are remainders of the solution.

use bjc_core::calc::single::point::point;
use bjc_core::model::Joint;
use bjc_fem::result::Analysis;

use crate::i18n::fill;
use crate::texts::format_number;

/// Share of the preload that F_A of a bolt exceeds to count as pulling.
const PULLED: f64 = 0.01;

/// The factors n of the model and of the verification for the bolt type
/// `fastener`; the model gives none without a pulling bolt.
pub fn factors(joint: &Joint, analysis: &Analysis, fastener: usize) -> Option<[Option<f64>; 2]> {
    let resilience = point(joint, fastener).ok()?.resilience;
    let load_factor = resilience.load_factor;
    if load_factor <= 0.0 {
        return None;
    }
    let check = resilience.factor_bolt / load_factor;
    let pulled = analysis
        .bolts
        .iter()
        .filter(|bolt| bolt.fastener == fastener)
        .filter(|bolt| bolt.added + bolt.plate_relief > PULLED * bolt.preload)
        .map(|bolt| (bolt.added + bolt.plate_relief, bolt.added));
    let (product, square) = pulled.fold((0.0, 0.0), |(product, square), (axial, added)| {
        (product + added * axial, square + axial * axial)
    });
    let model = (square > 0.0).then(|| product / (load_factor * square));
    Some([model, Some(check)])
}

/// Ratio of the two factors n beyond which a note names them.
const DIFFERENT: f64 = 1.25;

/// A note for every bolt type whose two factors n differ by more than the
/// ratio `DIFFERENT`: the deviation of F_SA in the comparison then comes
/// mainly from where the load enters.
pub fn notes(joint: &Joint, analysis: &Analysis) -> Vec<String> {
    let mut found = Vec::new();
    for kind in &analysis.types {
        let Some([Some(model), Some(check)]) = factors(joint, analysis, kind.fastener) else {
            continue;
        };
        let ratio = (model / check).abs();
        if model > 0.0 && (DIFFERENT.recip()..=DIFFERENT).contains(&ratio) {
            continue;
        }
        let name = joint.fasteners.get(kind.fastener);
        let name = name.map_or("", |fastener| fastener.name.as_str());
        let numbers = [format_number(model, 2), format_number(check, 2)];
        found.push(fill(
            "fem.note_introduction",
            &[&crate::markup::literal(name), &numbers[0], &numbers[1]],
        ));
    }
    found
}
