// BoltJointCheck - crates/bjc-app/src/ui/bedded_choice.rs
// Switch of the bolt row model beside the method of the load distribution.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bolt row model gives the axial bolt loads of a flange that bends
//! over its bolts. It runs beside the chosen method of the load
//! distribution, which still supplies the transverse loads and the loads
//! of the single-bolt verification. Only a row of equal pitch can choose
//! it; any other pattern shows the switch greyed out and unticked, while
//! the stored choice stays for the moment the bolts form a row again.

use bjc_core::calc::bedded_fit::RowFit;
use eframe::egui::{Checkbox, Ui};

use crate::i18n::{fill, tr};

/// Plain-language reason why the bolts form no row of equal pitch.
pub fn fit_text(fit: RowFit) -> &'static str {
    match fit {
        RowFit::Row => "",
        RowFit::NoBolts => tr("row_fit.no_bolts"),
        RowFit::OneBolt => tr("row_fit.one_bolt"),
        RowFit::Circle => tr("row_fit.circle"),
        RowFit::Grid => tr("row_fit.grid"),
        RowFit::UnequalPitch => tr("row_fit.unequal_pitch"),
        RowFit::OffLine => tr("row_fit.off_line"),
    }
}

/// The switch below the method choice; `enabled` is the stored choice.
pub fn show(ui: &mut Ui, fit: RowFit, enabled: &mut bool) {
    intro(ui);
    let fits = fit == RowFit::Row;
    let mut unavailable = false;
    let value = if fits { enabled } else { &mut unavailable };
    let switch = ui.add_enabled(fits, Checkbox::new(value, tr("calc.bedded")));
    let switch = switch.on_hover_text(tr("calc.bedded_hint"));
    let reason = fill("calc.bedded_disabled", &[fit_text(fit)]);
    switch.on_disabled_hover_text(format!("{reason}\n\n{}", tr("calc.bedded_hint")));
}

fn intro(ui: &mut Ui) {
    ui.add_space(4.0);
    ui.label(tr("calc.bedded_intro"));
}
