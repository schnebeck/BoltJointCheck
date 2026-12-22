// BoltJointCheck - crates/bjc-app/tests/hot_bodies.rs
// Verdict and report of a joint whose bodies get hot in service.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::i18n::tr;
use bjc_app::report::{self, Block, Meta};
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_app::verdict::{self, Outcome, Verdict};
use bjc_core::hot_body::HotStrength;

/// The first sample with bolts and bodies at 100 degC.
fn heated() -> Session {
    let mut session = Session::default();
    session.joint = samples::PATTERN.project().expect("sample").joint;
    for body in &mut session.joint.bodies {
        body.temperature = 100.0;
    }
    for fastener in &mut session.joint.fasteners {
        fastener.temperature = 100.0;
        fastener.washer_head = None;
        fastener.washer_nut = None;
    }
    session
}

fn judged(session: &mut Session) -> Verdict {
    session.confirm();
    let checked = session.checked().expect("confirmed");
    verdict::of(session, checked).expect("verdict")
}

fn state(session: &mut Session, source: &str) {
    for body in &mut session.joint.bodies {
        let material = &body.material;
        body.hot = HotStrength {
            limit_pressure: Some(material.limit_pressure),
            tensile_strength: Some(material.tensile_strength),
            shear_strength: Some(material.shear_strength),
            proof_stress: Some(material.proof_stress),
            up_to: 100.0,
            source: source.to_string(),
        };
    }
}

#[test]
fn a_missing_strength_keeps_the_verdict_open() {
    let mut session = heated();
    let open = judged(&mut session);
    assert_eq!(open.outcome, Outcome::Warned);
    let next = tr("verdict.unproven_next").to_string();
    assert!(open.lines.contains(&next), "{:?}", open.lines);
    state(&mut session, "report 12");
    let closed = judged(&mut session);
    assert!(!closed.lines.contains(&next));
    // The open lines are gone, the checks themselves stay.
    assert!(closed.checks < open.checks);
    assert_eq!(closed.outcome, Outcome::Passed, "{:?}", closed.lines);
}

#[test]
fn the_report_prints_the_source_of_the_strengths() {
    let mut session = heated();
    state(&mut session, "report 12_a");
    session.confirm();
    let meta = Meta {
        file: None,
        date: "22.12.2026 12:00".to_string(),
    };
    let blocks = report::blocks(&session, &meta).expect("blocks");
    let title = tr("material.hot_strengths");
    let found = blocks.iter().find_map(|block| match block {
        Block::Table(table) if table.caption == title => Some(table),
        _ => None,
    });
    let table = found.expect("table");
    assert!(table.rows.iter().all(|row| row.len() == table.head.len()));
    let source = table.rows[0].last().expect("source");
    assert_eq!(source, "report 12\\_a");
}
