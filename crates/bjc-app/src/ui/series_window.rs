// BoltJointCheck - crates/bjc-app/src/ui/series_window.rs
// Window that changes one value in steps and shows the reserves as a curve.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window lies over the program, so the joint cannot change while it is
//! open. The model calculation runs again whenever a choice changes. A
//! variant goes into the joint with the button, or all of them go into the
//! queue for the finite element calculation.

use std::sync::Arc;

use bjc_core::coverage::covered;
use bjc_core::fem::MeshLevel;
use bjc_core::model::Joint;
use bjc_core::series::range::Range;
use bjc_core::series::{Follow, Quantity};
use eframe::egui::{self, Color32, Context, Id, Ui};

use super::sizing_comparison::{self, Side};
use super::{cells, dialogs, hint, series_actions, series_chart, series_choices};
use crate::i18n::{fill, tr};
use crate::series::model::{self, Series};
use crate::series::words;
use crate::session::Session;

const BACKDROP: Color32 = Color32::from_black_alpha(170);
/// Room that heading, buttons and margins take, in points.
const FRAME_ROOM: egui::Vec2 = egui::vec2(60.0, 130.0);
/// Size of the contents that shows everything at once.
const MOST: egui::Vec2 = egui::vec2(1340.0, 720.0);
const LEAST_HEIGHT: f32 = 160.0;
const TEXT_WIDTH: f32 = 760.0;
const CHART_WIDTH: f32 = 740.0;
const GAP: f32 = 24.0;

/// What the user chooses for the series.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Choice {
    pub quantity: Quantity,
    pub range: Range,
    pub follow: Follow,
    /// The variants go into the queue.
    pub fem: bool,
    pub mesh: MeshLevel,
}

#[derive(Clone)]
pub(super) struct Open {
    pub choice: Choice,
    /// None while the range has no variants.
    pub series: Option<Arc<Series>>,
    /// The present joint lies within the model calculation.
    covered: bool,
    pub chosen: Option<usize>,
    pub message: Option<String>,
}

fn slot() -> Id {
    Id::unique("series_window")
}

impl Open {
    fn new(joint: &Joint, fem: bool) -> Option<Open> {
        let quantity = series_choices::first(joint)?;
        let covered = covered(joint);
        let mut open = Open {
            choice: Choice {
                quantity,
                range: Range::around(quantity.kind, quantity.value(joint)?),
                follow: Follow::ALL,
                fem: fem || !covered,
                mesh: joint.fem.mesh,
            },
            series: None,
            covered,
            chosen: None,
            message: None,
        };
        open.calculate(joint);
        Some(open)
    }

    /// Calculates the variants of the present choice and suggests one.
    fn calculate(&mut self, joint: &Joint) {
        let Choice {
            quantity,
            range,
            follow,
            ..
        } = self.choice;
        let found = model::series(joint, quantity, range, follow);
        self.series = found.and_then(Result::ok).map(Arc::new);
        let curve = self.series.as_ref().map(|series| &series.curve);
        self.chosen = curve.and_then(|curve| curve.suggestion());
    }
}

/// Opens the window for the joint of the session.
pub fn open(context: &Context, session: &Session) {
    if let Some(open) = Open::new(&session.joint, session.fem.enabled) {
        context.data_mut(|data| data.insert_temp(slot(), open));
    }
}

/// The verdict of the series and what limits it.
fn sentences(ui: &mut Ui, series: &Series, chosen: Option<usize>) {
    let strong = ui.visuals().strong_text_color();
    if let Some(text) = words::fulfilled(&series.curve) {
        ui.strong(text);
    }
    let tightest = chosen.and_then(|place| words::tightest(&series.curve, place));
    if let Some(text) = tightest {
        cells::formula_text(ui, &text, strong);
    }
}

fn contents(ui: &mut Ui, joint: &Joint, open: &mut Open) {
    let before = open.choice;
    ui.scope(|ui| {
        ui.set_max_width(TEXT_WIDTH);
        hint::text(ui, "series.hint");
        series_choices::show(ui, joint, &mut open.choice);
        let warn = ui.visuals().warn_fg_color;
        if !open.covered {
            cells::formula_text(ui, tr("series.outside"), warn);
        }
        if open.choice.fem && !open.covered && open.choice.mesh == MeshLevel::Coarse {
            cells::formula_text(ui, tr("series.both_meshes"), warn);
        }
    });
    let choice = open.choice;
    if (choice.quantity, choice.range, choice.follow)
        != (before.quantity, before.range, before.follow)
    {
        open.calculate(joint);
    }
    ui.add_space(6.0);
    let Some(series) = open.series.clone() else {
        return;
    };
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            series_chart::show(ui, CHART_WIDTH, &series.curve, &mut open.chosen);
            ui.set_max_width(CHART_WIDTH);
            sentences(ui, &series, open.chosen);
        });
        ui.add_space(GAP);
        ui.vertical(|ui| comparison(ui, &series, open.chosen));
    });
}

fn comparison(ui: &mut Ui, series: &Series, chosen: Option<usize>) {
    let curve = &series.curve;
    let value = |value: f64| words::value(value, &curve.unit);
    let own = value(curve.present);
    let present = series.present.as_ref().map(|variant| Side {
        name: fill("sizing.present", &[&own]),
        variant,
    });
    let other = chosen.and_then(|place| {
        let point = &curve.points[place];
        let variant = series.variants[place].as_ref()?;
        let differs = point.value != curve.present;
        let name = value(point.value);
        differs.then_some(Side { name, variant })
    });
    sizing_comparison::show(ui, present, other, tr("series.choose"));
}

/// Draws the window while it is open.
pub fn show(ui: &mut Ui, session: &mut Session) {
    let context = ui.ctx().clone();
    let stored: Option<Open> = context.data(|data| data.get_temp(slot()));
    let Some(mut open) = stored else {
        return;
    };
    let mut closes = false;
    let modal = egui::Modal::new(slot().with("window"))
        .frame(dialogs::frame(ui))
        .backdrop_color(BACKDROP)
        .show(&context, |ui| {
            ui.heading(tr("series.title"));
            ui.separator();
            let room = context.content_rect().size() - FRAME_ROOM;
            let height = room.y.clamp(LEAST_HEIGHT, MOST.y);
            ui.set_width(room.x.min(MOST.x));
            egui::ScrollArea::both()
                .auto_shrink([false, true])
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| contents(ui, &session.joint, &mut open));
            ui.separator();
            if let Some(message) = &open.message {
                ui.label(message);
            }
            closes = series_actions::show(ui, session, &mut open);
        });
    if closes || modal.should_close() {
        context.data_mut(|data| data.remove::<Open>(slot()));
    } else {
        context.data_mut(|data| data.insert_temp(slot(), open));
    }
}
