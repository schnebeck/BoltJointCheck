// MCalc - crates/mcalc-fem/tests/washer_body.rs
// A washer under the head as a body of its own in the FE model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sample `bolt-pattern` with washers ISO 7089 under head and nut of
//! its through bolts M12. A washer lies on the plate by contact, and head
//! or nut bear on it, so the clamp length of the model and with it the
//! resilience of the bolt grow by the washers, as in VDI 2230 Blatt 1.
//!
//! The resilience of the plates of a bolt model comes from free plates and
//! takes in the washers with their own compression and the contact under
//! them: it grows by the washers. Against a reference of CalculiX on one
//! M12 through bolt with two discs of 120 mm (washers in contact with
//! friction 0.12, edge 0.5 mm) it grows by 18 % (0.693 to 0.816e-6 mm/N),
//! in the model by about a quarter, after Blatt 1 by 4 %.
//!
//! A solid bolt takes the plates from the held model; there the washer
//! spreads the bearing pressure from d_W towards its outer diameter (Blatt
//! 1, Eq. (194)), head and nut press less deeply into the plates, and the
//! plates grow stiffer. The head of a solid bolt on the washer is not
//! converged: one, two and three divisions of each ring of the washer give
//! a bolt 5 % stiffer, 2 % and 7 % softer than Blatt 1, so the solid bolt
//! is held within a band of Blatt 1 on each side.

use std::path::PathBuf;

use mcalc_core::fittings::Washer;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, Options};

/// Share by which the solid bolt may differ from Blatt 1.
const SOLID: f64 = 0.07;

/// Largest growth of the plate resilience of the model by the washers.
const PLATES: f64 = 1.4;

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("bolt-pattern.mcalc")).expect("sample");
    project.joint
}

fn run(joint: &Joint, options: &Options) -> Analysis {
    analyse(joint, options).unwrap_or_else(|finding| panic!("{finding:?}"))
}

fn compare(options: &Options) {
    let bare = sample();
    let mut joint = bare.clone();
    let washer = Washer::for_size(bare.fasteners[0].diameter, 300.0);
    joint.fasteners[0].washer_head = Some(washer);
    joint.fasteners[0].washer_nut = Some(washer);
    let with = run(&joint, options);
    let without = run(&bare, options);
    let [with, without] = [&with.types[0], &without.types[0]];
    println!(
        "delta_S {:.4e} / {:.4e}, delta_P {:.4e} / {:.4e} mm/N (with / without the washer)",
        with.bolt_model, without.bolt_model, with.parts_model, without.parts_model
    );
    println!(
        "Blatt 1: delta_S {:.4e} / {:.4e}, delta_P {:.4e} / {:.4e} mm/N",
        with.bolt_guideline, without.bolt_guideline, with.parts_guideline, without.parts_guideline
    );
    if options.mode == mcalc_fem::BoltMode::Solid {
        for (model, guideline) in [
            (with.bolt_model, with.bolt_guideline),
            (without.bolt_model, without.bolt_guideline),
        ] {
            assert!(
                (model / guideline - 1.0).abs() < SOLID,
                "{model} {guideline}"
            );
        }
        assert!(with.parts_model > 0.0 && with.parts_model < without.parts_model);
        return;
    }
    let grown = with.bolt_model / without.bolt_model;
    let guideline = with.bolt_guideline / without.bolt_guideline;
    assert!(
        (grown / guideline - 1.0).abs() < 0.02,
        "{grown} {guideline}"
    );
    let plates = with.parts_model / without.parts_model;
    assert!(plates > 1.0 && plates < PLATES, "{plates}");
}

#[test]
fn the_washer_lengthens_the_bolt_and_adds_to_the_plates() {
    compare(&Options::default());
}

#[test]
fn the_solid_bolt_bears_on_the_washer() {
    compare(&Options {
        mode: mcalc_fem::BoltMode::Solid,
        ..Options::default()
    });
}
