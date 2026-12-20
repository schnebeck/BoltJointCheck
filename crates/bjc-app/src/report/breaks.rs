// BoltJointCheck - crates/bjc-app/src/report/breaks.rs
// Rules for page breaks and the check of a finished report against them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A paragraph leaves at least two lines on either side of a page break, a
//! table at least three rows. Rows with an empty first cell stay with the
//! row above that names them. Every page with rows of a table starts them
//! with the head of the table. A heading, and a text that introduces what
//! follows it, stay on the page of what follows.
//!
//! The layout notes every piece it places. `faults` reads these notes and
//! names each place that breaks a rule.

/// Lines of a paragraph that stay together at a page break.
pub const LEAST_LINES: usize = 2;
/// Rows of a table that stay together at a page break.
pub const LEAST_ROWS: usize = 3;

/// How many of `left` lines or rows go on a page with room for `room`.
/// At least `least` stay on either side of the break; zero sends all of
/// them to the next page.
pub fn first_part(left: usize, room: usize, least: usize) -> usize {
    if left <= room {
        return left;
    }
    let part = room.min(left.saturating_sub(least));
    if part < least {
        0
    } else {
        part
    }
}

/// The smallest first part of `count` lines or rows that a page may hold.
pub fn smallest_part(count: usize, least: usize) -> usize {
    if count < 2 * least {
        count
    } else {
        least
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Heading,
    /// A line of a paragraph.
    Line,
    /// A line of a text that introduces the next block.
    Lead,
    Caption,
    Head,
    Row,
    /// A row with an empty first cell, which belongs to the one above.
    Under,
    /// Anything that is never divided, such as a sketch.
    Figure,
}

const ROWS: [Part; 2] = [Part::Row, Part::Under];

/// A piece on a page: the block it belongs to, counted from 0, and its
/// lower edge in millimetres from the top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub block: usize,
    pub page: usize,
    pub part: Part,
    pub bottom: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flaw {
    /// Too few lines of a paragraph on a page.
    LoneLines,
    /// Too few rows of a table on a page.
    LoneRows,
    /// Rows that belong together on two pages.
    SplitRows,
    /// Rows without the head of their table above them.
    MissingHead,
    /// A heading, an introducing text, a caption or a head of a table that
    /// ends a page.
    LoneHeading,
    /// A piece that reaches into the foot of the page.
    PastEdge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    pub block: usize,
    pub page: usize,
    pub flaw: Flaw,
}

/// Pieces of one block on one page.
fn groups(placed: &[Placed]) -> impl Iterator<Item = &[Placed]> {
    placed.chunk_by(|first, second| first.block == second.block && first.page == second.page)
}

/// Pieces of the block that are of one of the kinds.
fn count(pieces: &[Placed], block: usize, parts: &[Part]) -> usize {
    let own = pieces.iter().filter(|piece| piece.block == block);
    own.filter(|piece| parts.contains(&piece.part)).count()
}

/// Every place of the report that breaks a rule; `edge` is the lower edge
/// of the text area.
pub fn faults(placed: &[Placed], edge: f32) -> Vec<Fault> {
    let mut found = Vec::new();
    let mut note = |piece: &Placed, flaw: Flaw| {
        found.push(Fault {
            block: piece.block,
            page: piece.page,
            flaw,
        });
    };
    for group in groups(placed) {
        let first = &group[0];
        let short = |parts: &[Part], least: usize| {
            let here = count(group, first.block, parts);
            here > 0 && here < least && here < count(placed, first.block, parts)
        };
        if short(&[Part::Line, Part::Lead], LEAST_LINES) {
            note(first, Flaw::LoneLines);
        }
        if short(&ROWS, LEAST_ROWS) {
            note(first, Flaw::LoneRows);
        }
        let row = group.iter().position(|piece| ROWS.contains(&piece.part));
        let Some(row) = row else { continue };
        if !group[..row].iter().any(|piece| piece.part == Part::Head) {
            note(first, Flaw::MissingHead);
        }
        if group[row].part == Part::Under {
            note(first, Flaw::SplitRows);
        }
    }
    for pair in placed.windows(2) {
        let introduces = match pair[0].part {
            Part::Heading | Part::Lead => true,
            Part::Caption | Part::Head => pair[0].block == pair[1].block,
            Part::Line | Part::Row | Part::Under | Part::Figure => false,
        };
        if introduces && pair[1].page != pair[0].page {
            note(&pair[0], Flaw::LoneHeading);
        }
    }
    for piece in placed.iter().filter(|piece| piece.bottom > edge) {
        note(piece, Flaw::PastEdge);
    }
    found
}
