// MCalc - crates/mcalc-app/src/ui/seat_choice.rs
// Choice of the seat of the head in the row of a bolt pattern.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The row shows the seat of its fastener type and changes it directly;
//! `mcalc_core::seat::seat_pattern` decides whether the type changes, is
//! copied or another type is chosen.

use eframe::egui::Ui;
use mcalc_core::fastener::Fastener;
use mcalc_core::seat::Seat;

use super::list_choice;
use crate::i18n::tr;

const WIDTH: f32 = 90.0;

pub fn seat_text(seat: Seat) -> &'static str {
    match seat {
        Seat::Face => tr("seat.face"),
        Seat::Counterbore => tr("seat.counterbore"),
        Seat::Countersink => tr("seat.countersink"),
    }
}

/// The seat of the type `fastener`, empty for a missing type.
pub fn text_of(fasteners: &[Fastener], fastener: usize) -> &'static str {
    fasteners
        .get(fastener)
        .map_or("", |kind| seat_text(Seat::of(kind)))
}

/// The choice of the seat of the row `index`; the picked seat if it changed.
pub fn show(ui: &mut Ui, index: usize, fastener: Option<&Fastener>) -> Option<Seat> {
    let Some(kind) = fastener else {
        ui.label("");
        return None;
    };
    let current = Seat::of(kind);
    let salt = ("pattern_seat", index);
    let shown = ui.scope(|ui| list_choice::pick(ui, salt, WIDTH, current, Seat::ALL, seat_text));
    let picked = shown.inner;
    shown.response.on_hover_text(tr("seat.hint"));
    picked.filter(|seat| *seat != current)
}
