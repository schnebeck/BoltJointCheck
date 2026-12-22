// BoltJointCheck - crates/bjc-app/src/report/card.rs
// Assembly instructions of the report: bolt, friction, tightening torque.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The card holds what the workshop needs, one column for every fastener
//! type in use. The tightening torque belongs to the permitted preload at
//! the smallest coefficients of friction; it is rounded down, so that the
//! printed value never exceeds the calculated one.

use bjc_core::calc::single::Verification;
use bjc_core::fastener::Fastener;
use bjc_core::model::Joint;

use super::content::{Block, TextTable};
use crate::i18n::{fill, tr};
use crate::markup;
use crate::session::Session;
use crate::texts::{head_kind_text, plain_number as number, thread_name, turned_text};
use crate::tightening_texts::method_text;
use crate::verified;

/// Largest number of types in one table.
const TYPES_PER_TABLE: usize = 3;
const NMM_PER_NM: f64 = 1000.0;
const N_PER_KN: f64 = 1000.0;
/// Digits that a torque and a preload keep.
const DIGITS: i32 = 3;

/// The value rounded down to `DIGITS` significant digits.
pub fn rounded_down(value: f64) -> f64 {
    if value <= 0.0 {
        return 0.0;
    }
    let place = value.log10().floor() as i32 + 1 - DIGITS;
    let step = 10f64.powi(place);
    // The small share keeps 520 from turning into 519 by a rounding error.
    (value / step + 1e-9).floor() * step
}

/// One type with its verification.
struct Entry<'a> {
    joint: &'a Joint,
    kind: &'a Fastener,
    found: &'a Verification,
}

impl Entry<'_> {
    fn count(&self) -> String {
        let bolts = self.joint.bolts();
        let own = bolts
            .iter()
            .filter(|bolt| bolt.fastener == self.found.fastener);
        own.count().to_string()
    }

    /// A tightening beyond the yield point is controlled by angle or yield.
    fn torque(&self) -> String {
        if self.found.checks.yielding.is_some() {
            return tr("card.yield_controlled").to_string();
        }
        let torque = rounded_down(self.found.preload.torque / NMM_PER_NM);
        fill("card.newton_metres", &[&number(torque)])
    }

    /// The preload that the scatter of the tightening leaves.
    fn preload(&self) -> String {
        let most = self.found.preload.permitted / N_PER_KN;
        let least = most / self.kind.tightening_factor;
        let ends = [rounded_down(least), rounded_down(most)].map(number);
        fill("card.preload_range", &[&ends[0], &ends[1]])
    }

    fn nut(&self) -> String {
        if self.joint.assembly.has_nut() {
            let class = self.kind.nut.class.designation();
            fill("card.nut_class", &[class])
        } else {
            tr("card.tapped").to_string()
        }
    }

    fn washers(&self) -> String {
        let head = self.kind.washer_head.as_ref().map(|_| "card.under_head");
        let nut = self.kind.nut_washer(self.joint.assembly.joint_kind);
        let nut = nut.map(|_| "card.under_nut");
        let places: Vec<&str> = [head, nut].into_iter().flatten().map(tr).collect();
        if places.is_empty() {
            tr("card.none").to_string()
        } else {
            places.join(", ")
        }
    }
}

fn table(entries: &[Entry]) -> TextTable {
    let row = |key: &'static str, cell: &dyn Fn(&Entry) -> String| {
        let mut cells = vec![tr(key).to_string()];
        cells.extend(entries.iter().map(cell));
        cells
    };
    let rows = vec![
        row("sym.torque", &|entry| entry.torque()),
        row("card.preload", &|entry| entry.preload()),
        row("tightening.method", &|entry| {
            let method = entry.kind.tightening_method;
            let named = method.map(|_| method_text(method));
            named.unwrap_or(tr("tightening.open")).to_string()
        }),
        row("assembly.tightening_factor", &|entry| {
            number(entry.kind.tightening_factor)
        }),
        row("assembly.friction_thread", &|entry| {
            number(entry.kind.friction_thread)
        }),
        row("assembly.friction_head", &|entry| {
            number(entry.kind.friction_head)
        }),
        row("fastener.bolts", &|entry| entry.count()),
        row("card.bolt", &|entry| {
            let thread = thread_name(entry.kind.diameter, entry.kind.pitch);
            let length = number(entry.kind.bolt_length);
            let class = entry.kind.strength.designation();
            fill("card.designation", &[&thread, &length, class])
        }),
        row("assembly.head_kind", &|entry| {
            head_kind_text(entry.kind.head_kind).to_string()
        }),
        row("card.nut", &|entry| entry.nut()),
        row("card.washers", &|entry| entry.washers()),
        row("assembly.turned", &|entry| {
            let part = entry.kind.turned_part(entry.joint.assembly.joint_kind);
            turned_text(part).to_string()
        }),
    ];
    let mut head = vec![tr("col.quantity").to_string()];
    head.extend(
        entries
            .iter()
            .map(|entry| markup::literal(&entry.kind.name)),
    );
    TextTable {
        caption: String::new(),
        numeric: vec![false; head.len()],
        head,
        rows,
    }
}

/// The card with its heading; nothing without a verification.
pub(super) fn blocks(session: &Session) -> Vec<Block> {
    let joint = &session.joint;
    let found = verified::verifications(session);
    let entry = |found| Entry::of(joint, found);
    let entries: Vec<Entry> = found.iter().filter_map(entry).collect();
    if entries.is_empty() {
        return Vec::new();
    }
    let mut blocks = vec![Block::Heading(tr("card.title").to_string())];
    let tables = entries.chunks(TYPES_PER_TABLE).map(table);
    blocks.extend(tables.map(Block::Table));
    blocks.push(Block::Text(tr("card.note").to_string()));
    if entries.iter().any(|entry| entry.kind.cone().is_some()) {
        blocks.push(Block::Text(tr("card.cone_note").to_string()));
    }
    blocks
}

impl<'a> Entry<'a> {
    fn of(joint: &'a Joint, found: &'a Verification) -> Option<Entry<'a>> {
        let kind = joint.fasteners.get(found.fastener)?;
        Some(Entry { joint, kind, found })
    }
}
