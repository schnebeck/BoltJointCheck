// BoltJointCheck - crates/bjc-fem/src/tet/volume.rs
// The volume mesh of the surface from the tetrahedral mesher.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The shells of the surface go to the mesher in their order, each with
//! its index as part number and with the kinds of its triangles, so the
//! walls around the holes stay walls where their radius changes with the
//! height. The mesher fills every shell with tetrahedra graded by the size
//! field of the surface; points keep the numbers of the surface, interior
//! and recovery points follow behind.

use tet_mesher::{tetrahedralize, Error, Input, Mesh, Options};

use crate::finding::Finding;
use crate::tet::shell::Part;
use crate::tet::surface::Surface;

/// The tetrahedral mesh with the body or structure of every block: block
/// `index` holds the part number `index`, the part `parts[index]`.
#[derive(Debug, Clone)]
pub struct Volume {
    pub mesh: Mesh,
    pub parts: Vec<Part>,
}

/// Largest number of corner points of a tetrahedral mesh before the
/// recovery of the surface. A mesh of second order has about seven nodes
/// per corner point, so the bound keeps the nodes near the limit of the
/// extruding mesher.
pub const POINT_LIMIT: usize = 60_000;

/// The refusal of a mesh with `points` corner points.
#[track_caller]
pub fn too_many(points: usize) -> Finding {
    let at = std::panic::Location::caller();
    crate::trace::line(|| format!("tet mesh: point limit at {}:{}", at.file(), at.line()));
    Finding::NodeLimit {
        nodes: 7 * points,
        limit: 7 * POINT_LIMIT,
    }
}

/// Body of a part.
pub fn body_of(part: Part) -> usize {
    match part {
        Part::Body(body) | Part::Adjoining(body) => body,
    }
}

/// The finding of a refusal of the mesher.
fn finding(error: Error, parts: &[Part]) -> Finding {
    match error {
        Error::TooManyPoints { points, .. } => too_many(points),
        Error::OpenShell { shell } => Finding::OpenSurface {
            body: parts.get(shell).copied().map_or(0, body_of),
        },
        Error::SizeField => Finding::Settings,
        _ => Finding::Triangulation,
    }
}

/// The volume mesh of the surface.
pub fn volume(surface: &Surface) -> Result<Volume, Finding> {
    let parts: Vec<Part> = surface.shells.iter().map(|shell| shell.part).collect();
    let shells = surface.shells.iter().enumerate();
    let input = Input {
        points: surface.points.clone(),
        shells: shells.map(|(index, shell)| shell.mesher(index)).collect(),
    };
    let options = Options {
        point_limit: POINT_LIMIT,
    };
    let mesh =
        tetrahedralize(&input, &surface.field, &options).map_err(|error| finding(error, &parts))?;
    Ok(Volume { mesh, parts })
}
