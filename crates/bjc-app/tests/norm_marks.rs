// BoltJointCheck - crates/bjc-app/tests/norm_marks.rs
// Marks of the number fields that the standards fill.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::ui::norm_marks::{mark, tint, Mark};
use eframe::egui::Visuals;

#[test]
fn a_field_is_green_only_with_the_value_of_the_standards() {
    assert_eq!(mark(14.63, Some(14.63), false), Mark::Standard);
    assert_eq!(mark(14.63, Some(14.63), true), Mark::Standard);
    assert_eq!(mark(15.0, Some(14.63), true), Mark::Changed(14.63));
    assert_eq!(mark(15.0, Some(14.63), false), Mark::Plain);
    assert_eq!(mark(15.0, None, true), Mark::Plain);
}

#[test]
fn both_themes_tint_marked_fields_apart() {
    for visuals in [Visuals::light(), Visuals::dark()] {
        let standard = tint(&visuals, Mark::Standard).expect("tinted");
        let changed = tint(&visuals, Mark::Changed(1.0)).expect("tinted");
        assert_ne!(standard, changed);
        assert_eq!(tint(&visuals, Mark::Plain), None);
    }
}
