// BoltJointCheck - crates/bjc-app/src/report/cover.rs
// First page of the report: what was calculated, the verdict, the signatures, the safeties, the assembly.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::card;
use super::content::{Block, Meta};
use super::margins;
use super::safeties;
use crate::checksum;
use crate::fem_messages::mesh_text;
use crate::i18n::{fill, tr};
use crate::markup;
use crate::session::{Checked, Session};
use crate::verdict::{self, Outcome};
use crate::verified;

/// One entry of the title block; an empty value leaves room for handwriting.
pub struct Field {
    pub label: String,
    pub value: String,
}

/// One line for a signature with the name that is known.
pub struct Signature {
    pub role: String,
    pub name: String,
}

fn field(key: &'static str, value: &str) -> Field {
    Field {
        label: tr(key).to_string(),
        value: markup::literal(value.trim()),
    }
}

fn fields(session: &Session, meta: &Meta) -> Vec<Field> {
    let document = &session.document;
    let file = meta.file.as_deref();
    let made = fill("report.made_with", &[&super::program(), &meta.date]);
    let digits = checksum::of(&session.project());
    let mut found = vec![
        field("document.project", &document.project),
        field("document.drawing", &document.drawing),
        field("document.part", &document.part),
        field("document.revision", &document.revision),
        field("report.company", &session.author.office()),
        field("report.file", file.unwrap_or(tr("report.unsaved"))),
        field("report.program_field", &made),
        field("report.checksum", &digits.unwrap_or_default()),
    ];
    let method = if session.fem.enabled {
        fill("report.method_fem", &[mesh_text(session.joint.fem.mesh)])
    } else {
        tr("report.method_rigid").to_string()
    };
    found.extend([
        field("report.method", &method),
        field("report.rules", tr("report.rules_text")),
    ]);
    found
}

fn signatures(session: &Session) -> Vec<Signature> {
    let line = |key: &'static str, name: &str| Signature {
        role: tr(key).to_string(),
        name: markup::literal(name.trim()),
    };
    // The release is signed by hand; its name is not known beforehand.
    vec![
        line("report.made_by", &session.author.name),
        line("report.checked_by", &session.document.checker),
        line("report.released_by", ""),
    ]
}

pub(super) fn blocks(session: &Session, checked: &Checked, meta: &Meta) -> Vec<Block> {
    let mut blocks = vec![
        Block::Title(tr("report.title").to_string()),
        Block::Fields(fields(session, meta)),
    ];
    let found = verdict::of(session, checked);
    let passed = found
        .as_ref()
        .is_some_and(|found| found.outcome == Outcome::Passed);
    let shown = found.map(|mut found| {
        if !found.details.is_empty() {
            found.lines.push(tr("report.see_backing").to_string());
        }
        Block::Verdict(found)
    });
    blocks.extend(shown);
    blocks.push(Block::Signatures(signatures(session)));
    let tables = verified::check_tables(session, checked);
    if tables.is_empty() {
        blocks.push(Block::Text(tr("report.no_checks").to_string()));
    } else {
        blocks.push(Block::Heading(tr("report.safeties").to_string()));
        let (shown, found) = safeties::table(session, checked, &tables);
        let sentence = margins::sentence(&found).filter(|_| passed);
        blocks.push(Block::Table(shown));
        blocks.extend(sentence.map(Block::Text));
        let open = safeties::unchecked(&tables).into_iter();
        blocks.extend(open.map(Block::Text));
    }
    if !checked.issues.is_empty() {
        // As many as the chapter shows: alike findings count once.
        let count = crate::issue_groups::grouped(&checked.issues)
            .len()
            .to_string();
        blocks.push(Block::Text(fill("report.findings", &[&count])));
    }
    blocks.extend(card::blocks(session));
    blocks.push(Block::PageBreak);
    blocks
}
