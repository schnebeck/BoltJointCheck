// BoltJointCheck - crates/bjc-app/src/expression/tokens.rs
// Splits a typed expression into numbers, names and symbols.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Problem;
use crate::i18n::tr;

const SYMBOLS: &str = "+-*/^()";

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    /// Name of a function, in small letters.
    Name(String),
    Symbol(char),
}

/// The characters with the minus sign of the user's language as `-` and the
/// comma as decimal point.
fn plain(text: &str) -> Vec<char> {
    let minus: Vec<char> = tr("format.minus").chars().collect();
    let mapped = |sign: char| {
        if minus.len() == 1 && sign == minus[0] {
            '-'
        } else if sign == ',' {
            '.'
        } else {
            sign
        }
    };
    text.chars().map(mapped).collect()
}

/// The tokens with their positions counted from one.
pub fn tokens(text: &str) -> Result<Vec<(Token, usize)>, Problem> {
    let characters = plain(text);
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < characters.len() {
        let sign = characters[index];
        let start = index;
        let position = start + 1;
        if sign.is_whitespace() {
            index += 1;
        } else if sign.is_ascii_digit() || sign == '.' {
            index = number_end(&characters, index);
            let literal: String = characters[start..index].iter().collect();
            let value = literal
                .parse::<f64>()
                .map_err(|_| Problem::Unexpected(position))?;
            tokens.push((Token::Number(value), position));
        } else if sign.is_alphabetic() {
            while characters
                .get(index)
                .is_some_and(|sign| sign.is_alphanumeric())
            {
                index += 1;
            }
            let name: String = characters[start..index].iter().collect();
            tokens.push((Token::Name(name.to_lowercase()), position));
        } else if SYMBOLS.contains(sign) {
            tokens.push((Token::Symbol(sign), position));
            index += 1;
        } else {
            return Err(Problem::Unexpected(position));
        }
    }
    Ok(tokens)
}

/// End of the number that starts at `start`: digits with at most one point,
/// optionally followed by an exponent such as e-3.
fn number_end(characters: &[char], start: usize) -> usize {
    let digit = |index: usize| characters.get(index).is_some_and(char::is_ascii_digit);
    let mut index = start;
    let mut point = false;
    while let Some(&sign) = characters.get(index) {
        if sign == '.' && !point {
            point = true;
        } else if !sign.is_ascii_digit() {
            break;
        }
        index += 1;
    }
    if matches!(characters.get(index), Some('e' | 'E')) {
        let signed = matches!(characters.get(index + 1), Some('+' | '-'));
        let first = index + 1 + usize::from(signed);
        if digit(first) {
            index = first;
            while digit(index) {
                index += 1;
            }
        }
    }
    index
}
