// MCalc - crates/mcalc-app/tests/vdi_verdicts.rs
// The overall verdict of every sample after VDI 2230 Blatt 1, Annex B, against the guideline.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_app::report::{self, Block, Meta};
use mcalc_app::samples::{self, Sample};
use mcalc_app::session::Session;
use mcalc_app::verdict::{Outcome, Verdict};

fn meta() -> Meta {
    Meta {
        file: None,
        date: "16.12.2026 12:00".to_string(),
    }
}

fn verdict(sample: &Sample) -> Verdict {
    let mut session = Session::default();
    session.show_sample(sample).expect("sample");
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
