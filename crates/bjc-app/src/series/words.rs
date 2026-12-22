// BoltJointCheck - crates/bjc-app/src/series/words.rs
// Names, values and sentences of a series.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::Joint;
use bjc_core::series::range::{RangeError, MOST};
use bjc_core::series::{Kind, Quantity};

use super::curve::{Curve, Point, Verdict};
use crate::i18n::{fill, tr};
use crate::report::margins;
use crate::sizing::Check;
use crate::texts::{cell_text, plain_number};

const NARROW_SPACE: char = '\u{202f}';

pub fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Thickness => tr("series.thickness"),
        Kind::SizeA => tr("series.size_a"),
        Kind::SizeB => tr("series.size_b"),
        Kind::BoltCircle => tr("series.bolt_circle"),
        Kind::Spacing => tr("series.spacing"),
        Kind::SpacingX => tr("series.spacing_x"),
        Kind::SpacingZ => tr("series.spacing_z"),
        Kind::Count => tr("series.bolts"),
        Kind::CountX => tr("series.bolts_x"),
        Kind::CountZ => tr("series.bolts_z"),
        Kind::AllLoads => tr("series.all_loads"),
        Kind::OneLoad => tr("series.one_load"),
        Kind::FrictionInterface => tr("series.friction_interface"),
        Kind::FrictionThread => tr("series.friction_thread"),
        Kind::FrictionHead => tr("series.friction_head"),
        Kind::TighteningFactor => tr("series.tightening_factor"),
        Kind::Utilization => tr("series.utilization"),
    }
}

/// Name of the body, the pattern, the load or the fastener type; none for
/// a value that the joint has once.
pub fn place(joint: &Joint, quantity: Quantity) -> Option<String> {
    let index = quantity.index;
    let (names, name) = match quantity.kind {
        Kind::AllLoads | Kind::FrictionInterface => return None,
        Kind::Thickness | Kind::SizeA | Kind::SizeB => {
            (tr("series.body"), joint.bodies.get(index)?.name.clone())
        }
        Kind::OneLoad => (tr("series.load"), joint.loads.get(index)?.name.clone()),
        Kind::FrictionThread | Kind::FrictionHead | Kind::TighteningFactor | Kind::Utilization => {
            (tr("series.fastener"), joint.fastener_label(index))
        }
        _ => (
            tr("series.pattern"),
            joint.patterns.get(index)?.name.clone(),
        ),
    };
    if name.trim().is_empty() {
        return Some(format!("{names} {}", index + 1));
    }
    Some(name)
}

/// The changed value with the name of its place.
pub fn title(joint: &Joint, quantity: Quantity) -> String {
    let name = kind(quantity.kind).to_string();
    match place(joint, quantity) {
        Some(place) => format!("{name} {place}"),
        None => name,
    }
}

pub fn unit(kind: Kind) -> &'static str {
    if kind.length() {
        "mm"
    } else if kind.percent() {
        "%"
    } else {
        ""
    }
}

pub fn value(value: f64, unit: &str) -> String {
    let number = plain_number(value);
    match unit {
        "" => number,
        unit => format!("{number}{NARROW_SPACE}{unit}"),
    }
}

/// Step, quantity and in a joint of several types the type of a check.
pub fn check(check: &Check) -> String {
    let quantity = cell_text(&check.quantity, 0);
    let name = format!("{} {quantity}", check.step);
    match check.subject.as_str() {
        "" => name,
        subject => format!("{name} ({subject})"),
    }
}

pub fn verdict(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Fulfilled => tr("queue.fulfilled"),
        Verdict::Judgement => tr("queue.judgement"),
        Verdict::Failed => tr("queue.failed"),
        Verdict::Missing => tr("queue.no_result"),
    }
}

/// The values whose variants pass every check; none while no variant has a
/// result.
pub fn fulfilled(curve: &Curve) -> Option<String> {
    let missing = |point: &Point| point.verdict == Verdict::Missing;
    if curve.points.iter().all(missing) {
        return None;
    }
    let value = |place: usize| plain_number(curve.points[place].value);
    let runs = curve.fulfilled();
    if runs.is_empty() {
        return Some(tr("series.fulfilled_none").to_string());
    }
    let run = |[first, last]: &[usize; 2]| match first == last {
        true => value(*first),
        false => fill("series.span", &[&value(*first), &value(*last)]),
    };
    let runs: Vec<String> = runs.iter().map(run).collect();
    let unit = match curve.unit.as_str() {
        "" => String::new(),
        unit => format!("{NARROW_SPACE}{unit}"),
    };
    let listed = format!("{}{unit}", runs.join("; "));
    Some(fill("series.fulfilled", &[&listed]))
}

/// The check that decides at a point, or why it has no result.
pub fn tightest(curve: &Curve, place: usize) -> Option<String> {
    let point = curve.points.get(place)?;
    let value = value(point.value, &curve.unit);
    let Some(tight) = point.tightest() else {
        return Some(fill("series.none_at", &[&value, &point.note]));
    };
    let reserve = margins::text(Some(tight.reserve));
    Some(fill("series.tightest", &[&tight.check, &reserve, &value]))
}

pub fn range_error(error: RangeError) -> String {
    match error {
        RangeError::NotPositive => tr("series.not_positive").to_string(),
        RangeError::Reversed => tr("series.reversed").to_string(),
        RangeError::TooMany => fill("series.too_many", &[&MOST.to_string()]),
    }
}
