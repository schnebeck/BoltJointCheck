// BoltJointCheck - crates/bjc-app/src/expression/problem.rs
// Reasons why a typed expression gives no value, with their texts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::i18n::{fill, tr};

/// Decimals of a value that a text names.
const DECIMALS: usize = 6;

/// Why a text gives no value.
#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    /// A character or symbol that does not fit, at its position counted
    /// from one.
    Unexpected(usize),
    /// The text ends before the expression is complete.
    Unfinished,
    UnknownFunction(String),
    /// `pi` was given an argument.
    NoArgument(String),
    /// A function was called without its one argument.
    OneArgument(String),
    DivisionByZero,
    /// The argument of the function lies outside -1 to 1.
    OutsideUnit(String),
    /// Square root of a negative number.
    NegativeRoot,
    NotFinite,
    /// The field takes whole numbers and the value is none.
    NotWhole(f64),
    /// Parentheses or signs nested deeper than the evaluator follows.
    TooDeep,
}

impl Problem {
    /// Text of the problem in the user's language.
    pub fn message(&self) -> String {
        match self {
            Problem::Unexpected(position) => {
                let position = position.to_string();
                fill("expression.unexpected", &[&position])
            }
            Problem::Unfinished => tr("expression.unfinished").to_string(),
            Problem::UnknownFunction(name) => fill("expression.unknown_function", &[name]),
            Problem::NoArgument(name) => fill("expression.no_argument", &[name]),
            Problem::OneArgument(name) => fill("expression.one_argument", &[name]),
            Problem::DivisionByZero => tr("expression.division_by_zero").to_string(),
            Problem::OutsideUnit(name) => fill("expression.outside_unit", &[name]),
            Problem::NegativeRoot => tr("expression.negative_root").to_string(),
            Problem::NotFinite => tr("expression.not_finite").to_string(),
            Problem::NotWhole(value) => fill("expression.not_whole", &[&decimal(*value)]),
            Problem::TooDeep => tr("expression.too_deep").to_string(),
        }
    }
}

/// The value with up to `DECIMALS` decimals and the user's decimal mark.
fn decimal(value: f64) -> String {
    let fixed = format!("{value:.DECIMALS$}");
    let short = fixed.trim_end_matches('0').trim_end_matches('.');
    short.replace('.', tr("format.decimal"))
}
