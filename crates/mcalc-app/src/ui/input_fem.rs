// MCalc - crates/mcalc-app/src/ui/input_fem.rs
// Input form for the settings of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};
use mcalc_core::calc::single::point::point;
use mcalc_core::fem::{BodyFace, BoltModel, CrossSection, Face, HeadCoupling, MeshLevel};
use mcalc_core::model::{Body, Joint};

use super::input_assembly::{hinted_choice, hinted_row};
use super::{canvas, cells, list_choice};
use crate::fem_messages::mesh_text;
use crate::i18n::tr;

const CHOICE_WIDTH: f32 = 230.0;
/// Preload that the field starts with where the joint yields none.
const START_PRELOAD: f64 = 10_000.0;

pub fn face_text(face: Face) -> &'static str {
    match face {
        Face::Bottom => tr("fem.face_bottom"),
        Face::Top => tr("fem.face_top"),
        Face::Outer => tr("fem.face_outer"),
        Face::End => tr("fem.face_end"),
        Face::AdjoiningOuter => tr("fem.face_adjoining_outer"),
        Face::AdjoiningInner => tr("fem.face_adjoining_inner"),
    }
}

/// Choice of a body by its name; `keys` are its name and its hint.
fn body_choice(ui: &mut Ui, keys: [&'static str; 2], bodies: &[Body], current: &mut usize) {
    hinted_row(ui, keys[0], keys[1], "", |ui| {
        let name = |index: usize| bodies.get(index).map_or("", |body| body.name.as_str());
        let all = 0..bodies.len();
        ui.horizontal(|ui| {
            canvas::body_swatch(ui, *current);
            let picked = list_choice::pick(ui, keys[0], CHOICE_WIDTH, *current, all, name);
            if let Some(picked) = picked {
                *current = picked;
            }
        });
    });
}

/// Body and face of one choice, each with name and hint. The joint keeps
/// no value until the user departs from the face that holds without one.
fn face_rows(
    ui: &mut Ui,
    keys: [[&'static str; 2]; 2],
    bodies: &[Body],
    shown: BodyFace,
    stored: &mut Option<BodyFace>,
) {
    let mut face = shown;
    body_choice(ui, keys[0], bodies, &mut face.body);
    // Only the faces the chosen body has; a structure brings its own.
    let body = bodies.get(face.body);
    let present = |option: &Face| body.is_some_and(|body| option.exists_on(body));
    let offered: Vec<Face> = Face::ALL.into_iter().filter(present).collect();
    hinted_choice(ui, keys[1], &mut face.face, &offered, face_text);
    if face != shown {
        *stored = Some(face);
    }
}

/// Smallest preload in service of the first fastener type in use, in whole N.
fn usual_preload(joint: &Joint) -> f64 {
    let first = joint.used_fasteners().first().copied().unwrap_or(0);
    let found = point(joint, first).map(|point| point.service.round());
    found.unwrap_or(START_PRELOAD)
}

fn preload_row(ui: &mut Ui, usual: f64, preload: &mut Option<f64>) {
    hinted_row(ui, "fem.preload", "fem.preload_hint", "N", |ui| {
        ui.horizontal(|ui| {
            let mut given = preload.is_some();
            ui.checkbox(&mut given, tr("fem.preload_given"));
            match (given, preload.as_mut()) {
                (true, Some(value)) => cells::number(ui, value),
                (true, None) => *preload = Some(usual),
                (false, _) => *preload = None,
            }
        });
    });
}

fn cross_section_row(ui: &mut Ui, cross_section: &mut CrossSection) {
    hinted_row(
        ui,
        "fem.cross_section",
        "fem.cross_section_hint",
        "",
        |ui| {
            let mut held = *cross_section == CrossSection::Held;
            let shown = ui.checkbox(&mut held, tr("fem.cross_section_held"));
            if shown.on_hover_text(tr("fem.cross_section_hint")).changed() {
                *cross_section = if held {
                    CrossSection::Held
                } else {
                    CrossSection::Free
                };
            }
        },
    );
}

pub fn bolt_text(model: BoltModel) -> &'static str {
    match model {
        BoltModel::Guideline => tr("fem.bolt_choice_guideline"),
        BoltModel::Cylinder => tr("fem.bolt_choice_cylinder"),
        BoltModel::Solid => tr("fem.bolt_choice_solid"),
    }
}

/// The bolt models as a choice in view, each with the same hint.
fn bolt_row(ui: &mut Ui, bolt: &mut BoltModel) {
    hinted_row(ui, "fem.bolt_choice", "fem.bolt_choice_hint", "", |ui| {
        ui.vertical(|ui| {
            for model in BoltModel::ALL {
                let option = ui.radio_value(bolt, model, bolt_text(model));
                option.on_hover_text(tr("fem.bolt_choice_hint"));
            }
        });
    });
}

pub fn coupling_text(coupling: HeadCoupling) -> &'static str {
    match coupling {
        HeadCoupling::Distributing => tr("fem.coupling_distributing"),
        HeadCoupling::Rigid => tr("fem.coupling_rigid"),
    }
}

/// The two couplings of head and nut as a choice in view, each with the
/// same hint.
fn coupling_row(ui: &mut Ui, coupling: &mut HeadCoupling) {
    hinted_row(ui, "fem.coupling", "fem.coupling_hint", "", |ui| {
        ui.vertical(|ui| {
            for option in HeadCoupling::ALL {
                let shown = ui.radio_value(coupling, option, coupling_text(option));
                shown.on_hover_text(tr("fem.coupling_hint"));
            }
        });
    });
}

pub fn show(ui: &mut Ui, joint: &mut Joint) {
    cells::formula_weak(ui, tr("fem.hint"));
    let usual = usual_preload(joint);
    let head = super::input_fem_solid::standard_head(joint);
    let bodies = &joint.bodies;
    let setup = &mut joint.fem;
    egui::Grid::new("fem").striped(true).show(ui, |ui| {
        let held = setup.support_face();
        let keys = [
            ["fem.support_body", "fem.support_body_hint"],
            ["fem.support_face", "fem.support_face_hint"],
        ];
        face_rows(ui, keys, bodies, held, &mut setup.support);
        cross_section_row(ui, &mut setup.cross_section);
        let loaded = setup.load_face(bodies);
        let keys = [
            ["fem.load_body", "fem.load_body_hint"],
            ["fem.load_face", "fem.load_face_hint"],
        ];
        face_rows(ui, keys, bodies, loaded, &mut setup.load);
        let keys = ["fem.mesh", "fem.mesh_hint"];
        hinted_choice(ui, keys, &mut setup.mesh, &MeshLevel::ALL, mesh_text);
        bolt_row(ui, &mut setup.bolt);
        if setup.bolt == BoltModel::Solid {
            super::input_fem_solid::rows(ui, head, setup.mesh, &mut setup.solid);
        } else {
            coupling_row(ui, &mut setup.coupling);
        }
        preload_row(ui, usual, &mut setup.preload);
    });
}
