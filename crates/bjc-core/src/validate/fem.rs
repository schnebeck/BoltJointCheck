// BoltJointCheck - crates/bjc-core/src/validate/fem.rs
// Plausibility of the settings of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The findings of this section are warnings: they hold the finite element
//! run back and leave the other calculations alone.

use super::{Issue, IssueKind};
use crate::fem::{BodyFace, BoltModel};
use crate::model::Joint;

/// A face that is named has to lie on a body of the joint.
fn check_body(joint: &Joint, face: Option<BodyFace>, issues: &mut Vec<Issue>) {
    let Some(face) = face else {
        return;
    };
    let count = joint.bodies.len();
    if face.body >= count {
        let values = [(face.body + 1) as f64, count as f64];
        issues.push(Issue::new(IssueKind::FemBody, "", "").with(values));
    }
}

pub(super) fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    let setup = &joint.fem;
    check_body(joint, setup.support, issues);
    check_body(joint, setup.load, issues);
    let count = joint.bodies.len();
    let held = setup.support_face().body;
    let loaded = setup.load_face(&joint.bodies).body;
    if count == 1 {
        issues.push(Issue::new(IssueKind::FemOneBody, &joint.bodies[0].name, ""));
    }
    // With two bodies or more the choice of the faces is at fault.
    if count >= 2 && held == loaded && held < count {
        let name = &joint.bodies[held].name;
        issues.push(Issue::new(IssueKind::FemSameBody, name, ""));
    }
    if setup.bolt == BoltModel::Solid {
        for index in joint.used_fasteners() {
            let fastener = &joint.fasteners[index];
            if let Some(bore) = fastener.bore {
                let issue = Issue::new(IssueKind::FemHollowSolid, &fastener.name, "");
                issues.push(issue.with([bore, 0.0]));
            }
        }
    }
    if let Some(preload) = setup.preload {
        if !(preload.is_finite() && preload > 0.0) {
            issues.push(Issue::new(IssueKind::FemPreload, "", "").with([preload, 0.0]));
        }
    }
}
