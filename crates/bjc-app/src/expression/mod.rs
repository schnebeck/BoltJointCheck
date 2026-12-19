// BoltJointCheck - crates/bjc-app/src/expression/mod.rs
// Arithmetic expressions typed into number fields.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Grammar, from the weakest binding to the strongest:
//! - sum: product, then any number of `+ product` or `- product`;
//! - product: signed, then any number of `* signed` or `/ signed`;
//! - signed: `-` or `+` before a signed, else a power;
//! - power: primary, optionally `^ signed`; the exponent binds to the right,
//!   so 2^3^2 = 2^9, and a sign before the base takes the whole power:
//!   -2^2 = -4;
//! - primary: a number, a sum in parentheses or a function call.
//!
//! Point and comma both mark the decimals. Every function takes exactly one
//! argument, `pi()` none, so a comma never separates arguments. Angles are
//! radians; `deg(x)` turns radians into degrees, `rad(x)` degrees into
//! radians. `sqrt(x)` and `sqr(x)` are both the square root.

use std::f64::consts::PI;

mod problem;
mod tokens;

pub use problem::Problem;
use tokens::{tokens, Token};

/// Deepest nesting of parentheses and signs that is evaluated.
const MAX_DEPTH: usize = 64;
/// Names of the functions.
const FUNCTIONS: [&str; 11] = [
    "sin", "cos", "tan", "asin", "acos", "atan", "sqrt", "sqr", "deg", "rad", "pi",
];

/// Value of the expression.
pub fn evaluate(text: &str) -> Result<f64, Problem> {
    let tokens = tokens(text)?;
    let mut parser = Parser {
        tokens,
        next: 0,
        depth: 0,
    };
    let value = parser.sum()?;
    if let Some((_, position)) = parser.tokens.get(parser.next) {
        return Err(Problem::Unexpected(*position));
    }
    match value.is_finite() {
        true => Ok(value),
        false => Err(Problem::NotFinite),
    }
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    next: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.next).map(|(token, _)| token)
    }

    fn take(&mut self, symbol: char) -> bool {
        let found = self.peek() == Some(&Token::Symbol(symbol));
        if found {
            self.next += 1;
        }
        found
    }

    /// The problem at the current token, or the end of the text.
    fn stuck(&self) -> Problem {
        match self.tokens.get(self.next) {
            Some((_, position)) => Problem::Unexpected(*position),
            None => Problem::Unfinished,
        }
    }

    fn expect(&mut self, symbol: char) -> Result<(), Problem> {
        match self.take(symbol) {
            true => Ok(()),
            false => Err(self.stuck()),
        }
    }

    fn sum(&mut self) -> Result<f64, Problem> {
        let mut value = self.product()?;
        loop {
            if self.take('+') {
                value += self.product()?;
            } else if self.take('-') {
                value -= self.product()?;
            } else {
                return Ok(value);
            }
        }
    }

    fn product(&mut self) -> Result<f64, Problem> {
        let mut value = self.signed()?;
        loop {
            if self.take('*') {
                value *= self.signed()?;
            } else if self.take('/') {
                let divisor = self.signed()?;
                if divisor == 0.0 {
                    return Err(Problem::DivisionByZero);
                }
                value /= divisor;
            } else {
                return Ok(value);
            }
        }
    }

    fn signed(&mut self) -> Result<f64, Problem> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Problem::TooDeep);
        }
        let value = if self.take('-') {
            self.signed().map(|value| -value)
        } else if self.take('+') {
            self.signed()
        } else {
            self.power()
        };
        self.depth -= 1;
        value
    }

    fn power(&mut self) -> Result<f64, Problem> {
        let base = self.primary()?;
        if !self.take('^') {
            return Ok(base);
        }
        let exponent = self.signed()?;
        Ok(base.powf(exponent))
    }

    fn primary(&mut self) -> Result<f64, Problem> {
        let token = self.peek().cloned();
        match token {
            Some(Token::Number(value)) => {
                self.next += 1;
                Ok(value)
            }
            Some(Token::Symbol('(')) => {
                self.next += 1;
                let value = self.sum()?;
                self.expect(')')?;
                Ok(value)
            }
            Some(Token::Name(name)) => {
                self.next += 1;
                self.call(&name)
            }
            _ => Err(self.stuck()),
        }
    }

    fn call(&mut self, name: &str) -> Result<f64, Problem> {
        if !FUNCTIONS.contains(&name) {
            return Err(Problem::UnknownFunction(name.to_string()));
        }
        self.expect('(')?;
        if name == "pi" {
            return match self.take(')') {
                true => Ok(PI),
                false if self.peek().is_none() => Err(Problem::Unfinished),
                false => Err(Problem::NoArgument(name.to_string())),
            };
        }
        if self.take(')') {
            return Err(Problem::OneArgument(name.to_string()));
        }
        let argument = self.sum()?;
        self.expect(')')?;
        applied(name, argument)
    }
}

/// The function applied to its argument.
fn applied(name: &str, argument: f64) -> Result<f64, Problem> {
    let unit = || match (-1.0..=1.0).contains(&argument) {
        true => Ok(argument),
        false => Err(Problem::OutsideUnit(name.to_string())),
    };
    match name {
        "sin" => Ok(argument.sin()),
        "cos" => Ok(argument.cos()),
        "tan" => Ok(argument.tan()),
        "asin" => unit().map(f64::asin),
        "acos" => unit().map(f64::acos),
        "atan" => Ok(argument.atan()),
        "sqrt" | "sqr" if argument < 0.0 => Err(Problem::NegativeRoot),
        "sqrt" | "sqr" => Ok(argument.sqrt()),
        "deg" => Ok(argument.to_degrees()),
        _ => Ok(argument.to_radians()),
    }
}

/// Value of the expression for a field that takes whole numbers only.
pub fn evaluate_whole(text: &str) -> Result<f64, Problem> {
    let value = evaluate(text)?;
    let whole = value.round();
    match (value - whole).abs() <= 1e-9 {
        true => Ok(whole),
        false => Err(Problem::NotWhole(value)),
    }
}
