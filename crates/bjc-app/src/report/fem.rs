// BoltJointCheck - crates/bjc-app/src/report/fem.rs
// Chapter of the report for the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::Joint;

use super::content::{result_table, Block};
use super::pictures::pictures;
use crate::fem_basis::paragraphs;
use crate::fem_messages::{failure_text, mesh_text, notes};
use crate::fem_run::State;
use crate::fem_tables::tables;
use crate::fem_verify;
use crate::i18n::{fill, tr};
use crate::markup;
use crate::messages;
use crate::session::Session;
use crate::ui::input_fem::face_text;

/// Held face, face of the loads and mesh level in one sentence.
fn setup_text(joint: &Joint) -> String {
    let name = |index: usize| {
        let body = joint.bodies.get(index);
        body.map_or_else(String::new, |body| markup::literal(&body.name))
    };
    let held = joint.fem.support_face();
    let loaded = joint.fem.load_face(&joint.bodies);
    fill(
        "fem.report_setup",
        &[
            &name(held.body),
            face_text(held.face),
            &name(loaded.body),
            face_text(loaded.face),
            mesh_text(joint.fem.mesh),
        ],
    )
}

/// Blocks of the chapter; nothing unless the calculation is switched on
/// and was asked for.
pub fn blocks(session: &Session) -> Vec<Block> {
    let state = session.fem.state();
    if !session.fem.enabled || matches!(state, State::Idle) {
        return Vec::new();
    }
    let mut blocks = vec![Block::Heading(tr("calc.fem").to_string())];
    match state {
        State::Idle => {}
        State::Running { .. } => blocks.push(Block::Text(tr("fem.unfinished").to_string())),
        State::Done(Err(failure)) => blocks.push(Block::Text(failure_text(failure))),
        State::Done(Ok(analysis)) => {
            let basis = paragraphs(&session.joint);
            blocks.extend(basis.into_iter().map(Block::Text));
            blocks.push(Block::Text(setup_text(&session.joint)));
            for note in notes(&session.joint, analysis) {
                let text = if note.warning {
                    fill("check.finding", &[tr("check.warning"), &note.text])
                } else {
                    note.text
                };
                blocks.push(Block::Text(text));
            }
            let shown = pictures(&session.joint, &analysis.surface);
            if !shown.is_empty() {
                blocks.push(Block::Text(tr("report.pictures").to_string()));
                blocks.push(Block::Pictures(shown));
            }
            let found = tables(&session.joint, analysis);
            blocks.extend(found.iter().map(|table| Block::Table(result_table(table))));
            if session.verifies() {
                blocks.extend(verification(session, analysis));
            }
        }
    }
    blocks
}

/// The single-bolt verification with the loads of the model.
fn verification(session: &Session, analysis: &bjc_fem::Analysis) -> Vec<Block> {
    let mut blocks = vec![Block::Heading(tr("calc.single").to_string())];
    match fem_verify::tables(&session.joint, analysis) {
        Err(error) => blocks.push(Block::Text(messages::failure_text(error).to_string())),
        Ok(found) => {
            blocks.push(Block::Text(tr("basis.single_fem").to_string()));
            blocks.extend(found.iter().map(|table| Block::Table(result_table(table))));
            let note = crate::messages::thread_span_note(&found);
            blocks.extend(note.map(|text| Block::Text(text.to_string())));
        }
    }
    blocks
}
