// BoltJointCheck - crates/bjc-app/src/basis.rs
// What a calculation takes as given and what it leaves out, as short points.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The points depend on the joint: a concentric joint names nothing of the
//! eccentric case, a joint at room temperature nothing of the heat. Window
//! and report show the same points.

use bjc_core::assembly::JointKind;
use bjc_core::calc::CalcKind;
use bjc_core::fastener::Fastener;
use bjc_core::introduction::Introduction;
use bjc_core::model::{Joint, ROOM_TEMPERATURE};

use crate::i18n::tr;

/// The fastener types that bolts of the joint use.
fn used(joint: &Joint) -> Vec<&Fastener> {
    let indices = joint.used_fasteners();
    let found = indices
        .iter()
        .filter_map(|&index| joint.fasteners.get(index));
    found.collect()
}

/// Whether a part or a bolt leaves the room temperature in service.
fn warm(joint: &Joint) -> bool {
    let bodies = joint.bodies.iter().map(|body| body.temperature);
    let bolts = used(joint).into_iter().map(|kind| kind.temperature);
    bodies.chain(bolts).any(|value| value != ROOM_TEMPERATURE)
}

/// Whether a load pushes along the interface or turns about its normal.
fn transverse(joint: &Joint) -> bool {
    let pushes = |load: &bjc_core::model::Load| {
        load.force[0] != 0.0 || load.force[2] != 0.0 || load.moment[1] != 0.0
    };
    joint.loads.iter().any(pushes)
}

fn single(joint: &Joint) -> Vec<&'static str> {
    let kinds = used(joint);
    let tapped = joint.assembly.joint_kind == JointKind::Tapped;
    let has = |test: fn(&Fastener) -> bool| kinds.iter().any(|kind| test(kind));
    let given = joint.assembly.introduction != Introduction::RigidModel;
    let is_warm = warm(joint);
    let points = [
        (true, "basis.loads"),
        (has(|kind| kind.eccentric.is_none()), "basis.concentric"),
        (has(|kind| kind.eccentric.is_some()), "basis.eccentric"),
        (
            has(|kind| kind.eccentric.is_some()),
            "basis.eccentric_checks",
        ),
        (!given, "basis.introduction_rigid"),
        (given, "basis.introduction"),
        (true, "basis.clamp"),
        (true, "basis.plates"),
        (has(|kind| kind.counterbore.is_some()), "basis.counterbore"),
        (has(|kind| kind.cone().is_some()), "basis.countersunk"),
        (
            tapped && has(|kind| kind.interface_bearing.is_some()),
            "basis.interface_bearing",
        ),
        (!tapped, "basis.nut"),
        (tapped, "basis.engagement"),
        (transverse(joint), "basis.slipped"),
        (is_warm, "basis.thermal"),
        (!is_warm, "basis.room"),
    ];
    let holds = points.into_iter().filter(|(holds, _)| *holds);
    holds.map(|(_, key)| tr(key)).collect()
}

/// What the calculation takes as given.
pub fn taken(kind: CalcKind, joint: &Joint) -> Vec<&'static str> {
    match kind {
        CalcKind::RigidBody => vec![tr("basis.rigid")],
        CalcKind::BeddedBeam => vec![tr("basis.bedded")],
        CalcKind::SingleBolt => single(joint),
    }
}

/// What the verification of the bolts leaves out; `fem` tells whether its
/// loads come from the finite element calculation.
pub fn omitted(joint: &Joint, fem: bool) -> Vec<&'static str> {
    let is_warm = warm(joint);
    let points = [
        (!fem, "basis.without_bending"),
        (!fem, "basis.without_opening"),
        (true, "basis.without_relaxation"),
        (is_warm && !fem, "basis.without_heat"),
        (is_warm && fem, "basis.without_temperature"),
        (true, "basis.without_loosening"),
        (true, "basis.without_parts"),
    ];
    let holds = points.into_iter().filter(|(holds, _)| *holds);
    holds.map(|(_, key)| tr(key)).collect()
}
