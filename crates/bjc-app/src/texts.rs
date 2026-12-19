// BoltJointCheck - crates/bjc-app/src/texts.rs
// Texts for values of the model and of the results, shared by window and report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{HeadKind, JointKind};
use bjc_core::data::embedding::{Loading, Roughness};
use bjc_core::data::thread;
use bjc_core::fittings::Turned;
use bjc_core::introduction::Introduction;
use bjc_core::model::{LayoutKind, ShapeKind};
use bjc_core::table::{Cell, Column, ResultTable};

use crate::i18n::{fill, tr};

pub fn shape_name(shape: ShapeKind) -> &'static str {
    match shape {
        ShapeKind::Rectangle => tr("shape.rectangle"),
        ShapeKind::Disc => tr("shape.disc"),
        ShapeKind::Ring => tr("shape.ring"),
    }
}

pub fn layout_name(kind: LayoutKind) -> &'static str {
    match kind {
        LayoutKind::Single => tr("layout.single"),
        LayoutKind::Line => tr("layout.line"),
        LayoutKind::Grid => tr("layout.grid"),
        LayoutKind::Circle => tr("layout.circle"),
    }
}

pub fn joint_kind_text(kind: JointKind) -> &'static str {
    match kind {
        JointKind::Through => tr("kind.through"),
        JointKind::Tapped => tr("kind.tapped"),
    }
}

pub fn turned_text(turned: Turned) -> &'static str {
    match turned {
        Turned::Head => tr("turned.head"),
        Turned::Nut => tr("turned.nut"),
    }
}

pub fn roughness_text(roughness: Roughness) -> &'static str {
    match roughness {
        Roughness::Fine => tr("roughness.fine"),
        Roughness::Medium => tr("roughness.medium"),
        Roughness::Coarse => tr("roughness.coarse"),
    }
}

pub fn loading_text(loading: Loading) -> &'static str {
    match loading {
        Loading::Axial => tr("loading.axial"),
        Loading::Shear => tr("loading.shear"),
    }
}

/// The kinds of load introduction without their values, for a choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntroductionMode {
    Rigid,
    Given,
    Table,
}

impl IntroductionMode {
    pub const ALL: [IntroductionMode; 3] = [
        IntroductionMode::Rigid,
        IntroductionMode::Given,
        IntroductionMode::Table,
    ];

    pub fn of(introduction: &Introduction) -> IntroductionMode {
        match introduction {
            Introduction::RigidModel => IntroductionMode::Rigid,
            Introduction::Given { .. } => IntroductionMode::Given,
            Introduction::Table { .. } => IntroductionMode::Table,
        }
    }
}

pub fn introduction_text(mode: IntroductionMode) -> &'static str {
    match mode {
        IntroductionMode::Rigid => tr("introduction.rigid"),
        IntroductionMode::Given => tr("introduction.given"),
        IntroductionMode::Table => tr("introduction.table"),
    }
}

pub fn head_kind_text(kind: HeadKind) -> &'static str {
    match kind {
        HeadKind::Hexagon => tr("head.hexagon"),
        HeadKind::Socket => tr("head.socket"),
        HeadKind::Countersunk => tr("head.countersunk"),
    }
}

/// Column head of a quantity with its unit.
pub fn with_unit(name: &str, unit: &str) -> String {
    fill("format.with_unit", &[name, unit])
}

/// Column head of a quantity with its unit on a second line, for narrow
/// columns.
pub fn stacked_unit(name: &str, unit: &str) -> String {
    format!("{name}\n{}", fill("format.unit_in", &[unit]))
}

/// Number as text with the decimal mark of the user's language.
pub fn format_number(value: f64, decimals: usize) -> String {
    let factor = 10f64.powi(decimals as i32);
    // Adding zero turns a rounded negative zero into a plain zero.
    let rounded = (value * factor).round() / factor + 0.0;
    format!("{rounded:.decimals$}")
        .replace('.', tr("format.decimal"))
        .replace('-', tr("format.minus"))
}

/// Title of a result table; a table for a part of the joint names it.
pub fn table_title(table: &ResultTable) -> String {
    if table.subject.is_empty() {
        tr(table.title).to_string()
    } else {
        let subject = crate::markup::literal(&table.subject);
        fill("table.of_type", &[tr(table.title), &subject])
    }
}

pub fn column_head(column: &Column) -> String {
    if column.unit.is_empty() {
        tr(column.key).to_string()
    } else {
        with_unit(tr(column.key), column.unit)
    }
}

/// Text of a result cell; numbers with the decimals of their column.
pub fn cell_text(cell: &Cell, decimals: usize) -> String {
    match cell {
        Cell::Text(text) => text.clone(),
        Cell::Label(key) => tr(key).to_string(),
        Cell::Number(value) => format_number(*value, decimals),
        Cell::AtLeast(value) => format!("\u{2265} {}", plain_number(*value)),
        Cell::AtMost(value) => format!("\u{2264} {}", plain_number(*value)),
    }
}

/// Largest number of decimals of a dimension that the user enters.
const INPUT_DECIMALS: usize = 3;

/// Number without trailing zeros.
pub fn plain_number(value: f64) -> String {
    let text = format_number(value, INPUT_DECIMALS);
    let decimal = tr("format.decimal");
    if !text.contains(decimal) {
        return text;
    }
    text.trim_end_matches('0')
        .trim_end_matches(decimal)
        .to_string()
}

/// Thread size as on a drawing, for example M12.
pub fn size_name(diameter: f64) -> String {
    fill("thread.size", &[&plain_number(diameter)])
}

fn is_coarse(diameter: f64, pitch: f64) -> bool {
    thread::coarse(diameter).is_some_and(|coarse| coarse.pitch == pitch)
}

/// Pitch with the kind of thread it gives on the diameter.
pub fn pitch_name(diameter: f64, pitch: f64) -> String {
    let number = plain_number(pitch);
    if is_coarse(diameter, pitch) {
        fill("thread.coarse", &[&number])
    } else if thread::fine(diameter, pitch).is_some() {
        fill("thread.fine", &[&number])
    } else {
        number
    }
}

/// Designation of the thread: the size alone for a coarse thread, size and
/// pitch for every other.
pub fn thread_name(diameter: f64, pitch: f64) -> String {
    if is_coarse(diameter, pitch) {
        size_name(diameter)
    } else {
        let numbers = [plain_number(diameter), plain_number(pitch)];
        fill("thread.designation", &[&numbers[0], &numbers[1]])
    }
}
