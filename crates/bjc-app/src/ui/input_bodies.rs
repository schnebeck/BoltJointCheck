// BoltJointCheck - crates/bjc-app/src/ui/input_bodies.rs
// Input table of the clamped bodies.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::material::Material;
use bjc_core::model::{Body, Joint, ShapeKind};
use eframe::egui::{self, Ui};

use super::{canvas, cells, input_adjoining, input_groove, list_choice};
use crate::i18n::tr;
use crate::texts::shape_name;

const SHAPE_WIDTH: f32 = 84.0;

fn new_body(bodies: &[Body]) -> Body {
    let name = format!("P{}", bodies.len() + 1);
    match bodies.last() {
        Some(last) => Body {
            name,
            adjoining: None,
            groove: None,
            ..last.clone()
        },
        None => Body {
            name,
            shape: ShapeKind::Rectangle,
            size_a: 100.0,
            size_b: 100.0,
            x: 0.0,
            z: 0.0,
            thickness: 10.0,
            material: Material {
                name: tr("material.steel").to_string(),
                ..Material::steel()
            },
            adjoining: None,
            groove: None,
            temperature: bjc_core::model::ROOM_TEMPERATURE,
            modulus_hot: None,
            hot: Default::default(),
        },
    }
}

fn shape_cell(ui: &mut Ui, index: usize, shape: &mut ShapeKind) {
    let salt = ("body_shape", index);
    let picked = list_choice::pick(ui, salt, SHAPE_WIDTH, *shape, ShapeKind::ALL, shape_name);
    if let Some(kind) = picked {
        *shape = kind;
    }
}

/// What the buttons at the end of a row ask for.
#[derive(Clone, Copy, PartialEq)]
enum Wish {
    /// One place towards the start of the table: down in the stack.
    Earlier,
    /// One place towards the end of the table: up in the stack.
    Later,
    Remove,
}

/// Buttons that move the row by one place. The first row cannot move
/// earlier, the last one not later.
fn move_buttons(ui: &mut Ui, index: usize, count: usize) -> Option<Wish> {
    let mut wish = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let earlier = cells::step_button(ui, true, index > 0);
        if earlier.on_hover_text(tr("input.body_earlier")).clicked() {
            wish = Some(Wish::Earlier);
        }
        let later = cells::step_button(ui, false, index + 1 < count);
        if later.on_hover_text(tr("input.body_later")).clicked() {
            wish = Some(Wish::Later);
        }
    });
    wish
}

fn row(ui: &mut Ui, index: usize, count: usize, body: &mut Body) -> Option<Wish> {
    ui.horizontal(|ui| {
        canvas::body_swatch(ui, index);
        cells::name(ui, &mut body.name);
    });
    shape_cell(ui, index, &mut body.shape);
    cells::number(ui, &mut body.size_a);
    // A disc has one size only.
    ui.add_enabled_ui(body.shape != ShapeKind::Disc, |ui| {
        cells::number(ui, &mut body.size_b);
    });
    cells::number(ui, &mut body.x);
    cells::number(ui, &mut body.z);
    cells::number(ui, &mut body.thickness);
    input_adjoining::switch(ui, body);
    input_groove::switch(ui, body, index + 1 == count);
    let moved = move_buttons(ui, index, count);
    let removed = cells::remove_button(ui).then_some(Wish::Remove);
    ui.end_row();
    removed.or(moved)
}

/// Carries out the wish of the row `index`. The joint moves and removes
/// its bodies itself, so that everything that names a body by its place
/// follows.
fn apply(joint: &mut Joint, index: usize, wish: Wish) {
    match wish {
        Wish::Earlier if index > 0 => joint.swap_bodies(index, index - 1),
        Wish::Earlier => false,
        Wish::Later => joint.swap_bodies(index, index + 1),
        Wish::Remove => joint.remove_body(index),
    };
}

pub fn show(ui: &mut Ui, joint: &mut Joint) {
    let count = joint.bodies.len();
    let mut wanted = None;
    egui::Grid::new("bodies").striped(true).show(ui, |ui| {
        cells::head(
            ui,
            &[
                tr("input.name").to_string(),
                tr("input.shape").to_string(),
                cells::with_unit("a", "mm"),
                cells::with_unit("b", "mm"),
                cells::with_unit("x", "mm"),
                cells::with_unit("z", "mm"),
                cells::with_unit(tr("input.thickness"), "mm"),
                tr("input.adjoining_column").to_string(),
                tr("input.groove_column").to_string(),
            ],
        );
        for (index, body) in joint.bodies.iter_mut().enumerate() {
            if let Some(wish) = row(ui, index, count, body) {
                wanted = Some((index, wish));
            }
        }
    });
    if let Some((index, wish)) = wanted {
        apply(joint, index, wish);
    }
    if cells::add_button(ui) {
        joint.bodies.push(new_body(&joint.bodies));
    }
    input_adjoining::show(ui, joint);
    input_groove::show(ui, joint);
}
