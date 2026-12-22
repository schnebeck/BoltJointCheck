// BoltJointCheck - crates/bjc-app/src/ui/sizing_window.rs
// Window that suggests bolt size and strength class.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window lies over the program, so the joint cannot change while it
//! is open: the variants are calculated once when it opens and again only
//! for another kind of bolt. A click on a variant sets it beside the
//! present bolts; the joint takes it over with the button, and undo brings
//! the present bolts back.

use std::sync::Arc;

use bjc_core::coverage::{limits, Limit};
use bjc_core::model::Joint;
use bjc_core::sizing::{family, resizable};
use bjc_core::strength_class::StrengthClass;
use eframe::egui::{self, Color32, Context, Id, Stroke, Ui};

use super::sizing_comparison::{self, Side};
use super::{cells, hint, list_choice, sizing_notes, sizing_tables};
use crate::i18n::{fill, tr};
use crate::sizing::{self, Variant};

/// Shade over the window behind.
const BACKDROP: Color32 = Color32::from_black_alpha(170);
const FRAME_WIDTH: f32 = 1.5;
/// Room that heading, buttons and margins take, in points.
const FRAME_ROOM: egui::Vec2 = egui::vec2(60.0, 130.0);
/// Size of the contents that shows everything at once.
const MOST: egui::Vec2 = egui::vec2(1160.0, 700.0);
/// Least height of the contents, for a very low program window.
const LEAST_HEIGHT: f32 = 160.0;
const TEXT_WIDTH: f32 = 720.0;
const FAMILY_WIDTH: f32 = 190.0;
/// Room between the table of the variants and the comparison.
const GAP: f32 = 24.0;
/// One class of every kind of bolt; it stands for its family.
const KINDS: [StrengthClass; 4] = [
    StrengthClass::Class88,
    StrengthClass::A2Class70,
    StrengthClass::A4Class70,
    StrengthClass::CrMo42,
];

/// The variants of one kind of bolt.
pub(super) struct Sheet {
    pub present: Option<Variant>,
    pub classes: Vec<StrengthClass>,
    pub grid: Vec<Vec<Variant>>,
    /// The rows that the table shows.
    pub rows: std::ops::Range<usize>,
    /// Limits of the model calculation that no bolt size changes.
    pub limits: Vec<Limit>,
}

#[derive(Clone)]
struct Open {
    kind: StrengthClass,
    /// Also the sizes that the standards do not prefer.
    between: bool,
    sheet: Arc<Sheet>,
    /// Row and column of the chosen variant.
    chosen: Option<(usize, usize)>,
}

fn slot() -> Id {
    Id::unique("sizing_window")
}

fn kind_text(kind: StrengthClass) -> &'static str {
    match kind {
        StrengthClass::A2Class70 => tr("sizing.kind_chromium"),
        StrengthClass::A4Class70 => tr("sizing.kind_molybdenum"),
        StrengthClass::CrMo42 => tr("sizing.kind_heat"),
        _ => tr("sizing.kind_steel"),
    }
}

/// The window for one kind of bolt; the suggestion of the present class
/// is chosen from the start.
fn opened(joint: &Joint, kind: StrengthClass, between: bool) -> Open {
    let classes = family(kind);
    let grid = sizing::grid(joint, &sizing::sizes(joint, between), &classes);
    let present = sizing::present(joint);
    let own = present.as_ref().map(|found| found.class);
    let column = classes.iter().position(|class| Some(*class) == own);
    let chosen = column.and_then(|column| sizing::smallest(&grid, column));
    let fixed = |limit: &Limit| !matches!(limit, Limit::LiftOff(..));
    let sheet = Sheet {
        present,
        rows: sizing::window(&grid, joint),
        classes,
        grid,
        limits: limits(joint).into_iter().filter(fixed).collect(),
    };
    Open {
        kind,
        between,
        sheet: Arc::new(sheet),
        chosen,
    }
}

/// The button that opens the window.
pub fn button(ui: &mut Ui, joint: &Joint) {
    let known = !joint.used_fasteners().is_empty();
    let button = ui.add_enabled(known, egui::Button::new(tr("sizing.open")));
    if button.on_hover_text(tr("sizing.open_hint")).clicked() {
        let first = joint.used_fasteners()[0];
        let class = joint.fasteners.get(first).map(|kind| kind.strength);
        let own = |kind: &StrengthClass| class.is_some_and(|class| family(*kind).contains(&class));
        let kind = KINDS.into_iter().find(own).unwrap_or(KINDS[0]);
        let open = opened(joint, kind, false);
        ui.data_mut(|data| data.insert_temp(slot(), open));
    }
}

