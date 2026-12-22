// BoltJointCheck - crates/bjc-app/src/series/curve.rs
// The points of a series and the lines that they form.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A line belongs to one check. The checks that have the smallest reserve
//! somewhere in the series decide about it and stand out, together with
//! those that come next to them; the others stay in the background.

/// Most lines that stand out.
pub const MOST_LINES: usize = 4;
/// Lines that stand out even where fewer checks decide.
const LEAST_LINES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fulfilled,
    /// No check fails, but one asks for a judgement.
    Judgement,
    Failed,
    /// There is no result.
    Missing,
}

/// The reserve of one check as a share of the required value.
#[derive(Debug, Clone, PartialEq)]
pub struct Share {
    /// Name of the check with the marks of `markup`.
    pub check: String,
    pub reserve: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub value: f64,
    pub verdict: Verdict,
    /// The verdict in words, or why there is no result.
    pub note: String,
    pub shares: Vec<Share>,
}

impl Point {
    /// The check with the smallest reserve.
    pub fn tightest(&self) -> Option<&Share> {
        let shares = self.shares.iter();
        shares.min_by(|a, b| a.reserve.total_cmp(&b.reserve))
    }

    fn reserve(&self, check: &str) -> Option<f64> {
        let own = self.shares.iter().find(|share| share.check == check);
        own.map(|share| share.reserve)
    }
}

/// The reserve of one check at every point of the series.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub check: String,
    /// Whether the line stands out.
    pub main: bool,
    pub reserves: Vec<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Curve {
    /// Name of the changed value.
    pub title: String,
    pub unit: String,
    /// The value that the joint has.
    pub present: f64,
    /// In ascending order of the value.
    pub points: Vec<Point>,
}

impl Curve {
    /// The checks in the order of the verification, each once.
    fn checks(&self) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for share in self.points.iter().flat_map(|point| &point.shares) {
            if !found.contains(&share.check.as_str()) {
                found.push(&share.check);
            }
        }
        found
    }

    /// The smallest reserve of the check in the whole series.
    fn least(&self, check: &str) -> f64 {
        let reserves = self.points.iter().filter_map(|point| point.reserve(check));
        reserves.fold(f64::INFINITY, f64::min)
    }

    /// The checks that decide at most points, then those with the smallest
    /// reserve.
    fn main(&self) -> Vec<&str> {
        let tightest: Vec<&str> = self
            .points
            .iter()
            .filter_map(|point| Some(point.tightest()?.check.as_str()))
            .collect();
        let count = |check: &str| tightest.iter().filter(|own| **own == check).count();
        let mut found = self.checks();
        found.sort_by(|a, b| {
            let reserve = self.least(a).total_cmp(&self.least(b));
            count(b).cmp(&count(a)).then(reserve)
        });
        let deciding = found.iter().filter(|check| count(check) > 0).count();
        found.truncate(deciding.clamp(LEAST_LINES, MOST_LINES));
        found
    }

    /// One line for every check in the order of the verification.
    pub fn lines(&self) -> Vec<Line> {
        let main = self.main();
        let line = |check: &str| Line {
            check: check.to_string(),
            main: main.contains(&check),
            reserves: self.points.iter().map(|own| own.reserve(check)).collect(),
        };
        self.checks().into_iter().map(line).collect()
    }

    /// First and last place of every unbroken run of fulfilled points.
    pub fn fulfilled(&self) -> Vec<[usize; 2]> {
        let mut found: Vec<[usize; 2]> = Vec::new();
        for (place, point) in self.points.iter().enumerate() {
            if point.verdict != Verdict::Fulfilled {
                continue;
            }
            match found.last_mut() {
                Some([_, last]) if *last + 1 == place => *last = place,
                _ => found.push([place, place]),
            }
        }
        found
    }

    /// The fulfilled point next to the present value, or the point next to
    /// it where none is fulfilled.
    pub fn suggestion(&self) -> Option<usize> {
        let distance = |place: &usize| (self.points[*place].value - self.present).abs();
        let nearest = |all: &mut dyn Iterator<Item = usize>| {
            all.min_by(|a, b| distance(a).total_cmp(&distance(b)))
        };
        let places = 0..self.points.len();
        let fits = |place: &usize| self.points[*place].verdict == Verdict::Fulfilled;
        nearest(&mut places.clone().filter(fits)).or_else(|| nearest(&mut places.clone()))
    }
}
