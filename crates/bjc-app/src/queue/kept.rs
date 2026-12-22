// BoltJointCheck - crates/bjc-app/src/queue/kept.rs
// Result file of one project of the queue.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The file starts with a mark and the record as text: how the calculation
//! went, for which input and by which program. The finite element results
//! follow packed. The overview of the queue reads the record alone, so many
//! large files open at once. The packed part counts only for the program
//! that wrote it: another one may lay the results out in another way.

use std::fs::File;
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;

use bjc_core::replace_file::replace_file;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::evidence::Backing;
use crate::fem_run::Outcome;

/// Extension of the result files.
pub const EXTENSION: &str = "bjcr";

const MARK: &[u8; 6] = b"BJCR1\n";
/// Longest record that is read, in bytes.
const RECORD_LIMIT: u32 = 1 << 20;
/// Longest unpacked results that are read, in bytes.
const RESULT_LIMIT: u64 = 2 << 30;

/// How the calculation of a project ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    Fulfilled,
    /// Every check holds, but one asks for a judgement.
    Judgement,
    Failed,
    /// The input has errors or cannot be read.
    Input,
    /// The calculation refuses the joint.
    NoResult,
    TimeOver,
    /// The program ended without an answer.
    Broken,
}

/// A check and its reserve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tightest {
    /// Name of the check with the marks of `markup`.
    pub check: String,
    /// Reserve against the required value, as a share of it.
    pub reserve: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// Version and commit of the program.
    pub program: String,
    /// Digest of the project, see `checksum::whole`.
    pub input: String,
    pub ending: Ending,
    /// The verdict in words, or why there is none.
    pub detail: String,
    pub seconds: f64,
    /// Extensions of the reports that belong to this record.
    #[serde(default)]
    pub reports: Vec<String>,
    /// Digest of the packed results; empty without results.
    #[serde(default)]
    pub results: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tightest: Option<Tightest>,
    /// The reserve of every check that has one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub margins: Vec<Tightest>,
}

/// The finite element results of a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Results {
    pub main: Outcome,
    pub backing: Backing,
}

/// The program as the records name it.
pub fn program() -> String {
    let words = [env!("CARGO_PKG_VERSION"), env!("BJC_BUILD")];
    words.join(" ").trim_end().to_string()
}

fn digest(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn invalid<E>(_: E) -> io::Error {
    ErrorKind::InvalidData.into()
}

fn pack(results: &Results) -> io::Result<Vec<u8>> {
    let mut packed = DeflateEncoder::new(Vec::new(), Compression::fast());
    packed.write_all(&postcard::to_stdvec(results).map_err(invalid)?)?;
    packed.finish()
}

/// Writes the record and the results behind it.
pub fn write(path: &Path, record: &Record, results: Option<&Results>) -> io::Result<()> {
    let packed = results.map(pack).transpose()?.unwrap_or_default();
    let mut record = record.clone();
    record.results = match results {
        Some(_) => digest(&packed),
        None => String::new(),
    };
    let text = toml::to_string(&record).map_err(invalid)?;
    let length = u32::try_from(text.len()).map_err(invalid)?;
    let parts = [&MARK[..], &length.to_le_bytes(), text.as_bytes(), &packed];
    replace_file(path, &parts.concat())
}

fn record(file: &mut File) -> io::Result<Record> {
    let mut mark = [0; MARK.len()];
    file.read_exact(&mut mark)?;
    let mut length = [0; 4];
    file.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length);
    if &mark != MARK || length > RECORD_LIMIT {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut text = vec![0; length as usize];
    file.read_exact(&mut text)?;
    let text = String::from_utf8(text).map_err(invalid)?;
    toml::from_str(&text).map_err(invalid)
}

/// The record of a result file.
pub fn read_record(path: &Path) -> io::Result<Record> {
    record(&mut File::open(path)?)
}

/// The record with its results; an error when this program cannot read
/// them. None where the record has no results.
pub fn read(path: &Path) -> io::Result<(Record, Option<Results>)> {
    let mut file = File::open(path)?;
    let record = record(&mut file)?;
    if record.results.is_empty() {
        return Ok((record, None));
    }
    let mut packed = Vec::new();
    file.read_to_end(&mut packed)?;
    if record.program != program() || digest(&packed) != record.results {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::new();
    let unpacked = DeflateDecoder::new(packed.as_slice());
    unpacked.take(RESULT_LIMIT).read_to_end(&mut bytes)?;
    let results = postcard::from_bytes(&bytes).map_err(invalid)?;
    Ok((record, Some(results)))
}