/// The choice of the kind of bolt and of the sizes.
fn choices(ui: &mut Ui, joint: &Joint, open: &mut Open) {
    let mut kind = open.kind;
    let mut between = open.between;
    ui.horizontal(|ui| {
        ui.label(tr("sizing.kind"));
        let picked = list_choice::pick(ui, "sizing", FAMILY_WIDTH, open.kind, KINDS, kind_text);
        kind = picked.unwrap_or(kind);
        let sizes = egui::Checkbox::new(&mut between, tr("sizing.between"));
        let sizes = ui.add_enabled(resizable(joint), sizes);
        sizes.on_hover_text(tr("sizing.between_hint"));
    });
    if kind != open.kind || between != open.between {
        *open = opened(joint, kind, between);
    }
}

fn contents(ui: &mut Ui, joint: &Joint, open: &mut Open, fem: bool) {
    ui.scope(|ui| {
        ui.set_max_width(TEXT_WIDTH);
        hint::text(ui, "sizing.hint");
        choices(ui, joint, open);
        sizing_notes::limits(ui, joint, &open.sheet, fem);
        let strong = ui.visuals().strong_text_color();
        cells::formula_text(ui, &sizing_notes::suggestion(&open.sheet), strong);
    });
    ui.add_space(6.0);
    let sheet = open.sheet.clone();
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| sizing_tables::variants(ui, &sheet, joint, &mut open.chosen));
        ui.add_space(GAP);
        ui.vertical(|ui| {
            let present = sheet.present.as_ref();
            let own = present.map(Variant::name);
            let chosen = open.chosen.map(|(row, column)| &sheet.grid[row][column]);
            let chosen = chosen.filter(|other| Some(other.name()) != own);
            let name = |variant: &Variant| fill("sizing.present", &[&variant.name()]);
            let present = present.map(|variant| Side {
                name: name(variant),
                variant,
            });
            let chosen = chosen.map(|variant| Side {
                name: variant.name(),
                variant,
            });
            sizing_comparison::show(ui, present, chosen, tr("sizing.choose"));
        });
    });
}

/// The joint of the chosen variant, if it can be taken over.
fn chosen<'a>(joint: &Joint, open: &'a Open) -> Option<&'a Joint> {
    let (row, column) = open.chosen?;
    let found = open.sheet.grid[row][column].joint.as_ref()?;
    (found != joint).then_some(found)
}

fn close(context: &Context) {
    context.data_mut(|data| data.remove::<Open>(slot()));
}

/// Draws the window while it is open. `fem` tells whether the joint takes
/// its loads from the finite element model.
pub fn show(ui: &mut Ui, joint: &mut Joint, fem: bool) {
    let context = ui.ctx().clone();
    let stored: Option<Open> = context.data(|data| data.get_temp(slot()));
    let Some(mut open) = stored else {
        return;
    };
    let accent = ui.visuals().selection.bg_fill;
    let frame = egui::Frame::window(ui.style()).stroke(Stroke::new(FRAME_WIDTH, accent));
    let [mut apply, mut cancel] = [false, false];
    let modal = egui::Modal::new(slot().with("window"))
        .frame(frame)
        .backdrop_color(BACKDROP)
        .show(&context, |ui| {
            ui.heading(tr("sizing.title"));
            ui.separator();
            let room = context.content_rect().size() - FRAME_ROOM;
            let height = room.y.clamp(LEAST_HEIGHT, MOST.y.max(LEAST_HEIGHT));
            ui.set_width(room.x.min(MOST.x));
            egui::ScrollArea::both()
                .auto_shrink([false, true])
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| contents(ui, joint, &mut open, fem));
            ui.separator();
            ui.horizontal(|ui| {
                let ready = chosen(joint, &open).is_some();
                let button = egui::Button::new(tr("sizing.apply"));
                let button = ui.add_enabled(ready, button);
                let button = button.on_hover_text(tr("sizing.apply_hint"));
                apply = button
                    .on_disabled_hover_text(tr("sizing.apply_none"))
                    .clicked();
                cancel = ui.button(tr("sizing.cancel")).clicked();
            });
        });
    if apply {
        let taken = chosen(joint, &open).map(|found| sizing::taken(joint, found));
        if let Some(taken) = taken {
            *joint = taken;
        }
    }
    if apply || cancel || modal.should_close() {
        close(&context);
    } else {
        context.data_mut(|data| data.insert_temp(slot(), open));
    }
}
