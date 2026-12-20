// BoltJointCheck - crates/bjc-app/src/report/layout_text.rs
// Lines and paragraphs on the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A line breaks at ordinary spaces only, so a narrow no-break space keeps
//! a number with its unit. A reference such as `Part 1` or `Eq. (90)` and an
//! equation such as `n = 1` stay on one line as well.

use super::breaks::{first_part, Part, LEAST_LINES};
use super::layout::{Flow, MARGIN, USABLE};
use super::sheet::Sheet;

/// Whether the two neighbouring words stay on one line.
fn joined(word: &str, next: &str) -> bool {
    let number = next.trim_start_matches('(');
    let refers =
        word.starts_with(char::is_uppercase) && number.starts_with(|c: char| c.is_ascii_digit());
    refers || word == "=" || next == "="
}

/// The pieces of the text between which a line may break.
fn chunks(text: &str) -> Vec<String> {
    let mut chunks: Vec<String> = Vec::new();
    let mut last = "";
    for word in text
        .split([' ', '\n', '\t'])
        .filter(|word| !word.is_empty())
    {
        match chunks.last_mut() {
            Some(chunk) if joined(last, word) => {
                chunk.push(' ');
                chunk.push_str(word);
            }
            _ => chunks.push(word.to_string()),
        }
        last = word;
    }
    chunks
}

impl Flow<'_> {
    pub(super) fn line(&mut self, text: &str, size: f32, indent: f32, part: Part) {
        self.reserve(Sheet::line_height(size));
        self.sheet.text(text, size, MARGIN + indent, self.top);
        self.top += Sheet::line_height(size);
        self.note(part);
    }

    /// The text broken between words, `indent` away from the margin.
    pub(super) fn lines(&self, text: &str, size: f32, indent: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for chunk in chunks(text) {
            if line.is_empty() {
                line = chunk;
                continue;
            }
            let longer = format!("{line} {chunk}");
            if self.sheet.width(&longer, size) > USABLE - indent {
                lines.push(std::mem::replace(&mut line, chunk));
            } else {
                line = longer;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    pub(super) fn text_height(&self, text: &str, size: f32) -> f32 {
        self.lines(text, size, 0.0).len() as f32 * Sheet::line_height(size)
    }

    /// Text over the width of the page behind the indent.
    pub(super) fn paragraph(&mut self, text: &str, size: f32, indent: f32, part: Part) {
        let lines = self.lines(text, size, indent);
        let mut left = &lines[..];
        while !left.is_empty() {
            let room = self.fitting(0.0, Sheet::line_height(size));
            let mut count = first_part(left.len(), room, LEAST_LINES);
            if count == 0 {
                if !self.at_page_top() {
                    self.next_page();
                    continue;
                }
                count = 1;
            }
            for line in &left[..count] {
                self.line(line, size, indent, part);
            }
            left = &left[count..];
            if !left.is_empty() {
                self.next_page();
            }
        }
    }
}
