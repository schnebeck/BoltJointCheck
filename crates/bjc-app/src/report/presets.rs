// BoltJointCheck - crates/bjc-app/src/report/presets.rs
// Preset values of the program and the source of each of them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A value that nobody measures, such as a friction or the tightening
//! factor, starts from a preset. The report names the source of every
//! preset that a joint keeps.

use bjc_core::assembly::Assembly;
use bjc_core::fastener::Fastener;
use bjc_core::model::Joint;

use super::content::Block;
use crate::i18n::{fill, tr};
use crate::texts::plain_number as number;

/// Largest difference at which two values count as the same.
const SAME: f64 = 1e-9;

/// Name of the tightening factor.
const FACTOR: &str = "assembly.tightening_factor";

/// Name of a value, the text of the source of its preset, and how to read it.
pub(super) type Preset<T> = (&'static str, &'static str, fn(&T) -> f64);

pub(super) const OF_TYPE: [Preset<Fastener>; 4] = [
    (
        "assembly.friction_thread",
        "origin.source_friction",
        |kind| kind.friction_thread,
    ),
    ("assembly.friction_head", "origin.source_friction", |kind| {
        kind.friction_head
    }),
    (FACTOR, "origin.source_tightening", |kind| {
        kind.tightening_factor
    }),
    (
        "assembly.utilization",
        "origin.source_utilization",
        |kind| kind.utilization,
    ),
];

pub(super) const OF_JOINT: [Preset<Assembly>; 3] = [
    (
        "assembly.friction_interface",
        "origin.source_interface",
        |joint| joint.friction_interface,
    ),
    ("assembly.slip_required", "origin.source_slip", |joint| {
        joint.slip_required
    }),
    ("assembly.load_ratio", "origin.source_load_ratio", |joint| {
        joint.load_ratio
    }),
];

/// Whether a value stands as the program presets it.
pub(super) fn kept(value: f64, preset: f64) -> bool {
    (value - preset).abs() <= SAME
}

/// One source with the values that keep its preset.
struct Source {
    text: &'static str,
    names: Vec<String>,
    value: f64,
}

fn add(found: &mut Vec<Source>, name: &str, text: &'static str, value: f64) {
    let same = found
        .iter_mut()
        .find(|source| source.text == text && kept(source.value, value));
    match same {
        Some(source) if source.names.iter().any(|known| known == name) => {}
        Some(source) => source.names.push(name.to_string()),
        None => found.push(Source {
            text,
            names: vec![name.to_string()],
            value,
        }),
    }
}

/// The note below the table of the values: what a preset is, and the
/// source of each preset that the joint keeps. Presets of one source and
/// one value share a line.
pub(super) fn sources(joint: &Joint) -> Vec<Block> {
    let kind = Fastener::default();
    let usual = Assembly::default();
    let mut found = Vec::new();
    for index in joint.used_fasteners() {
        let own = &joint.fasteners[index];
        for (key, text, read) in OF_TYPE {
            // A factor that follows the chosen method is no preset.
            let chosen = key == FACTOR && own.tightening_method.is_some();
            if !chosen && kept(read(own), read(&kind)) {
                add(&mut found, tr(key), text, read(&kind));
            }
        }
    }
    for (key, text, read) in OF_JOINT {
        if kept(read(&joint.assembly), read(&usual)) {
            add(&mut found, tr(key), text, read(&usual));
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    let mut blocks = vec![Block::Text(fill("origin.note", &[tr("origin.proposed")]))];
    let joiner = format!(" {} ", tr("origin.and"));
    for source in found {
        let names = source.names.join(&joiner);
        let line = fill(source.text, &[&names, &number(source.value)]);
        blocks.push(Block::Point(line));
    }
    blocks
}
