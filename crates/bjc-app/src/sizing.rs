// BoltJointCheck - crates/bjc-app/src/sizing.rs
// Verdict of the joint for other bolt sizes and strength classes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every variant is the whole joint with other bolts, checked by the same
//! input check and the same single-bolt verification with the loads of the
//! model calculation as the joint of the user. A variant that the
//! verification cannot calculate says why.

use bjc_core::calc::CalcKind;
use bjc_core::coverage::{limits, Limit};
use bjc_core::data::thread;
use bjc_core::model::Joint;
use bjc_core::sizing::{has_bolts, has_sizes, preferred, resizable, with_bolts};
use bjc_core::strength_class::StrengthClass;
use bjc_core::table::{Cell, ResultTable};
use bjc_core::validate::{has_errors, validate};

use crate::i18n::{fill, tr};
use crate::messages::{failure_text, issue_text};
use crate::report::margins::reserve;
use crate::texts::{cell_text, size_name};
use crate::verdict::{is_warning, CHECKS, FAILED, UNPROVEN};
use crate::verified::judged;

/// Places of the cells in a row of the table of the checks.
const STEP: usize = 0;
const QUANTITY: usize = 1;
const VALUE: usize = 2;
const UNIT: usize = 4;
/// Decimal places of the values.
const DECIMALS: usize = 2;

/// One check of a variant.
#[derive(Debug, Clone)]
pub struct Check {
    pub step: String,
    /// The quantity as the localization names it.
    pub quantity: Cell,
    /// The fastener type; empty in a joint of one type.
    pub subject: String,
    pub value: String,
    /// How far the value stands from the required one, as a share of it.
    pub reserve: Option<f64>,
    /// The cell with the outcome of the check.
    pub outcome: Cell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Fulfilled,
    /// A check holds but stays below the safety the user requires.
    Short,
    /// A check in service lacks a strength at the operating temperature.
    Unproven,
    Failed,
    /// The interface lifts off, which the model calculation does not cover.
    LiftsOff,
    /// No calculation is possible.
    Impossible,
}

#[derive(Debug, Clone)]
pub struct Variant {
    pub diameter: f64,
    pub class: StrengthClass,
    /// The joint with these bolts; none where they have no standard sizes.
    pub joint: Option<Joint>,
    pub state: State,
    /// Why no calculation is possible.
    pub reason: String,
    pub checks: Vec<Check>,
}

impl Variant {
    fn impossible(diameter: f64, class: StrengthClass, reason: String) -> Variant {
        Variant {
            diameter,
            class,
            joint: None,
            state: State::Impossible,
            reason,
            checks: Vec::new(),
        }
    }

    /// The check with the smallest reserve.
    pub fn tightest(&self) -> Option<&Check> {
        let known = self.checks.iter().filter(|check| check.reserve.is_some());
        known.min_by(|a, b| {
            let share = |check: &Check| check.reserve.unwrap_or(f64::INFINITY);
            share(a).total_cmp(&share(b))
        })
    }

    /// Size and class as the program writes them.
    pub fn name(&self) -> String {
        let class = self.class.designation();
        fill("verdict.line", &[&size_name(self.diameter), class])
    }
}

fn checks(tables: &[ResultTable]) -> Vec<Check> {
    let mut found = Vec::new();
    for table in tables.iter().filter(|table| table.title == CHECKS) {
        for row in table.rows.iter().filter(|row| judged(row)) {
            let outcome = row.iter().rev().find(|cell| is_outcome(cell));
            let unit = cell_text(&row[UNIT], 0);
            let value = cell_text(&row[VALUE], DECIMALS);
            found.push(Check {
                step: cell_text(&row[STEP], 0),
                quantity: row[QUANTITY].clone(),
                subject: table.subject.clone(),
                value: format!("{value} {unit}").trim_end().to_string(),
                reserve: reserve(row),
                outcome: outcome.cloned().unwrap_or(Cell::Text(String::new())),
            });
        }
    }
    found
}

fn is_outcome(cell: &Cell) -> bool {
    judged(std::slice::from_ref(cell))
}

fn state(joint: &Joint, checks: &[Check]) -> State {
    let any = |test: &dyn Fn(&Cell) -> bool| checks.iter().any(|check| test(&check.outcome));
    let lifts = limits(joint)
        .iter()
        .any(|limit| matches!(limit, Limit::LiftOff(..)));
    if any(&|cell| *cell == Cell::Label(FAILED)) {
        State::Failed
    } else if lifts {
        State::LiftsOff
    } else if any(&|cell| *cell == Cell::Label(UNPROVEN)) {
        State::Unproven
    } else if any(&is_warning) {
        State::Short
    } else {
        State::Fulfilled
    }
}

