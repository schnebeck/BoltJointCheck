// BoltJointCheck - crates/bjc-app/tests/report_presets.rs
// Sources of the preset values below the table of the values.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::i18n::tr;
use bjc_app::report::{self, Block, Meta};
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_core::assembly::{Assembly, FRICTION_INTERFACE};
use bjc_core::model::Joint;

fn points() -> Vec<String> {
    let mut session = Session::default();
    session
        .show_sample(&samples::CYLINDER_COVER)
        .expect("sample");
    session.confirm();
    let meta = Meta {
        file: None,
        date: "21.12.2026 12:00".to_string(),
    };
    let blocks = report::blocks(&session, &meta).expect("blocks");
    let found = blocks.into_iter().filter_map(|block| match block {
        Block::Point(text) => Some(text),
        _ => None,
    });
    found.collect()
}

/// B5 keeps the preset utilization 0.9 and sets its own tightening factor
/// 1.7: only the first one names its source.
#[test]
fn a_kept_preset_names_its_source_and_an_own_value_does_not() {
    let found = points();
    let starts = |key: &'static str| found.iter().any(|text| text.starts_with(tr(key)));
    assert!(starts("assembly.utilization"), "{found:?}");
    assert!(!starts("assembly.tightening_factor"), "{found:?}");
}

/// A new joint starts from the lower end of the friction in the interface.
#[test]
fn a_new_joint_starts_from_the_preset_friction_in_the_interface() {
    assert_eq!(Assembly::default().friction_interface, FRICTION_INTERFACE);
    assert_eq!(
        Joint::default().assembly.friction_interface,
        FRICTION_INTERFACE
    );
}
