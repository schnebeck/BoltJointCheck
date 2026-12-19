// BoltJointCheck - crates/bjc-app/src/glossary.rs
// Explanations of the formula symbols that the result tables show.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every column head and every name in the quantity column of a result
//! table is classified: either it carries a symbol, explained by one entry
//! of the `glossary` section of the localization file, or it is a plain
//! word that needs no explanation. A symbol that appears in several tables
//! points to the same entry, so it reads the same everywhere. Names that
//! are not classified at all are a gap that the tests report.

use bjc_core::table::{Cell, Column};

use crate::glossary_keys;
use crate::i18n::tr;

/// Classification of a column head or a quantity name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gloss {
    /// Key of the explanation in the localization file.
    Explained(&'static str),
    /// A plain word without a symbol.
    Plain,
}

/// Key of the column whose cells name the quantity of their row.
pub const QUANTITY_COLUMN: &str = "col.quantity";
/// Key of the column whose cells name the calculation step of their row.
pub const STEP_COLUMN: &str = "col.step";

/// Classification of the localization key of a column head or a row name.
pub fn of_key(key: &str) -> Option<Gloss> {
    glossary_keys::of_key(key)
}

/// Classification of a name written as it is: symbols of the rigid body
/// tables and the steps of VDI 2230 Blatt 1.
pub fn of_text(text: &str) -> Option<Gloss> {
    let key = match text {
        "x_S" | "z_S" => "glossary.centroid",
        "F_x" | "F_y" | "F_z" => "glossary.resultant_force",
        "M_x" | "M_y" | "M_z" => "glossary.resultant_moment",
        "F_Amax" => "glossary.axial_max",
        "F_qmax" => "glossary.shear_max",
        "R2" => "glossary.step_clamp",
        "R3" => "glossary.step_load_factor",
        "R4" => "glossary.step_embedding",
        "R5" => "glossary.step_preload_min",
        "R6" => "glossary.step_preload_max",
        "R7" => "glossary.step_assembly",
        "R8" => "glossary.step_working",
        "R9" => "glossary.step_fatigue",
        "R10" => "glossary.step_pressure",
        "R11" => "glossary.step_engagement",
        "R12" => "glossary.step_slip",
        "R13" => "glossary.step_torque",
        "ISO 10642" => "glossary.step_head",
        _ => return None,
    };
    Some(Gloss::Explained(key))
}

/// Classification of a cell in the quantity or step column.
pub fn of_cell(cell: &Cell) -> Option<Gloss> {
    match cell {
        Cell::Label(key) => of_key(key),
        Cell::Text(text) => of_text(text),
        Cell::Number(_) | Cell::AtLeast(_) | Cell::AtMost(_) => None,
    }
}

/// Explanation of a classified name; none for plain words.
pub fn explanation(gloss: Option<Gloss>) -> Option<&'static str> {
    match gloss? {
        Gloss::Explained(key) => Some(tr(key)),
        Gloss::Plain => None,
    }
}

/// Explanation of a column head.
pub fn of_column(column: &Column) -> Option<&'static str> {
    explanation(of_key(column.key))
}

/// Explanation of a cell in the column `column`: names of quantities and
/// steps carry one, values do not.
pub fn of_entry(column: &Column, cell: &Cell) -> Option<&'static str> {
    let named = column.key == QUANTITY_COLUMN || column.key == STEP_COLUMN;
    if !named {
        return None;
    }
    explanation(of_cell(cell))
}