/// The joint as it stands, judged as a variant with the size and the class
/// of its first bolt.
pub fn present(joint: &Joint) -> Option<Variant> {
    let first = *joint.used_fasteners().first()?;
    let kind = joint.fasteners.get(first)?;
    Some(judge(joint.clone(), kind.diameter, kind.strength))
}

fn judge(joint: Joint, diameter: f64, class: StrengthClass) -> Variant {
    let issues = validate(&joint);
    if has_errors(&issues) {
        let error = issues.iter().find(|issue| has_errors(&[(*issue).clone()]));
        let reason = error.map(issue_text).unwrap_or_default();
        return Variant::impossible(diameter, class, reason);
    }
    let tables = match CalcKind::SingleBolt.run(&joint) {
        Ok(tables) => tables,
        Err(error) => {
            let reason = failure_text(error).to_string();
            return Variant::impossible(diameter, class, reason);
        }
    };
    let checks = checks(&tables);
    Variant {
        diameter,
        class,
        state: state(&joint, &checks),
        joint: Some(joint),
        reason: String::new(),
        checks,
    }
}

fn variant(joint: &Joint, diameter: f64, class: StrengthClass) -> Variant {
    match with_bolts(joint, diameter, class) {
        Some(changed) => judge(changed, diameter, class),
        None => Variant::impossible(diameter, class, tr("sizing.no_sizes").to_string()),
    }
}

/// The sizes to compare: those of the standards that it prefers, with
/// `between` the others as well, and always the present ones. Bolts that
/// are no standard bolts keep their size.
pub fn sizes(joint: &Joint, between: bool) -> Vec<f64> {
    let kinds = joint.used_fasteners().into_iter();
    let present: Vec<f64> = kinds
        .filter_map(|index| joint.fasteners.get(index))
        .map(|kind| kind.diameter)
        .collect();
    let free = resizable(joint);
    let wanted = |d: &f64| {
        let listed = free && (between || preferred(*d)) && has_sizes(joint, *d);
        listed || present.contains(d)
    };
    thread::sizes().filter(wanted).collect()
}

/// A row for every size with one variant for every class.
pub fn grid(joint: &Joint, sizes: &[f64], classes: &[StrengthClass]) -> Vec<Vec<Variant>> {
    let row = |d: f64| classes.iter().map(move |class| variant(joint, d, *class));
    sizes.iter().map(|d| row(*d).collect()).collect()
}

/// The place of the smallest size in the column `class` that passes every
/// check; without one the smallest whose checks only lack a strength at
/// the operating temperature.
pub fn smallest(grid: &[Vec<Variant>], class: usize) -> Option<(usize, usize)> {
    let first = |state: State| grid.iter().position(|row| row[class].state == state);
    let found = first(State::Fulfilled).or_else(|| first(State::Unproven));
    found.map(|size| (size, class))
}

/// The rows worth a look: from two sizes below the smallest one that is
/// suggested or present to two above the largest of them.
pub fn window(grid: &[Vec<Variant>], joint: &Joint) -> std::ops::Range<usize> {
    const AROUND: usize = 2;
    let classes = grid.first().map_or(0, Vec::len);
    let suggested = (0..classes).filter_map(|class| smallest(grid, class));
    let own = grid.iter().position(|row| {
        let same = |found: &Variant| has_bolts(joint, found.diameter, found.class);
        row.iter().any(same)
    });
    let marks: Vec<usize> = suggested.map(|(size, _)| size).chain(own).collect();
    let (Some(low), Some(high)) = (marks.iter().min(), marks.iter().max()) else {
        return 0..grid.len();
    };
    low.saturating_sub(AROUND)..(high + AROUND + 1).min(grid.len())
}

/// The joint of a variant for the user to go on with: a type that is named
/// after its size takes the name of its new size, unless another has it.
pub fn taken(joint: &Joint, chosen: &Joint) -> Joint {
    let mut found = chosen.clone();
    for index in joint.used_fasteners() {
        let before = &joint.fasteners[index];
        let name = size_name(found.fasteners[index].diameter);
        let free = found.fasteners.iter().all(|kind| kind.name != name);
        if before.name == size_name(before.diameter) && free {
            found.fasteners[index].name = name;
        }
    }
    found
}
