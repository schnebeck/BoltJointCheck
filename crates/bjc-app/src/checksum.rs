// BoltJointCheck - crates/bjc-app/src/checksum.rs
// Checksum that ties a report to its input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The checksum covers what the calculation reads: the joint with its
//! settings and the choice of calculations, in the form the project file
//! holds them. The entries that only name the joint on the report stay
//! out. A project file that gives the checksum of a report holds the input
//! of that report.

use bjc_core::document::Document;
use bjc_core::project::Project;
use sha2::{Digest, Sha256};

/// Bytes of the hash that are shown.
const SHOWN: usize = 8;
/// Bytes of one group of digits.
const GROUP: usize = 2;

/// The SHA-256 of the whole project with the entries that only name the
/// joint: two projects of the same one give the same report.
pub fn whole(project: &Project) -> Option<String> {
    let text = project.to_text().ok()?;
    let hash = Sha256::digest(text.as_bytes());
    Some(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The first digits of the SHA-256 of the input in groups of four; none
/// for an input that has no text form.
pub fn of(project: &Project) -> Option<String> {
    let mut input = project.clone();
    input.document = Document::default();
    let text = input.to_text().ok()?;
    let hash = Sha256::digest(text.as_bytes());
    let groups: Vec<String> = hash[..SHOWN]
        .chunks(GROUP)
        .map(|bytes| bytes.iter().map(|byte| format!("{byte:02x}")).collect())
        .collect();
    Some(groups.join(" "))
}
