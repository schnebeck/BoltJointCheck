// BoltJointCheck - crates/bjc-app/src/series/model.rs
// The variants of a series, calculated at once with the model calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A variant outside the model calculation has no point on the curve: its
//! reserves would not hold. The finite element calculation covers it.

use bjc_core::coverage::limits;
use bjc_core::model::Joint;
use bjc_core::series::range::{Range, RangeError};
use bjc_core::series::{Follow, Quantity};
use bjc_core::validate::{blocks_fem, has_errors, validate};

use super::curve::{Curve, Point, Share, Verdict};
use super::words;
use crate::i18n::tr;
use crate::sizing::{self, State, Variant};
use crate::standing::limit_text;

/// A series with everything that its window shows.
#[derive(Debug, Clone)]
pub struct Series {
    pub curve: Curve,
    /// The joint of every point as the user would enter it.
    pub joints: Vec<Joint>,
    /// The checks of every point; none outside the model calculation.
    pub variants: Vec<Option<Variant>>,
    /// The joint as it stands; none outside the model calculation.
    pub present: Option<Variant>,
}

impl Series {
    /// Whether the input of the variant at `place` is free of errors.
    pub fn fits(&self, place: usize) -> bool {
        !has_errors(&validate(&self.joints[place]))
    }

    /// Places of the variants that the finite element calculation accepts.
    pub fn calculable(&self) -> Vec<usize> {
        let fits = |place: &usize| {
            let issues = validate(&self.joints[*place]);
            !has_errors(&issues) && !blocks_fem(&issues)
        };
        (0..self.joints.len()).filter(fits).collect()
    }
}

fn verdict(state: State) -> Verdict {
    match state {
        State::Fulfilled => Verdict::Fulfilled,
        State::Short | State::Unproven => Verdict::Judgement,
        State::Failed => Verdict::Failed,
        State::LiftsOff | State::Impossible => Verdict::Missing,
    }
}

fn shares(variant: &Variant) -> Vec<Share> {
    let share = |check: &sizing::Check| {
        Some(Share {
            check: words::check(check),
            reserve: check.reserve?,
        })
    };
    variant.checks.iter().filter_map(share).collect()
}

/// The joint judged by the model calculation, or why that is not possible.
fn judged(joint: &Joint) -> Result<Variant, String> {
    let issues = validate(joint);
    if !has_errors(&issues) {
        let limits: Vec<String> = limits(joint).iter().map(limit_text).collect();
        if !limits.is_empty() {
            return Err(limits.join("\n"));
        }
    }
    let Some(found) = sizing::present(joint) else {
        return Err(tr("sizing.impossible").to_string());
    };
    match found.state {
        State::Impossible => Err(found.reason),
        _ => Ok(found),
    }
}

fn point(value: f64, found: &Result<Variant, String>) -> Point {
    match found {
        Ok(variant) => {
            let verdict = verdict(variant.state);
            Point {
                value,
                verdict,
                note: words::verdict(verdict).to_string(),
                shares: shares(variant),
            }
        }
        Err(reason) => Point {
            value,
            verdict: Verdict::Missing,
            note: reason.clone(),
            shares: Vec::new(),
        },
    }
}

/// Calculates the series of `quantity`; none where the joint has no such
/// value.
pub fn series(
    joint: &Joint,
    quantity: Quantity,
    range: Range,
    follow: Follow,
) -> Option<Result<Series, RangeError>> {
    let present = quantity.value(joint)?;
    let values = match range.values(quantity.kind) {
        Ok(values) => values,
        Err(error) => return Some(Err(error)),
    };
    let variant = |value: &f64| quantity.applied(joint, *value, follow);
    let joints: Vec<Joint> = values.iter().filter_map(variant).collect();
    let results: Vec<_> = joints.iter().map(judged).collect();
    let points = values.iter().zip(&results);
    let curve = Curve {
        title: words::title(joint, quantity),
        unit: words::unit(quantity.kind).to_string(),
        present,
        points: points.map(|(value, found)| point(*value, found)).collect(),
    };
    Some(Ok(Series {
        curve,
        joints,
        variants: results.into_iter().map(Result::ok).collect(),
        present: judged(joint).ok(),
    }))
}
