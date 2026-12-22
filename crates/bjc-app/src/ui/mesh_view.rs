// BoltJointCheck - crates/bjc-app/src/ui/mesh_view.rs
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
//! the load step, and the deformation can be shown magnified. The
//! displacement can also count from the preloaded state, so it shows what
//! the load alone does; stress, pressure and state exist only in full.

use bjc_fem::surface::{Part, Surface};
use eframe::egui::{ComboBox, Ui};
use serde::{Deserialize, Serialize};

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

    /// Whether the colouring can show the load alone.
    fn by_load_alone(self) -> bool {
        matches!(self, Coloring::Parts | Coloring::Displacement)
    }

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

/// Parts whose values set the range of the colour scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScaleBasis {
    /// Bodies with their adjoining structures, and the washers.
    #[default]
    Plates,
    /// Solid bolts with head and nut.
    Bolts,
    /// Every part shown.
    All,
}

impl ScaleBasis {
    const ALL: [ScaleBasis; 3] = [ScaleBasis::Plates, ScaleBasis::Bolts, ScaleBasis::All];

    pub fn key(self) -> &'static str {
        match self {
            ScaleBasis::Plates => "view.scale_plates",
            ScaleBasis::Bolts => "view.scale_bolts",
            ScaleBasis::All => "view.scale_all",
        }
    }

    /// Whether a triangle of `part` counts for the range.
    pub fn counts(self, part: Part) -> bool {
        match self {
            ScaleBasis::Plates => !matches!(part, Part::Bolt(_)),
            ScaleBasis::Bolts => matches!(part, Part::Bolt(_)),
            ScaleBasis::All => true,
        }
    }
}

/// The choice of the parts that set the colour scale, for the settings.
pub fn scale_choice(ui: &mut Ui, basis: &mut ScaleBasis) {
    ui.horizontal(|ui| {
        ui.label(tr("view.scale_basis"));
        ComboBox::from_id_salt("mesh_scale_basis")
            .selected_text(tr(basis.key()))
            .show_ui(ui, |ui| {
                for choice in ScaleBasis::ALL {
                    ui.selectable_value(basis, choice, tr(choice.key()));
                }
            });
    });
    super::hint::text(ui, "view.scale_basis_hint");
}

/// How the view shows the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MeshShown {
    /// The mesh replaces the model.
    pub on: bool,
    pub coloring: Coloring,
    /// The load step: 0 under the preload, 1 under the load, `LOAD_ALONE`
    /// the displacement from the preloaded state to the loaded one.
    pub step: usize,
    /// The nodes stand at their displaced places, magnified.
    pub deformed: bool,
    /// Parts that set the range of the colour scale.
    pub basis: ScaleBasis,
}

/// The step that shows the displacement of the load alone.
pub const LOAD_ALONE: usize = 2;
pub const STEPS: [&str; 3] = [
    "view.step_preload",
    "view.step_load",
    "view.step_load_alone",
];

impl MeshShown {
    /// The results shown: 0 under the preload, 1 under the load.
    pub fn results(self) -> usize {
        self.step.min(1)
    }

    /// The displacement of every point of `surface` in the chosen step.
    pub fn moves(self, surface: &Surface) -> Vec<[f32; 3]> {
        let [preload, load] = &surface.moves;
        match self.step {
            LOAD_ALONE => load
                .iter()
                .zip(preload)
                .map(|(after, before)| std::array::from_fn(|axis| after[axis] - before[axis]))
                .collect(),
            step => surface.moves[step.min(1)].clone(),
        }
    }
}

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
    let alone = shown.coloring.by_load_alone();
    if shown.step == LOAD_ALONE && !alone {
        shown.step = 1;
    }
    for (step, key) in STEPS.iter().enumerate().take(LOAD_ALONE) {
        ui.selectable_value(&mut shown.step, step, tr(key));
    }
    ui.add_enabled_ui(alone, |ui| {
        ui.selectable_value(&mut shown.step, LOAD_ALONE, tr(STEPS[LOAD_ALONE]))
            .on_hover_text(tr("view.step_load_alone_hint"))
            .on_disabled_hover_text(tr("view.step_load_alone_later"));
    });
    ui.checkbox(&mut shown.deformed, tr("view.mesh_deformed"))
        .on_hover_text(tr("view.mesh_deformed_hint"));
}
