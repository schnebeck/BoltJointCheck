// BoltJointCheck - crates/bjc-app/src/report/backing.rs
// What the bolt loads of the finite element model rest on.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The chapter follows the first page when the finite element method
//! distributes the loads: the proofs in a table, the control calculation
//! where there is one, and the reasons that the verdict gives.

use super::content::{Block, TextTable};
use crate::i18n::tr;
use crate::proofs::{self, Found};
use crate::session::{Checked, Session};
use crate::verdict;

fn found_text(found: Found) -> &'static str {
    match found {
        Found::Holds => tr("verdict.fulfilled"),
        Found::Fails => tr("verdict.failed"),
        Found::Missing => tr("proof.missing"),
        Found::Pending => tr("proof.pending"),
    }
}

pub(super) fn blocks(session: &Session, checked: &Checked) -> Vec<Block> {
    let proofs = proofs::of(session);
    if !session.verifies() || proofs.is_empty() {
        return Vec::new();
    }
    let rows = proofs.iter().map(|proof| {
        vec![
            proof.name.to_string(),
            proof.value.clone(),
            proof.allowed.clone(),
            found_text(proof.found).to_string(),
        ]
    });
    let head = [
        "proof.head_name",
        "proof.head_value",
        "proof.head_allowed",
        "proof.head_verdict",
    ];
    let table = TextTable {
        caption: String::new(),
        head: head.map(|key| tr(key).to_string()).to_vec(),
        numeric: vec![false; head.len()],
        rows: rows.collect(),
    };
    let mut blocks = vec![
        Block::Heading(tr("proof.title").to_string()),
        Block::Table(table),
    ];
    let details = verdict::of(session, checked).map(|found| found.details);
    let details = details.unwrap_or_default();
    blocks.extend(details.into_iter().map(Block::Text));
    blocks
}
