// BoltJointCheck - crates/bjc-fem/src/tet/mod.rs
// Free tetrahedral mesher graded by a size field around the bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The mesher works in stages: a closed triangle surface for every body and
//! structure, its volume mesh from the tetrahedral mesher (`tet-mesher`:
//! Delaunay tetrahedralisation, recovery of the surface, quality
//! improvement by flips and smoothing), and second order elements with
//! straight edges in the form of the kernel's mesh; the points around the
//! holes of countersunk heads then move onto the cones. The analysis meshes
//! every joint with this mesher first; the extruding one takes over a joint
//! it refuses.

pub mod bearing;
pub mod build;
pub mod chains;
pub mod check;
pub mod cloud;
pub mod curves;
pub mod export;
pub mod field;
pub mod girth;
pub mod groove;
pub mod imprint;
pub mod justify;
pub mod level;
pub mod loops;
pub mod marks;
pub mod parts;
pub mod quality;
pub mod ring_share;
pub mod seat;
pub mod sheets;
pub mod shell;
pub mod sink;
pub mod surface;
pub mod thin;
pub mod unroll;
pub mod volume;
pub mod wall;
pub mod web;

pub use field::{Field, Grade};
pub use shell::{Face, Part, Shell};
pub use surface::{surface, Surface};
pub use volume::{volume, Volume};
