// MCalc - crates/mcalc-app/src/fem_basis.rs
// Basis of the finite element calculation as it follows the FE settings.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The basis names the model class of the chosen bolt model, its known
//! deviation with the numbers of the comparison calculations, the way head
//! and nut hold to the parts and what the model leaves out. Each part is a
//! short paragraph of its own; the notes of the result add the details.

use mcalc_core::coverage::covered;
use mcalc_core::fem::{BoltModel, HeadCoupling};
use mcalc_core::fem_solid::{Bearing, ThreadDiameter};
use mcalc_core::model::Joint;

use crate::i18n::{fill, tr};

/// Name of the substitute diameter of the free thread in running text.
fn thread_name(thread: ThreadDiameter) -> &'static str {
    match thread {
        ThreadDiameter::Core => tr("basis.fem_thread_core"),
        ThreadDiameter::Stress => tr("basis.fem_thread_stress"),
        ThreadDiameter::Nominal => tr("basis.fem_thread_nominal"),
    }
}

/// Known deviation of the solid bolt with the chosen thread diameter.
fn thread_deviation(thread: ThreadDiameter) -> &'static str {
    match thread {
        ThreadDiameter::Core => tr("basis.fem_solid_core"),
        ThreadDiameter::Stress => tr("basis.fem_solid_stress"),
        ThreadDiameter::Nominal => tr("basis.fem_solid_nominal"),
    }
}

fn coupling(coupling: HeadCoupling) -> &'static str {
    match coupling {
        HeadCoupling::Distributing => tr("basis.fem_coupling_distributing"),
        HeadCoupling::Rigid => tr("basis.fem_coupling_rigid"),
    }
}

fn bearing(bearing: Bearing) -> &'static str {
    match bearing {
        Bearing::Bonded => tr("basis.fem_bearing_bonded"),
        Bearing::Contact => tr("basis.fem_bearing_contact"),
    }
}

/// The paragraphs of the basis for the FE settings of the joint.
pub fn paragraphs(joint: &Joint) -> Vec<String> {
    let setup = &joint.fem;
    let mut found = vec![tr("basis.fem").to_string()];
    match setup.bolt {
        BoltModel::Guideline => {
            found.push(tr("basis.fem_chain").to_string());
            found.push(coupling(setup.coupling).to_string());
            found.push(tr("basis.fem_beam_missing").to_string());
        }
        BoltModel::Cylinder => {
            found.push(tr("basis.fem_cylinder").to_string());
            found.push(coupling(setup.coupling).to_string());
            found.push(tr("basis.fem_beam_missing").to_string());
        }
        BoltModel::Solid => {
            let thread = setup.solid.thread;
            let model = fill("basis.fem_solid", &[thread_name(thread)]);
            found.push(format!("{model} {}", thread_deviation(thread)));
            found.push(bearing(setup.solid.bearing).to_string());
            found.push(tr("basis.fem_solid_missing").to_string());
        }
    }
    if covered(joint) {
        found.push(tr("basis.fem_shares").to_string());
        found.push(tr("basis.fem_compare").to_string());
    }
    found
}
