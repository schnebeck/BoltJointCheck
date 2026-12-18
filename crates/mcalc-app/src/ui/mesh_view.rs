// MCalc - crates/mcalc-app/src/ui/mesh_view.rs
// Switches of the finite element mesh in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Once the finite element calculation of the confirmed input has a
//! result, the view can show its mesh in place of the model: the surface
//! of every body, washer and solid bolt with the edges of its elements. It
//! is coloured by part, by the displacement, by the von Mises stress, or
//! by the pressure or the state of the interfaces, in the preload step or
//! the load step, and the deformation can be shown magnified.

use eframe::egui::{ComboBox, Ui};

use crate::i18n::tr;

/// What colours the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Coloring {
    #[default]
    Parts,
    Displacement,
    Stress,
    /// Pressure in the interfaces.
    Pressure,
    /// Sticking, sliding and open pairs of the interfaces.
    Contact,
}

impl Coloring {
    const ALL: [Coloring; 5] = [
        Coloring::Parts,
        Coloring::Displacement,
        Coloring::Stress,
        Coloring::Pressure,
        Coloring::Contact,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Coloring::Parts => "view.coloring_parts",
            Coloring::Displacement => "view.coloring_displacement",
            Coloring::Stress => "view.coloring_stress",
            Coloring::Pressure => "view.coloring_pressure",
            Coloring::Contact => "view.coloring_contact",
        }
    }
}

/// How the view shows the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MeshShown {
    /// The mesh replaces the model.
    pub on: bool,
    pub coloring: Coloring,
    /// The load step: 0 under the preload, 1 under the load.
    pub step: usize,
    /// The nodes stand at their displaced places, magnified.
    pub deformed: bool,
}

const STEPS: [&str; 2] = ["view.step_preload", "view.step_load"];

/// The switch of the mesh and, while it is on, its choices. The switch
/// waits for a result of the finite element calculation.
pub fn switches(ui: &mut Ui, shown: &mut MeshShown, available: bool) {
    ui.add_enabled_ui(available, |ui| {
        ui.checkbox(&mut shown.on, tr("view.show_mesh"))
            .on_hover_text(tr("view.show_mesh_hint"))
            .on_disabled_hover_text(tr("view.show_mesh_later"));
    });
    if !(available && shown.on) {
        return;
    }
    let label = ComboBox::from_id_salt("mesh_coloring")
        .selected_text(tr(shown.coloring.key()))
        .show_ui(ui, |ui| {
            for coloring in Coloring::ALL {
                ui.selectable_value(&mut shown.coloring, coloring, tr(coloring.key()));
            }
        });
    label.response.on_hover_text(tr("view.coloring_hint"));
    for (step, key) in STEPS.iter().enumerate() {
        ui.selectable_value(&mut shown.step, step, tr(key));
    }
    ui.checkbox(&mut shown.deformed, tr("view.mesh_deformed"))
        .on_hover_text(tr("view.mesh_deformed_hint"));
}
