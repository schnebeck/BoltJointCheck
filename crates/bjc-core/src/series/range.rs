// BoltJointCheck - crates/bjc-core/src/series/range.rs
// Range and steps of a series.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Kind;

/// Most variants of one series.
pub const MOST: usize = 50;
/// Steps of the proposed range below and above the present value.
const BELOW: f64 = 4.0;
const ABOVE: f64 = 6.0;
/// Share of the present value that one step of the proposal takes.
const STEP_SHARE: f64 = 0.1;
/// Values are kept to this many places, so that repeated steps leave no
/// trailing digits.
const PLACES: f64 = 1e6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub from: f64,
    pub to: f64,
    pub step: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeError {
    /// A value is no positive number.
    NotPositive,
    /// The upper end lies below the lower one.
    Reversed,
    /// The range has more than `MOST` steps.
    TooMany,
}

/// The step of 1, 2 or 5 times a power of ten that is next to `wanted`.
fn round_step(wanted: f64) -> f64 {
    let power = 10f64.powf(wanted.log10().floor());
    let near = |factor: &f64| (factor * power / wanted).ln().abs();
    let steps = [1.0, 2.0, 5.0, 10.0].into_iter();
    let found = steps.min_by(|a, b| near(a).total_cmp(&near(b)));
    found.unwrap_or(1.0) * power
}

fn tidy(value: f64) -> f64 {
    (value * PLACES).round() / PLACES
}

impl Range {
    /// A range in round steps around the present value.
    pub fn around(kind: Kind, present: f64) -> Range {
        let usable = present.is_finite() && present > 0.0;
        let present = if usable { present } else { 1.0 };
        let step = match kind.whole() {
            true => 1.0,
            false => round_step(present * STEP_SHARE),
        };
        let middle = (present / step).round() * step;
        let mut to = middle + ABOVE * step;
        let least = match kind {
            // The factor and the utilization end at 1 by their meaning.
            Kind::TighteningFactor => 1.0,
            _ => step,
        };
        if kind == Kind::Utilization {
            to = to.min(1.0);
        }
        Range {
            from: tidy((middle - BELOW * step).max(least)),
            to: tidy(to),
            step: tidy(step),
        }
    }

    /// The values from the lower end on in full steps, the upper end only
    /// where a step meets it.
    pub fn values(&self, kind: Kind) -> Result<Vec<f64>, RangeError> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if ![self.from, self.to, self.step].into_iter().all(positive) {
            return Err(RangeError::NotPositive);
        }
        if self.to < self.from {
            return Err(RangeError::Reversed);
        }
        let steps = ((self.to - self.from) / self.step + 1.0 / PLACES).floor();
        if steps >= MOST as f64 {
            return Err(RangeError::TooMany);
        }
        let value = |index: usize| {
            let value = self.from + index as f64 * self.step;
            if kind.whole() {
                value.round().max(1.0)
            } else {
                tidy(value)
            }
        };
        let mut found: Vec<f64> = (0..=steps as usize).map(value).collect();
        found.dedup();
        Ok(found)
    }
}
