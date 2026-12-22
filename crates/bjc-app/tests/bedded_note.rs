// BoltJointCheck - crates/bjc-app/tests/bedded_note.rs
// Remark on a bolt row whose flange loads a bolt more than the rigid one.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::bedded_note::note;
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_core::calc::CalcKind;
use bjc_core::table::{Cell, ResultTable};

fn tables() -> Vec<ResultTable> {
    let mut session = Session::default();
    session.show_sample(&samples::ROW).expect("sample");
    CalcKind::BeddedBeam.run(&session.joint).expect("tables")
}

/// The tables with every load of the elastic flange multiplied by `share`.
fn scaled(share: f64) -> Vec<ResultTable> {
    let mut found = tables();
    let table = found.last_mut().expect("loads");
    for row in &mut table.rows {
        let Cell::Number(rigid) = row[4] else {
            panic!("no load in {row:?}");
        };
        row[3] = Cell::Number(share * rigid);
    }
    found
}

#[test]
fn a_flange_that_pulls_harder_is_named() {
    assert!(note(&scaled(1.0)).is_none());
    assert!(note(&scaled(0.8)).is_none());
    let text = note(&scaled(1.2)).expect("remark");
    assert!(text.contains("kN"), "{text}");
}

#[test]
fn pressed_bolts_and_other_tables_have_no_remark() {
    assert!(note(&scaled(0.0)).is_none());
    assert!(note(&[]).is_none());
}
