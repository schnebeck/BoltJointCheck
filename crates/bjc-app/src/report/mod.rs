// BoltJointCheck - crates/bjc-app/src/report/mod.rs
// Calculation report: the confirmed input and its results as a PDF document.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The report is built in two steps. `content` turns the session into a list
//! of blocks: the cover page, headings, paragraphs, tables and a sketch. `layout` flows the
//! blocks over A4 pages of a `sheet`, which writes the PDF.

mod assumptions;
mod backing;
pub mod breaks;
pub mod card;
pub mod content;
pub mod cover;
pub mod csv;
mod fastener_lines;
mod fasteners;
mod fem;
mod hot_bodies;
mod inputs;
pub mod labels;
mod layout;
mod layout_cover;
mod layout_diagram;
mod layout_pictures;
mod layout_sketch;
mod layout_table;
mod layout_text;
mod layout_verdict;
mod loading;
pub(crate) mod margins;
mod patterns;
pub mod pictures;
mod presets;
pub mod raster;
pub(crate) mod safeties;
mod sheet;
mod sheet_shapes;
pub mod sketch;

use std::fs;
use std::io;
use std::path::Path;

pub use content::{blocks, Block, Meta, TextTable};
pub use sheet::printable;

use breaks::Fault;

use crate::build_info;
use crate::i18n::fill;
use crate::session::Session;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportError {
    /// The session holds no confirmed input with results.
    NotConfirmed,
    /// The document cannot be composed; the detail names the cause.
    Document(String),
    File(io::ErrorKind),
}

/// Program name with version, as printed in the report.
pub fn program() -> String {
    fill("report.program", &[&build_info::version()])
}

/// The places where the blocks break a rule of `breaks` on their pages.
pub fn faults(blocks: &[Block]) -> Result<Vec<Fault>, ReportError> {
    let mut sheet = sheet::Sheet::new(&program())?;
    let placed = layout::flow(&mut sheet, blocks);
    Ok(breaks::faults(&placed, layout::EDGE))
}

/// The report as bytes of a PDF document.
pub fn render(session: &Session, meta: &Meta) -> Result<Vec<u8>, ReportError> {
    let content = blocks(session, meta).ok_or(ReportError::NotConfirmed)?;
    let mut sheet = sheet::Sheet::new(&program())?;
    layout::flow(&mut sheet, &content);
    layout::footers(&sheet, &program(), &meta.date);
    sheet.finish()
}

pub fn write(path: &Path, session: &Session, meta: &Meta) -> Result<(), ReportError> {
    let bytes = if csv::is_named(path) {
        let content = blocks(session, meta).ok_or(ReportError::NotConfirmed)?;
        csv::text(&content).into_bytes()
    } else {
        render(session, meta)?
    };
    fs::write(path, bytes).map_err(|error| ReportError::File(error.kind()))
}
