// BoltJointCheck - crates/bjc-app/src/markup.rs
// Formula symbols in running text: subscripts and superscripts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Texts name quantities the way they are typed: `D_A,Gr`, `D'_A`, `10^-6`.
//! `runs` splits such a text into pieces on the line, below it and above it.
//!
//! A subscript follows the underscore after a symbol of one letter, with or
//! without primes or stars, as in `D'_A` and `F*_K`. It takes letters and digits, a comma that a letter or
//! digit follows, and a decimal point between two digits, as in `R_p0.2`. A superscript follows the caret and takes a sign, letters
//! and digits. A backslash keeps the underscore or caret after it as it is.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Base,
    Sub,
    Super,
}

/// Size of raised and lowered text as a share of the size of the line.
const SMALL_SCALE: f32 = 0.7;
/// Shift of the baseline as a share of the size of the line; up is positive.
const SUB_RISE: f32 = -0.16;
const SUPER_RISE: f32 = 0.36;

impl Level {
    pub fn scale(self) -> f32 {
        match self {
            Level::Base => 1.0,
            Level::Sub | Level::Super => SMALL_SCALE,
        }
    }

    pub fn rise(self) -> f32 {
        match self {
            Level::Base => 0.0,
            Level::Sub => SUB_RISE,
            Level::Super => SUPER_RISE,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub level: Level,
}

const ESCAPE: char = '\\';
const SUB_MARK: char = '_';
const SUPER_MARK: char = '^';
const PRIME: char = '\'';
const STAR: char = '*';
const MINUS_SIGN: char = '\u{2212}';
/// Capital delta, which marks a difference in front of a symbol: Delta F_Vth.
const DELTA: char = '\u{394}';

fn at(characters: &[char], index: usize) -> Option<char> {
    characters.get(index).copied()
}

fn is_word(character: Option<char>) -> bool {
    character.is_some_and(char::is_alphanumeric)
}

fn is_digit(character: Option<char>) -> bool {
    character.is_some_and(|character| character.is_ascii_digit())
}

/// True if the characters before `index` end in a symbol of one letter,
/// alone or after a difference mark.
fn after_symbol(characters: &[char], index: usize) -> bool {
    let mut end = index;
    while end > 0 && matches!(characters[end - 1], PRIME | STAR) {
        end -= 1;
    }
    let letter = end > 0 && characters[end - 1].is_alphabetic();
    let before = |count: usize| (end >= count).then(|| characters[end - count]);
    let alone = match before(2) {
        None => true,
        Some(DELTA) => before(3).is_none_or(|character| !character.is_alphanumeric()),
        Some(character) => !character.is_alphanumeric(),
    };
    letter && alone
}

/// End of the subscript that starts at `start`.
fn sub_end(characters: &[char], start: usize) -> usize {
    let mut end = start;
    loop {
        let comma = at(characters, end) == Some(',') && is_word(at(characters, end + 1));
        let point = at(characters, end) == Some('.')
            && end > start
            && is_digit(at(characters, end - 1))
            && is_digit(at(characters, end + 1));
        if !is_word(at(characters, end)) && !comma && !point {
            return end;
        }
        end += 1;
    }
}

/// End of the superscript that starts at `start`.
fn super_end(characters: &[char], start: usize) -> usize {
    let signed = matches!(at(characters, start), Some('-' | '+'));
    let mut end = start + usize::from(signed);
    while is_word(at(characters, end)) {
        end += 1;
    }
    if end == start + usize::from(signed) {
        start
    } else {
        end
    }
}

fn push(runs: &mut Vec<Run>, text: String, level: Level) {
    if !text.is_empty() {
        runs.push(Run { text, level });
    }
}

/// The pieces of the text in reading order.
pub fn runs(text: &str) -> Vec<Run> {
    let characters: Vec<char> = text.chars().collect();
    let mut runs = Vec::new();
    let mut base = String::new();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        let next = at(&characters, index + 1);
        let (level, end) = match character {
            ESCAPE if matches!(next, Some(SUB_MARK | SUPER_MARK)) => {
                base.extend(next);
                index += 2;
                continue;
            }
            SUB_MARK if after_symbol(&characters, index) => {
                (Level::Sub, sub_end(&characters, index + 1))
            }
            SUPER_MARK => (Level::Super, super_end(&characters, index + 1)),
            _ => (Level::Base, index + 1),
        };
        if level == Level::Base || end == index + 1 {
            base.push(character);
            index += 1;
            continue;
        }
        push(&mut runs, std::mem::take(&mut base), Level::Base);
        let raised: String = characters[index + 1..end].iter().collect();
        push(
            &mut runs,
            raised.replace('-', &MINUS_SIGN.to_string()),
            level,
        );
        index = end;
    }
    push(&mut runs, base, Level::Base);
    runs
}

/// The text with its marks as they are written and without escapes, for a
/// place that knows no raised letters.
pub fn written(text: &str) -> String {
    let marks = [SUB_MARK, SUPER_MARK];
    marks.iter().fold(text.to_string(), |text, mark| {
        text.replace(&format!("{ESCAPE}{mark}"), &mark.to_string())
    })
}

/// The text with every mark escaped, for names that are no formulas.
pub fn literal(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(character, SUB_MARK | SUPER_MARK) {
            escaped.push(ESCAPE);
        }
        escaped.push(character);
    }
    escaped
}

/// The text as it reads without raising and lowering.
pub fn flat(text: &str) -> String {
    runs(text).into_iter().map(|run| run.text).collect()
}
