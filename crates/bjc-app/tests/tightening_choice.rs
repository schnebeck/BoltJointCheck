// BoltJointCheck - crates/bjc-app/tests/tightening_choice.rs
// Choice of the tightening method and a new project.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::i18n;
use bjc_app::session::Session;
use bjc_app::tightening_texts::{method_note, method_text};
use bjc_app::ui::hint::first_sentence;
use bjc_app::ui::input_tightening::set_method;
use bjc_core::fastener::Fastener;
use bjc_core::model::Joint;
use bjc_core::tightening_method::TighteningMethod;

#[test]
fn a_method_brings_its_cautious_factor() {
    let mut bolt = Fastener::default();
    set_method(&mut bolt, Some(TighteningMethod::TorqueEstimated));
    assert_eq!(bolt.tightening_factor, 2.0);
    set_method(&mut bolt, Some(TighteningMethod::YieldControlled));
    assert_eq!(bolt.tightening_factor, 1.0);
    assert!(bolt.beyond_yield.is_some());
    set_method(&mut bolt, Some(TighteningMethod::TorqueTested));
    assert_eq!(bolt.tightening_factor, 1.6);
    assert!(bolt.beyond_yield.is_none());
    set_method(&mut bolt, None);
    assert_eq!(bolt.tightening_factor, 1.6);
}

#[test]
fn every_method_has_a_name_and_a_remark() {
    for language in ["de", "en"] {
        i18n::set(language);
        let mut names = vec![method_text(None)];
        for method in TighteningMethod::ALL {
            let mut bolt = Fastener::default();
            set_method(&mut bolt, Some(method));
            assert!(method_note(&bolt).is_some_and(|note| note.len() > 30));
            names.push(method_text(Some(method)));
        }
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count);
    }
}

#[test]
fn a_new_project_belongs_to_no_file() {
    let mut session = Session::default();
    session.file = Some("flange.bjc".into());
    session.start_new();
    assert!(session.file.is_none() && !session.modified() && !session.can_undo());
    assert_eq!(session.joint, Joint::default());
}

#[test]
fn an_explanation_opens_with_its_first_sentence() {
    assert_eq!(first_sentence("One. Two."), "One.");
    assert_eq!(first_sentence("Only 1.5 mm"), "Only 1.5 mm");
}
