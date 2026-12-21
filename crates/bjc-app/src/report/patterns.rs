// BoltJointCheck - crates/bjc-app/src/report/patterns.rs
// Table of the bolt patterns in the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::{Joint, Layout, Pattern};

use super::content::TextTable;
use crate::i18n::tr;
use crate::texts::{layout_name, plain_number as number};
use crate::ui::{bolt_places, input_patterns, seat_choice};

/// Texts of the five layout cells: count, spacing or diameter, angle, second
/// count and second spacing.
fn layout_cells(layout: &Layout) -> [String; 5] {
    let blank = String::new;
    let whole = |count: usize| count.to_string();
    match *layout {
        Layout::Single => [blank(), blank(), blank(), blank(), blank()],
        Layout::Line {
            count,
            spacing: length,
            angle,
        }
        | Layout::Circle {
            count,
            diameter: length,
            angle,
        } => [
            whole(count),
            number(length),
            number(angle),
            blank(),
            blank(),
        ],
        Layout::Grid {
            count_x,
            count_z,
            spacing_x,
            spacing_z,
        } => [
            whole(count_x),
            number(spacing_x),
            blank(),
            whole(count_z),
            number(spacing_z),
        ],
    }
}

/// Columns of name and place; type and thread follow them.
const PLACE_COLUMNS: usize = 3;

/// The bolts that the patterns yield, as the calculations take them. With
/// a single fastener type in use its name and thread stand in the table
/// of the patterns, and every row would repeat them.
pub fn places(joint: &Joint) -> TextTable {
    let mut head = bolt_places::head();
    let row = |bolt| bolt_places::row(bolt, &joint.fasteners);
    let mut rows: Vec<Vec<String>> = joint.bolts().iter().map(row).collect();
    let mut numeric = vec![false, true, true, false, false];
    if joint.used_fasteners().len() <= 1 {
        head.truncate(PLACE_COLUMNS);
        numeric.truncate(PLACE_COLUMNS);
        for row in &mut rows {
            row.truncate(PLACE_COLUMNS);
        }
    }
    TextTable {
        caption: tr("input.bolt_places").to_string(),
        numeric,
        head,
        rows,
    }
}

/// One row per pattern, with the name of its fastener type.
pub fn table(joint: &Joint) -> TextTable {
    let head = input_patterns::head();
    let missing = tr("fastener.missing");
    let row = |pattern: &Pattern| {
        let kind = layout_name(pattern.layout.kind()).to_string();
        let fastener = joint.fasteners.get(pattern.fastener);
        let mut cells = vec![pattern.name.clone(), kind];
        cells.extend([pattern.x, pattern.z].map(number));
        cells.extend(layout_cells(&pattern.layout));
        cells.push(
            fastener
                .map_or(missing, |kind| kind.name.as_str())
                .to_string(),
        );
        cells.push(seat_choice::text_of(&joint.fasteners, pattern.fastener).to_string());
        cells
    };
    let numeric = (0..head.len())
        .map(|index| (2..=8).contains(&index))
        .collect();
    TextTable {
        caption: tr("input.bolts").to_string(),
        head,
        numeric,
        rows: joint.patterns.iter().map(row).collect(),
    }
}
