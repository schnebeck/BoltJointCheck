// BoltJointCheck - crates/bjc-app/src/ui/seat_choice.rs
// Choice of the seat of the head of a bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The seat sits in the line of the bolt; a pattern that uses the bolt of
//! a pattern above takes its seat with it.

use bjc_core::fastener::Fastener;
use bjc_core::seat::Seat;
use eframe::egui::Ui;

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

/// The choice of the seat; the picked seat if it changed.
pub fn pick(ui: &mut Ui, current: Seat) -> Option<Seat> {
    let shown = ui.scope(|ui| list_choice::pick(ui, "seat", WIDTH, current, Seat::ALL, seat_text));
    let picked = shown.inner;
    shown.response.on_hover_text(tr("seat.hint"));
    picked.filter(|seat| *seat != current)
}
