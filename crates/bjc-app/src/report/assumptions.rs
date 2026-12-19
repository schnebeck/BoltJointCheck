// BoltJointCheck - crates/bjc-app/src/report/assumptions.rs
// Chapter of the report on what the calculation takes as given and leaves out.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The values that nobody measures, such as friction and tightening
//! factor, stand in one table with the value the program proposes, so that
//! a reader sees which of them were set for this joint.

use bjc_core::assembly::Assembly;
use bjc_core::calc::CalcKind;
use bjc_core::data::embedding::{guide, Loading, Roughness};
use bjc_core::fastener::Fastener;
use bjc_core::model::Joint;

use super::content::{Block, TextTable};
use crate::basis;
use crate::i18n::{fill, tr};
use crate::markup;
use crate::session::{Checked, Session};
use crate::texts::{plain_number as number, with_unit};

/// Largest difference at which two values count as the same.
const SAME: f64 = 1e-9;
/// Largest difference in mm to a guide value of the embedding, which the
/// guideline gives in half micrometres.
const SAME_EMBEDDING: f64 = 1e-6;
const MM_PER_MICROMETRE: f64 = 0.001;

/// Name of a value and how to read it.
type Value<T> = (&'static str, fn(&T) -> f64);

const OF_TYPE: [Value<Fastener>; 4] = [
    ("assembly.friction_thread", |kind| kind.friction_thread),
    ("assembly.friction_head", |kind| kind.friction_head),
    ("assembly.tightening_factor", |kind| kind.tightening_factor),
    ("assembly.utilization", |kind| kind.utilization),
];
const OF_JOINT: [Value<Assembly>; 3] = [
    ("assembly.friction_interface", |joint| {
        joint.friction_interface
    }),
    ("assembly.slip_required", |joint| joint.slip_required),
    ("assembly.load_ratio", |joint| joint.load_ratio),
];

/// The row of one value beside the one that the program proposes.
fn row<T>(subject: &str, (key, read): Value<T>, own: &T, proposed: &T) -> Vec<String> {
    let [value, usual] = [read(own), read(proposed)];
    let origin = if (value - usual).abs() <= SAME {
        "origin.proposed"
    } else {
        "origin.own"
    };
    vec![
        tr(key).to_string(),
        subject.to_string(),
        number(value),
        number(usual),
        tr(origin).to_string(),
    ]
}

/// The amount of embedding; its guide values depend on the surfaces.
fn embedding(joint: &Joint, kind: &Fastener) -> Vec<String> {
    let pairs = Roughness::ALL
        .iter()
        .flat_map(|rough| Loading::ALL.iter().map(move |loading| (*rough, *loading)));
    let guided = pairs
        .map(|(rough, loading)| guide(joint, kind, rough, loading))
        .any(|value| (value - kind.embedding).abs() <= SAME_EMBEDDING);
    let origin = if guided { "origin.guide" } else { "origin.own" };
    vec![
        with_unit(tr("assembly.embedding"), tr("unit.micrometre")),
        markup::literal(&kind.name),
        number(kind.embedding / MM_PER_MICROMETRE),
        String::new(),
        tr(origin).to_string(),
    ]
}

fn values(joint: &Joint) -> TextTable {
    let proposed = Fastener::default();
    let mut rows = Vec::new();
    for index in joint.used_fasteners() {
        let kind = &joint.fasteners[index];
        let name = markup::literal(&kind.name);
        rows.extend(OF_TYPE.map(|value| row(&name, value, kind, &proposed)));
        rows.push(embedding(joint, kind));
    }
    let usual = Assembly::default();
    let whole = tr("origin.whole_joint");
    rows.extend(OF_JOINT.map(|value| row(whole, value, &joint.assembly, &usual)));
    let head = [
        "col.quantity",
        "origin.holds_for",
        "col.value",
        "origin.proposal",
        "origin.title",
    ];
    TextTable {
        caption: tr("origin.caption").to_string(),
        head: head.map(|key| tr(key).to_string()).to_vec(),
        numeric: vec![false, false, true, true, false],
        rows,
    }
}

fn points(blocks: &mut Vec<Block>, title: &'static str, points: Vec<&'static str>) {
    blocks.push(Block::Text(tr(title).to_string()));
    let point = |text: &str| Block::Point(text.to_string());
    blocks.extend(points.into_iter().map(point));
}

/// The chapter; the calculation of the bolt row and the finite element
/// calculation name their own basis beside their results.
pub(super) fn blocks(session: &Session, checked: &Checked) -> Vec<Block> {
    let joint = &session.joint;
    let mut blocks = vec![Block::Heading(tr("basis.title").to_string())];
    let kinds = checked.runs.iter().map(|run| run.kind);
    let own = kinds.filter(|kind| *kind != CalcKind::BeddedBeam);
    let mut taken: Vec<&str> = own.flat_map(|kind| basis::taken(kind, joint)).collect();
    if session.fem.enabled {
        taken.push(tr("basis.from_fem"));
        taken.push(tr("basis.fem_opening"));
    }
    points(&mut blocks, "basis.taken", taken);
    if session.verifies() {
        let omitted = basis::omitted(joint, session.fem.enabled);
        points(&mut blocks, "basis.omitted", omitted);
        blocks.push(Block::Table(values(joint)));
        blocks.push(Block::Text(fill("origin.note", &[tr("origin.proposed")])));
    }
    blocks
}
