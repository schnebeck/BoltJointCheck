// BoltJointCheck - crates/bjc-core/src/lib.rs
// Calculation core: joint model, geometry validation, calculations, result tables.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Units throughout the core: millimetre, newton, newton millimetre.
//!
//! Coordinate system as in VDI 2230 Blatt 2: x and z span the interface plane
//! of the joint, y runs along the bolt axes; x, y, z form a right-handed
//! system. A positive axial bolt force is tension.

pub mod adjoining;
pub mod assembly;
mod body_order;
pub mod bolt_share;
pub mod calc;
pub mod countersunk;
pub mod coverage;
pub mod data;
pub mod document;
pub mod eccentric;
pub mod endurance;
mod examples;
pub mod fastener;
pub mod fem;
pub mod fem_solid;
pub mod fittings;
pub mod geometry;
pub mod groove;
pub mod hot_body;
pub mod introduction;
pub mod material;
pub mod model;
pub mod oring;
pub mod outer_diameter;
pub mod pattern;
pub mod project;
pub mod reference_case;
pub mod replace_file;
pub mod seat;
pub mod series;
pub mod shank;
pub mod shearing;
pub mod sizing;
mod standard_sizes;
pub mod strength_class;
pub mod table;
pub mod tightening_method;
pub mod validate;
pub mod yielding;
