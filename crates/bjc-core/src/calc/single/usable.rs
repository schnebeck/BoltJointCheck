// BoltJointCheck - crates/bjc-core/src/calc/single/usable.rs
// Values of the assembly and the fastener that the single-bolt formulas
// divide by or scale with.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::assembly::{Assembly, JointKind};
use crate::fastener::Fastener;

fn all_positive(values: &[f64]) -> bool {
    values.iter().all(|value| *value > 0.0)
}

/// Values that divide or scale in the formulas have to be usable.
pub fn assembly_usable(assembly: &Assembly) -> bool {
    let ratio_valid = (-1.0..=1.0).contains(&assembly.load_ratio);
    assembly.friction_interface > 0.0
        && ratio_valid
        && assembly.interfaces >= 1.0
        && assembly.clamp_load >= 0.0
        && assembly.introduction.usable()
}

pub fn fastener_usable(fastener: &Fastener, kind: JointKind) -> bool {
    let positive = all_positive(&[
        fastener.modulus_bolt,
        fastener.friction_thread,
        fastener.friction_head,
        fastener.utilization,
        fastener.bolt_length,
        fastener.expansion,
    ]);
    positive
        && fastener.tightening_factor >= 1.0
        && fastener.shank_length >= 0.0
        && fastener.embedding >= 0.0
        && fastener.nut.bearing_diameter > 0.0
        && fastener.washers(kind).all(|washer| washer.usable())
}
