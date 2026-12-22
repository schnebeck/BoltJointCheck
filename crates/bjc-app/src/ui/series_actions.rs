// BoltJointCheck - crates/bjc-app/src/ui/series_actions.rs
// Buttons of the window of a series.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::Joint;
use eframe::egui::{Button, Ui};

use super::series_files;
use super::series_window::Open;
use crate::i18n::tr;
use crate::session::Session;

/// The joint of the chosen variant, if it can be taken over.
fn taken(joint: &Joint, open: &Open) -> Option<Joint> {
    let series = open.series.as_ref()?;
    let place = open.chosen?;
    let found = series.joints.get(place)?;
    (found != joint && series.fits(place)).then(|| found.clone())
}

/// The buttons at the lower edge; true when the window closes.
pub(super) fn show(ui: &mut Ui, session: &mut Session, open: &mut Open) -> bool {
    let mut closes = false;
    ui.horizontal(|ui| {
        let joint = taken(&session.joint, open);
        let button = ui.add_enabled(joint.is_some(), Button::new(tr("series.apply")));
        let button = button.on_hover_text(tr("series.apply_hint"));
        let button = button.on_disabled_hover_text(tr("series.apply_none"));
        if let (true, Some(joint)) = (button.clicked(), joint) {
            session.joint = joint;
            closes = true;
        }
        let series = open.series.clone();
        let ready = open.choice.fem && series.is_some();
        let button = ui.add_enabled(ready, Button::new(tr("series.queue")));
        let button = button.on_hover_text(tr("series.queue_hint"));
        let button = button.on_disabled_hover_text(tr("series.queue_blocked"));
        if let (true, Some(series)) = (button.clicked(), &series) {
            match series_files::add_to_queue(session, series, open.choice.mesh) {
                Ok(added) => closes = added,
                Err(message) => open.message = Some(message),
            }
        }
        let button = ui.add_enabled(series.is_some(), Button::new(tr("result.csv")));
        if let (true, Some(series)) = (button.clicked(), &series) {
            open.message = series_files::export(session, &series.curve).or(open.message.take());
        }
        closes |= ui.button(tr("sizing.cancel")).clicked();
    });
    closes
}
