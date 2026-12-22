// BoltJointCheck - crates/bjc-core/src/validate/tightening.rs
// Checks of the tightening factor against the chosen method.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A tightening factor below the guide values of its method is possible
//! with more effort on tool and setting (VDI 2230 Blatt 1:2015-11, note to
//! Table A8), so the input check warns and does not refuse it.

use super::{Issue, IssueKind};
use crate::model::Joint;

/// Tolerance of the comparison of two tightening factors.
const SAME: f64 = 1e-9;

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    for kind in joint.used_fasteners() {
        let fastener = &joint.fasteners[kind];
        let mut report = |kind: IssueKind, values: [f64; 2]| {
            issues.push(Issue::new(kind, &fastener.name, "").with(values));
        };
        let factor = fastener.tightening_factor;
        if let Some([lowest, _]) = fastener.tightening_guide() {
            if factor < lowest - SAME {
                report(IssueKind::TighteningGuide, [factor, lowest]);
            }
        }
        let least = fastener
            .tightening_method
            .map_or(0.0, |method| method.least_diameter());
        if fastener.diameter < least {
            report(IssueKind::TighteningDiameter, [fastener.diameter, least]);
        }
    }
}
