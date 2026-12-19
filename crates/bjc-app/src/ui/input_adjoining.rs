// BoltJointCheck - crates/bjc-app/src/ui/input_adjoining.rs
// Inputs of the adjoining structures: a switch per body and a table of sizes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A switch in the row of a body adds or removes its structure. The sizes
//! of all structures stand in a table of their own below the bodies, so
//! the body table keeps its columns.

use bjc_core::adjoining::Adjoining;
use bjc_core::model::{Body, Joint, ShapeKind};
use eframe::egui::{self, Ui};

use super::{canvas, cells, hint};
use crate::i18n::tr;

/// Share of the smaller extent that a new structure takes as its wall.
const WALL_SHARE: f64 = 0.1;
/// Height of a new structure in thicknesses of its body.
const HEIGHT_SHARE: f64 = 2.0;

/// A new structure: a tube or rectangular tube along the outline of the
/// body with a thin wall, so that it leaves bolts inside the outline free.
pub fn standard(body: &Body) -> Adjoining {
    let smaller = match body.shape {
        ShapeKind::Rectangle => body.size_a.min(body.size_b),
        ShapeKind::Disc => body.size_a,
        ShapeKind::Ring => body.size_a - body.size_b,
    };
    Adjoining {
        size_a: body.size_a,
        size_b: body.size_b,
        x: body.x,
        z: body.z,
        height: HEIGHT_SHARE * body.thickness,
        wall: Some(WALL_SHARE * smaller),
    }
}

/// The switch of the body row.
pub fn switch(ui: &mut Ui, body: &mut Body) {
    let mut on = body.adjoining.is_some();
    let response = ui.checkbox(&mut on, "");
    if response
        .on_hover_text(tr("input.adjoining_switch"))
        .changed()
    {
        body.adjoining = on.then(|| standard(body));
    }
}

fn row(ui: &mut Ui, index: usize, body: &mut Body) {
    let shape = body.shape;
    let name = body.name.clone();
    let Some(part) = body.adjoining.as_mut() else {
        return;
    };
    ui.horizontal(|ui| {
        canvas::body_swatch(ui, index);
        cells::formula(ui, &name);
    });
    cells::number(ui, &mut part.size_a);
    ui.add_enabled_ui(shape == ShapeKind::Rectangle, |ui| {
        cells::number(ui, &mut part.size_b);
    });
    cells::number(ui, &mut part.x);
    cells::number(ui, &mut part.z);
    cells::number(ui, &mut part.height);
    ui.horizontal(|ui| {
        let mut hollow = part.wall.is_some();
        ui.checkbox(&mut hollow, tr("input.adjoining_hollow"));
        match (hollow, part.wall.as_mut()) {
            (true, Some(wall)) => cells::number(ui, wall),
            (true, None) => part.wall = Some(WALL_SHARE * part.size_a),
            (false, _) => part.wall = None,
        }
    });
    ui.end_row();
}

/// The table of the structures; nothing while no body has one.
pub fn show(ui: &mut Ui, joint: &mut Joint) {
    if joint.bodies.iter().all(|body| body.adjoining.is_none()) {
        return;
    }
    ui.add_space(6.0);
    let title = cells::formula_strong(ui, tr("input.adjoining"));
    hint::mark_after(ui, &title, "input.adjoining_hint");
    hint::text(ui, "input.adjoining_hint");
    egui::Grid::new("adjoining").striped(true).show(ui, |ui| {
        cells::head(
            ui,
            &[
                tr("input.body").to_string(),
                cells::with_unit("a", "mm"),
                cells::with_unit("b", "mm"),
                cells::with_unit("x", "mm"),
                cells::with_unit("z", "mm"),
                cells::with_unit(tr("input.adjoining_height"), "mm"),
                cells::with_unit(tr("input.adjoining_wall"), "mm"),
            ],
        );
        for (index, body) in joint.bodies.iter_mut().enumerate() {
            row(ui, index, body);
        }
    });
}
