// BoltJointCheck - crates/bjc-app/src/ui/series_results.rs
// Curve of a series that the queue has calculated.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The curve follows the queue: every finished variant adds its point.

use eframe::egui::{Button, Id, Modal, Ui};

use super::{cells, dialogs, series_chart, series_files};
use crate::i18n::tr;
use crate::series::{kept, words};
use crate::session::Session;

const WIDTH: f32 = 860.0;
const MARGIN: f32 = 60.0;

/// Draws the window while a series is chosen and returns the place of a
/// project to open.
pub(super) fn show(ui: &mut Ui, session: &mut Session) -> Option<usize> {
    let path = session.queue_view.series.clone()?;
    let entries = session.queue.entries();
    let index = entries.iter().position(|own| own.listed.path == path);
    let places = index.map(|index| kept::places(&session.queue, index));
    let places = places.unwrap_or_default();
    let Some(curve) = kept::curve(&session.queue, &places) else {
        session.queue_view.series = None;
        return None;
    };
    let mut chosen = places.iter().position(|place| Some(*place) == index);
    let mut message = None;
    let [mut opens, mut closes] = [false, false];
    let width = WIDTH.min(ui.ctx().content_rect().width() - MARGIN);
    let content = |ui: &mut Ui| {
        ui.heading(tr("series.title"));
        ui.separator();
        ui.set_width(width);
        series_chart::show(ui, width, &curve, &mut chosen);
        if let Some(text) = words::fulfilled(&curve) {
            ui.strong(text);
        }
        if let Some(text) = chosen.and_then(|place| words::tightest(&curve, place)) {
            let strong = ui.visuals().strong_text_color();
            cells::formula_text(ui, &text, strong);
        }
        ui.separator();
        ui.horizontal(|ui| {
            let button = ui.add_enabled(chosen.is_some(), Button::new(tr("queue.show")));
            opens = button.on_hover_text(tr("queue.show_hint")).clicked();
            if ui.button(tr("result.csv")).clicked() {
                message = series_files::export(session, &curve);
            }
            closes = ui.button(tr("sizing.cancel")).clicked();
        });
    };
    let modal = Modal::new(Id::unique("series_results"))
        .frame(dialogs::frame(ui))
        .show(&ui.ctx().clone(), content);
    if message.is_some() {
        session.queue.message = message;
    }
    let place = chosen.map(|place| places[place]);
    if let Some(place) = place {
        let path = session.queue.entries()[place].listed.path.clone();
        session.queue_view.series = Some(path.clone());
        session.queue_view.chosen = Some(path);
    }
    if opens || closes || modal.should_close() {
        session.queue_view.series = None;
    }
    place.filter(|_| opens)
}
