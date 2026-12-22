// BoltJointCheck - crates/bjc-app/tests/vdi_verdicts.rs
// The overall verdict of every sample after VDI 2230 Blatt 1, Annex B, against the guideline.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::i18n::tr;
use bjc_app::report::{self, Block, Meta};
use bjc_app::samples::{self, Sample};
use bjc_app::session::Session;
use bjc_app::verdict::{Outcome, Verdict};
use bjc_core::strength_class::StrengthClass;

fn meta() -> Meta {
    Meta {
        file: None,
        date: "16.12.2026 12:00".to_string(),
    }
}

fn verdict(sample: &Sample) -> Verdict {
    verdict_with(sample, |_| {})
}

fn verdict_with(sample: &Sample, change: impl FnOnce(&mut Session)) -> Verdict {
    let mut session = Session::default();
    session.show_sample(sample).expect("sample");
    change(&mut session);
    session.confirm();
    let blocks = report::blocks(&session, &meta()).expect("blocks");
    let found = blocks.iter().find_map(|block| match block {
        Block::Verdict(found) => Some(found.clone()),
        _ => None,
    });
    found.expect("verdict")
}

/// Examples B1 to B5 end with every check fulfilled.
#[test]
fn examples_are_fulfilled_as_in_the_guideline() {
    let examples = [
        samples::PISTON,
        samples::COUPLING,
        samples::FLYWHEEL,
        samples::CONNECTING_ROD,
        samples::CYLINDER_COVER,
    ];
    for sample in examples {
        let found = verdict(&sample);
        let failing = found.lines.join("; ");
        assert_eq!(found.outcome, Outcome::Passed, "{}: {failing}", sample.key);
    }
}

/// B4 reaches S_G = 1.13: it holds against 1 as its file requires, and
/// stays under the usual 1.2, as the guideline states.
#[test]
fn b4_stays_under_the_usual_slip_safety() {
    let found = verdict_with(&samples::CONNECTING_ROD, |session| {
        session.joint.assembly.slip_required = 1.2;
    });
    assert_eq!(found.outcome, Outcome::Warned, "{}", found.headline);
    assert_eq!(found.lines.len(), 1, "{:?}", found.lines);
    assert!(found.lines[0].starts_with("R12"), "{:?}", found.lines);
    // One fastener type: the line names the check, not its table.
    assert!(!found.lines[0].contains('\u{2013}'), "{:?}", found.lines);
}

/// The line of a nut that is too weak names the check and its class only.
#[test]
fn a_failing_nut_is_named_without_its_outcome() {
    let found = verdict_with(&samples::PATTERN, |session| {
        session.joint.fasteners[0].strength = StrengthClass::Class129;
    });
    let line = found.lines.iter().find(|line| line.starts_with("R11"));
    let expected = format!("R11 {} 8", tr("sym.nut_class"));
    assert_eq!(line, Some(&expected), "{:?}", found.lines);
}
