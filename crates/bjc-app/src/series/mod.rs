// BoltJointCheck - crates/bjc-app/src/series/mod.rs
// Series of variants: the reserve of every check over one changed value.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `model` calculates the variants at once with the model calculation,
//! `kept` reads the results that the queue has for them. Both give a
//! `Curve`, which the window draws and the CSV table lists.

pub mod curve;
pub mod kept;
pub mod model;
pub mod projects;
pub mod table;
pub mod words;
