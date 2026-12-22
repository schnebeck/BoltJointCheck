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
//! the finite element model alone (Blatt 2, section 7); the verdict is
//! green only once the proofs of `proofs` hold for them. A countersunk
//! head and a ring groove rest on assumptions that the guideline does not
//! hold; the verdict names them and stays amber.

use bjc_core::assembly::HeadKind;
use bjc_core::coverage::Limit;
use bjc_core::fastener::Fastener;

use crate::i18n::{fill, tr};
use crate::proofs::{Found, Proof};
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
        "sym.nut_class" | "sym.engagement_ratio" | "sym.engagement_needed" => Standing::Guideline,
        "sym.pressure_safety" | "sym.pressure_needed" | "sym.head_safety"
            if kind.head_kind == HeadKind::Countersunk =>
        {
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
pub fn limit_text(limit: &Limit) -> String {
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
        ..found
    }
}

/// The proofs that do not hold, one line each.
fn open_lines(proofs: &[Proof]) -> Vec<String> {
    let open = proofs.iter().filter(|proof| proof.found != Found::Holds);
    open.map(Proof::line).collect()
}

/// The verdict inside the model calculation: its control and the
/// equilibrium of the finite element model have to hold.
fn controlled(found: Verdict, control: &Control, proofs: &[Proof]) -> Verdict {
    let open = open_lines(proofs);
    match control {
        Control::Holds if open.is_empty() => found,
        Control::Holds => amber(found, "standing.unconfirmed", open),
        Control::Missing => {
            let mut more = vec![tr("standing.control_missing").to_string()];
            more.extend(open);
            amber(found, "standing.unconfirmed", more)
        }
        Control::Differs(rows) => {
            let mut more = rows.clone();
            more.extend(open);
            amber(found, "standing.differs", more)
        }
    }
}

/// The verdict outside of it: all proofs have to hold, and an assumption
/// beyond the guideline stays one whatever they show.
fn backed(found: Verdict, limits: &[Limit], proofs: &[Proof]) -> Verdict {
    let open = open_lines(proofs);
    let proven = !proofs.is_empty() && open.is_empty();
    let assumed = of_joint(limits) == Standing::Assumption;
    let only_pending = proofs
        .iter()
        .all(|proof| matches!(proof.found, Found::Holds | Found::Pending));
    let mut judged = if proven && !assumed {
        let mut found = found;
        found.lines.push(tr("standing.proven").to_string());
        found
    } else if assumed {
        amber(found, "standing.assumed", open)
    } else if only_pending && !proofs.is_empty() {
        amber(found, "standing.pending", open)
    } else {
        amber(found, "standing.unconfirmed", open)
    };
    judged.details.push(tr("standing.from_model").to_string());
    judged.details.extend(limits.iter().map(limit_text));
    judged.details.push(tr("standing.confirm").to_string());
    judged
}

/// The verdict of a verification with the loads of the finite element
/// model, held to what the program can show for it. A failed verification
/// stays failed, whatever the control calculation and the proofs say.
pub fn judge(found: Verdict, limits: &[Limit], control: &Control, proofs: &[Proof]) -> Verdict {
    match found.outcome {
        Outcome::Pending => found,
        Outcome::Failed => {
            let mut found = found;
            if limits.is_empty() && *control == Control::Holds {
                found.lines.push(tr("standing.control_holds").to_string());
            }
            found
        }
        Outcome::Passed | Outcome::Warned if limits.is_empty() => {
            controlled(found, control, proofs)
        }
        Outcome::Passed | Outcome::Warned => backed(found, limits, proofs),
    }
}
