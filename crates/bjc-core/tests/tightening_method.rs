// BoltJointCheck - crates/bjc-core/tests/tightening_method.rs
// Guide values of the tightening factor and their checks.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::CalcKind;
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::tightening_method::TighteningMethod;
use bjc_core::validate::{validate, IssueKind};

fn kinds(joint: &Joint) -> Vec<IssueKind> {
    validate(joint).iter().map(|issue| issue.kind).collect()
}

/// VDI 2230 Blatt 1, Table A8: the scatter belongs to alpha_A by
/// (alpha_A - 1) / (alpha_A + 1), from 5 % for 1.1 to 60 % for 4.
#[test]
fn guides_run_from_the_smaller_to_the_larger_factor() {
    for method in TighteningMethod::ALL {
        for friction in [0.06, 0.12] {
            let [low, high] = method.guide(friction);
            let scatter = |factor: f64| (factor - 1.0) / (factor + 1.0);
            assert!(low < high);
            assert!(scatter(low) > 0.045 && scatter(high) <= 0.6);
        }
    }
    let torque = TighteningMethod::TorqueEstimated;
    assert_eq!(torque.guide(0.12), [1.6, 2.0]);
    assert_eq!(torque.guide(0.07), [1.7, 2.5]);
}

#[test]
fn a_factor_below_the_guide_and_a_small_bolt_are_named() {
    let mut joint = Joint::example();
    assert!(!kinds(&joint).contains(&IssueKind::TighteningGuide));
    joint.fasteners[0].tightening_method = Some(TighteningMethod::TorqueEstimated);
    joint.fasteners[0].tightening_factor = 1.6;
    assert!(!kinds(&joint).contains(&IssueKind::TighteningGuide));
    joint.fasteners[0].tightening_factor = 1.4;
    assert!(kinds(&joint).contains(&IssueKind::TighteningGuide));
    joint.fasteners[0].tightening_method = Some(TighteningMethod::MultipartNut);
    assert!(kinds(&joint).contains(&IssueKind::TighteningDiameter));
    joint.fasteners[0].tightening_method = Some(TighteningMethod::YieldControlled);
    joint.fasteners[0].tightening_factor = 1.0;
    assert!(!kinds(&joint).contains(&IssueKind::TighteningGuide));
}

#[test]
fn the_method_and_the_hot_strength_live_in_the_project_file() {
    let mut joint = Joint::example();
    let plain = Project::new(joint.clone(), vec![CalcKind::SingleBolt]);
    let text = plain.to_text().expect("text");
    assert!(!text.contains("tightening_method") && !text.contains("proof_stress_hot"));
    joint.fasteners[0].tightening_method = Some(TighteningMethod::TorqueTested);
    joint.fasteners[0].proof_stress_hot = Some(512.0);
    let text = Project::new(joint.clone(), vec![]).to_text().expect("text");
    assert!(text.contains("torque-tested"));
    let read = Project::from_text(&text).expect("project");
    assert_eq!(read.joint, joint);
}
