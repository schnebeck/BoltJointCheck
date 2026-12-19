// BoltJointCheck - crates/bjc-app/src/standing.rs
// What a verification with the loads of the finite element model can claim.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the model calculation covers the joint, the same verification with
//! its loads is the control calculation that VDI 2230 Blatt 2 recommends
//! beside a finite element analysis. Outside of it the bolt loads come from
//! the finite element model alone (Blatt 2, section 7); nothing in the
//! program confirms them, so the verdict stays amber. A countersunk head
//! and a ring groove rest on assumptions that the guideline does not hold;
//! the verdict names them.

use bjc_core::assembly::HeadKind;
use bjc_core::coverage::Limit;
use bjc_core::fastener::Fastener;

use crate::i18n::{fill, tr};
use crate::verdict::{Outcome, Verdict};

/// What a check rests on, from the firmest to the weakest ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    /// Loads and check follow the equations of VDI 2230.
    Guideline,
    /// The bolt loads come from the finite element model alone.
    Model,
    /// The check holds an assumption beyond the guideline.
    Assumption,
}

impl Standing {
    pub fn text(self) -> &'static str {
        match self {
            Standing::Guideline => tr("standing.guideline"),
            Standing::Model => tr("standing.model"),
            Standing::Assumption => tr("standing.assumption"),
        }
    }
}

/// The same verification with the loads of the model calculation.
#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    Holds,
    /// The calculation gives no result.
    Missing,
    /// The rows that do not reach what is required.
    Differs(Vec<String>),
}

fn of_limit(limit: &Limit) -> Standing {
    match limit {
        Limit::Countersunk(_) | Limit::Groove(_) => Standing::Assumption,
        Limit::MixedDiameters
        | Limit::MomentNotCarried
        | Limit::EccentricWidth(..)
        | Limit::LiftOff(..) => Standing::Model,
    }
}

/// The ground of the whole verification: that of its weakest limit.
pub fn of_joint(limits: &[Limit]) -> Standing {
    let grounds = limits.iter().map(of_limit);
    grounds.max().unwrap_or(Standing::Guideline)
}

/// The ground of the check `key` for a fastener type.
pub fn of_check(key: &str, kind: &Fastener, limits: &[Limit]) -> Standing {
    let grooved = limits.iter().any(|limit| matches!(limit, Limit::Groove(_)));
    match key {
        // Nut and length of engagement do not depend on the bolt loads.
        "sym.nut_class" | "sym.engagement_ratio" => Standing::Guideline,
        "sym.pressure_safety" | "sym.head_safety" if kind.head_kind == HeadKind::Countersunk => {
            Standing::Assumption
        }
        "sym.clamp_residual_min" | "sym.slip_safety" | "sym.slip_global" if grooved => {
            Standing::Assumption
        }
        _ if limits.is_empty() => Standing::Guideline,
        _ => Standing::Model,
    }
}

/// Why the model calculation cannot confirm the loads, or the assumption.
fn reason(limit: &Limit) -> String {
    let name = |name: &str| crate::markup::literal(name);
    match limit {
        Limit::MixedDiameters => tr("standing.mixed").to_string(),
        Limit::MomentNotCarried => tr("standing.moment").to_string(),
        Limit::EccentricWidth(kind, ..) => fill("standing.eccentric", &[&name(kind)]),
        Limit::LiftOff(kind, ..) => fill("standing.lift_off", &[&name(kind)]),
        Limit::Countersunk(kind) => fill("standing.countersunk", &[&name(kind)]),
        Limit::Groove(body) => fill("standing.groove", &[&name(body)]),
    }
}

/// The first line below a headline that does not count the checks itself.
fn count_line(found: &Verdict) -> String {
    let total = found.checks.to_string();
    match found.outcome {
        Outcome::Warned => {
            let short = found.warned.to_string();
            fill("standing.some_short", &[&short, &total])
        }
        _ => fill("standing.all_passed", &[&total]),
    }
}

fn amber(found: Verdict, headline: &'static str, more: Vec<String>) -> Verdict {
    let mut lines = vec![count_line(&found)];
    lines.extend(found.lines);
    lines.extend(more);
    Verdict {
        outcome: Outcome::Warned,
        headline: tr(headline).to_string(),
        lines,
        checks: found.checks,
        warned: found.warned,
    }
}

/// The verdict of a verification with the loads of the finite element
/// model, held to what the program can show for it. A failed verification
/// stays failed, whatever the control calculation says.
pub fn judge(found: Verdict, limits: &[Limit], control: &Control) -> Verdict {
    match found.outcome {
        Outcome::Pending => return found,
        Outcome::Failed => {
            let mut found = found;
            if limits.is_empty() && *control == Control::Holds {
                found.lines.push(tr("standing.control_holds").to_string());
            }
            return found;
        }
        Outcome::Passed | Outcome::Warned => {}
    }
    let headline = match of_joint(limits) {
        Standing::Model => "standing.unconfirmed",
        Standing::Assumption => "standing.assumed",
        Standing::Guideline => {
            return match control {
                Control::Holds => found,
                Control::Missing => {
                    let line = tr("standing.control_missing").to_string();
                    amber(found, "standing.unconfirmed", vec![line])
                }
                Control::Differs(rows) => amber(found, "standing.differs", rows.clone()),
            }
        }
    };
    let mut more = vec![tr("standing.from_model").to_string()];
    more.extend(limits.iter().map(reason));
    more.push(tr("standing.confirm").to_string());
    amber(found, headline, more)
}
