// BoltJointCheck - crates/bjc-app/tests/evidence_run.rs
// A joint with two bolt sizes, calculated and backed up by the FE kernel itself.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread::sleep;
use std::time::{Duration, Instant};

use bjc_app::proofs::{self, Found};
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_app::verdict::{self, Outcome};

const LIMIT: Duration = Duration::from_secs(400);
const STEP: Duration = Duration::from_millis(50);

/// The bolt pattern with one M10 among its M12.
fn mixed() -> Session {
    let mut session = Session::default();
    session.show_sample(&samples::PATTERN).expect("sample");
    let joint = &mut session.joint;
    let copy = joint.copy_fastener(0).expect("copy");
    joint.fasteners[copy].diameter = 10.0;
    joint.fasteners[copy].pitch = 1.5;
    assert!(joint.fasteners[copy].apply_standard_sizes());
    joint.patterns[0].fastener = copy;
    session
}

#[test]
fn two_bolt_sizes_turn_green_once_the_proofs_hold() {
    let mut session = mixed();
    session.confirm();
    let started = Instant::now();
    let mut pending = None;
    session.poll();
    while session.computes() {
        assert!(started.elapsed() < LIMIT, "no answer within the limit");
        sleep(STEP);
        session.poll();
        if session.evidence.waits() && pending.is_none() {
            let checked = session.checked().expect("confirmed");
            pending = verdict::of(&session, checked).map(|found| found.outcome);
        }
    }
    let proofs = proofs::of(&session);
    for proof in &proofs {
        println!(
            "{:?} {} (allowed: {})",
            proof.found,
            proof.line(),
            proof.allowed
        );
    }
    let checked = session.checked().expect("confirmed");
    let found = verdict::of(&session, checked).expect("verdict");
    println!("{found:?}");
    assert_eq!(pending, Some(Outcome::Warned));
    assert_eq!(proofs.len(), 3);
    assert!(proofs.iter().all(|proof| proof.found == Found::Holds));
    assert_eq!(found.outcome, Outcome::Passed);
}
