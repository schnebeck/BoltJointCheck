// MCalc - crates/mcalc-app/src/samples.rs
// Sample projects that are part of the program.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The samples are the project files of the folder `samples`. They are
//! built into the program, so that it stays one file. Their names of
//! bodies, materials, bolts and loads are English; the section `[names]`
//! of a localization file gives them in its language.

use mcalc_core::project::{Project, ProjectError};

use crate::i18n;

/// Start of a line that names an element.
const NAME_LINE: &str = "name = \"";

/// The line with the name in the current language, if it has one.
fn localized_line(line: &str) -> Option<String> {
    let start = line.find(NAME_LINE)? + NAME_LINE.len();
    let length = line[start..].find('"')?;
    let name = &line[start..start + length];
    let local = i18n::find(&format!("names.{name}"))?;
    Some(format!(
        "{}{local}{}",
        &line[..start],
        &line[start + length..]
    ))
}

/// A project text with its names in the current language.
pub fn localized(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        match localized_line(line) {
            Some(local) => result.push_str(&local),
            None => result.push_str(line),
        }
    }
    result
}

/// One sample: the key of its name in the localization file, its file name
/// in the folder of the samples and its project document.
#[derive(Debug, PartialEq, Eq)]
pub struct Sample {
    pub key: &'static str,
    pub file: &'static str,
    pub text: &'static str,
}

impl Sample {
    /// The project with its names in the current language.
    pub fn project(&self) -> Result<Project, ProjectError> {
        Project::from_text(&self.localized())
    }

    /// The project text with its names in the current language.
    pub fn localized(&self) -> String {
        localized(self.text)
    }
}

pub const PATTERN: Sample = Sample {
    key: "sample.pattern",
    text: include_str!("../../../samples/bolt-pattern.mcalc"),
    file: "bolt-pattern.mcalc",
};

pub const ROW: Sample = Sample {
    key: "sample.row",
    text: include_str!("../../../samples/bolt-row.mcalc"),
    file: "bolt-row.mcalc",
};

/// VDI 2230 Blatt 1:2015-11, Annex B, example B1.
pub const PISTON: Sample = Sample {
    key: "sample.piston",
    text: include_str!("../../../samples/vdi-2230-1-b1.mcalc"),
    file: "vdi-2230-1-b1.mcalc",
};

/// VDI 2230 Blatt 1:2015-11, Annex B, example B2.
pub const COUPLING: Sample = Sample {
    key: "sample.coupling",
    text: include_str!("../../../samples/vdi-2230-1-b2.mcalc"),
    file: "vdi-2230-1-b2.mcalc",
};

/// VDI 2230 Blatt 1:2015-11, Annex B, example B3.
pub const FLYWHEEL: Sample = Sample {
    key: "sample.flywheel",
    text: include_str!("../../../samples/vdi-2230-1-b3.mcalc"),
    file: "vdi-2230-1-b3.mcalc",
};

/// VDI 2230 Blatt 1:2015-11, Annex B, example B4.
pub const CONNECTING_ROD: Sample = Sample {
    key: "sample.connecting_rod",
    text: include_str!("../../../samples/vdi-2230-1-b4.mcalc"),
    file: "vdi-2230-1-b4.mcalc",
};

/// VDI 2230 Blatt 1:2015-11, Annex B, example B5.
pub const CYLINDER_COVER: Sample = Sample {
    key: "sample.cylinder_cover",
    text: include_str!("../../../samples/vdi-2230-1-b5.mcalc"),
    file: "vdi-2230-1-b5.mcalc",
};

/// Cover on a ring flange with eight bolts on a bolt circle under a
/// bending moment.
pub const FLANGE: Sample = Sample {
    key: "sample.flange",
    text: include_str!("../../../samples/flange-circle.mcalc"),
    file: "flange-circle.mcalc",
};

/// Cover plate with four countersunk screws in a tapped thread joint.
pub const COUNTERSUNK: Sample = Sample {
    key: "sample.countersunk",
    text: include_str!("../../../samples/countersunk-cover.mcalc"),
    file: "countersunk-cover.mcalc",
};

/// The ring flange of `FLANGE` with an O-ring groove in the interface.
pub const GROOVE: Sample = Sample {
    key: "sample.groove",
    text: include_str!("../../../samples/flange-groove.mcalc"),
    file: "flange-groove.mcalc",
};

/// The samples in the order of the menu.
pub const ALL: [&Sample; 10] = [
    &PATTERN,
    &ROW,
    &PISTON,
    &COUPLING,
    &FLYWHEEL,
    &CONNECTING_ROD,
    &CYLINDER_COVER,
    &FLANGE,
    &COUNTERSUNK,
    &GROOVE,
];
