// BoltJointCheck - crates/bjc-core/tests/validate_values.rs
// Tests of the checks of single values of the joint and its fastener types.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::JointKind;
use bjc_core::calc::single::verify_all;
use bjc_core::calc::CalcError;
use bjc_core::fittings::Washer;
use bjc_core::introduction::Introduction;
use bjc_core::model::Joint;
use bjc_core::validate::{has_errors, validate, Issue, IssueKind, Section, Severity};

fn found(joint: &Joint, kind: IssueKind) -> Option<Issue> {
    validate(joint).into_iter().find(|issue| issue.kind == kind)
}

/// The kinds of this check that the joint raises.
fn raised(joint: &Joint) -> Vec<IssueKind> {
    let sections = [Section::Assembly, Section::Loading, Section::Fasteners];
    let own = |issue: &Issue| sections.contains(&issue.kind.section());
    let issues = validate(joint);
    issues.iter().filter(|i| own(i)).map(|i| i.kind).collect()
}

#[test]
fn the_example_joint_has_values_in_range() {
    assert_eq!(raised(&Joint::example()), Vec::new());
}

#[test]
fn friction_of_the_interface_is_named_below_the_joint_table() {
    let mut joint = Joint::example();
    joint.assembly.friction_interface = 0.0;
    let issue = found(&joint, IssueKind::FrictionInterface).expect("issue");
    assert_eq!(issue.values, [0.0, 0.0]);
    assert_eq!(issue.kind.section(), Section::Assembly);
    assert_eq!(issue.kind.severity(), Severity::Error);
}

#[test]
fn interfaces_and_load_ratio_have_their_ranges() {
    let mut joint = Joint::example();
    joint.assembly.interfaces = 0.0;
    joint.assembly.load_ratio = 1.5;
    let kinds = [IssueKind::InterfaceCount, IssueKind::LoadRatio];
    assert_eq!(raised(&joint), kinds);
    for count in [2.0, 0.5 + 1.0] {
        joint.assembly.interfaces = count;
        joint.assembly.load_ratio = 0.0;
        assert_eq!(raised(&joint), [IssueKind::InterfacesMissing]);
    }
    joint.assembly.interfaces = 1.0;
    for ratio in [1.0, 0.0, -1.0] {
        joint.assembly.load_ratio = ratio;
        assert_eq!(raised(&joint), Vec::new());
    }
    joint.assembly.load_ratio = -1.5;
    assert_eq!(raised(&joint), [IssueKind::LoadRatio]);
}

#[test]
fn clamp_load_and_introduction_belong_to_the_loading_table() {
    let mut joint = Joint::example();
    joint.assembly.clamp_load = -1.0;
    joint.assembly.introduction = Introduction::Given { factor: 1.2 };
    let kinds = [IssueKind::ClampLoad, IssueKind::IntroductionFactor];
    assert_eq!(raised(&joint), kinds);
    let issue = found(&joint, IssueKind::IntroductionFactor).expect("issue");
    assert_eq!(issue.kind.section(), Section::Loading);
    assert_eq!(issue.values, [1.2, 1.0]);
}

#[test]
fn values_of_a_fastener_type_carry_its_name() {
    let mut joint = Joint::example();
    let fastener = &mut joint.fasteners[0];
    fastener.friction_thread = 0.0;
    fastener.tightening_factor = 0.9;
    fastener.utilization = 0.0;
    fastener.modulus_bolt = -1.0;
    fastener.embedding = -0.003;
    fastener.shank_length = -1.0;
    let kinds = [
        IssueKind::BoltFriction,
        IssueKind::TighteningFactor,
        IssueKind::Utilization,
        IssueKind::BoltElasticity,
        IssueKind::EmbeddingAmount,
        IssueKind::ShankLength,
    ];
    assert_eq!(raised(&joint), kinds);
    let issue = found(&joint, IssueKind::EmbeddingAmount).expect("issue");
    assert_eq!(issue.subject, "M12");
    // Entered in micrometres.
    assert!((issue.values[0] + 3.0).abs() < 1e-9);
}

#[test]
fn a_value_that_is_no_number_is_out_of_range() {
    let mut joint = Joint::example();
    joint.assembly.friction_interface = f64::NAN;
    joint.fasteners[0].tightening_factor = f64::NAN;
    let kinds = [IssueKind::FrictionInterface, IssueKind::TighteningFactor];
    assert_eq!(raised(&joint), kinds);
}

#[test]
fn the_nut_has_to_bear_beside_the_hole_only_where_there_is_a_nut() {
    let mut joint = Joint::example();
    let hole = joint.fasteners[0].hole_diameter;
    joint.fasteners[0].nut.bearing_diameter = hole;
    let issue = found(&joint, IssueKind::NutBearing).expect("issue");
    assert_eq!(issue.values, [hole, hole]);
    joint.assembly.joint_kind = JointKind::Tapped;
    assert!(found(&joint, IssueKind::NutBearing).is_none());
    joint.fasteners[0].nut.bearing_diameter = 0.0;
    assert!(found(&joint, IssueKind::NutBearing).is_some());
}

#[test]
fn a_washer_without_width_and_a_narrow_interface_bearing_are_named() {
    let mut joint = Joint::example();
    let hole = joint.fasteners[0].hole_diameter;
    let mut washer = Washer::for_size(12.0, 700.0);
    washer.outer = washer.inner;
    joint.fasteners[0].washer_head = Some(washer);
    joint.fasteners[0].interface_bearing = Some(hole - 1.0);
    let kinds = [IssueKind::InterfaceBearing, IssueKind::WasherSize];
    assert_eq!(raised(&joint), kinds);
    // A washer under the nut does not count without a nut.
    joint.fasteners[0].washer_head = None;
    joint.fasteners[0].interface_bearing = None;
    joint.fasteners[0].washer_nut = Some(washer);
    assert_eq!(raised(&joint), [IssueKind::WasherSize]);
    joint.assembly.joint_kind = JointKind::Tapped;
    assert!(found(&joint, IssueKind::WasherSize).is_none());
}

/// What the verification rejects as a value outside its range, the input
/// check has named before.
#[test]
fn every_value_the_verification_rejects_is_a_finding() {
    let spoil: [fn(&mut Joint); 8] = [
        |joint| joint.assembly.friction_interface = 0.0,
        |joint| joint.assembly.interfaces = 0.5,
        |joint| joint.assembly.load_ratio = -1.1,
        |joint| joint.assembly.clamp_load = -5.0,
        |joint| joint.fasteners[0].friction_head = 0.0,
        |joint| joint.fasteners[0].tightening_factor = 0.5,
        |joint| joint.fasteners[0].expansion = 0.0,
        |joint| joint.fasteners[0].nut.bearing_diameter = 0.0,
    ];
    for change in spoil {
        let mut joint = Joint::example();
        change(&mut joint);
        assert_eq!(verify_all(&joint), Err(CalcError::AssemblyValue));
        assert!(has_errors(&validate(&joint)));
    }
}
