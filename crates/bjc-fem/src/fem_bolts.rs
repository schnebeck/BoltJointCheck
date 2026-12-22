// BoltJointCheck - crates/bjc-fem/src/fem_bolts.rs
// Bolts of the model: beams with the stiffness and the preload of their fastener type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A bolt is a beam between two reference points on its axis. The head
//! point carries the bearing ring under the head or the cone ring of a
//! countersunk head, the foot point the nut bearing ring or the wall of
//! the tapped hole over the engaged length.
//!
//! In the guideline mode the bolt is idealised piece by piece (VDI 2230
//! Blatt 2:2014-12, 7.2.2.4) with the pieces of Blatt 1, 5.1.1: shank and
//! free thread are beams over the clamp length with their own sections;
//! head, engaged thread core and nut region are springs at the two ends.
//! Axial and bending resilience of the chain are delta_S and beta_S of
//! Blatt 1, Eq. (19) to (34). The equivalent mode is one beam with the
//! sections A_ers and I_ers of Blatt 2, Eq. (79), which has the same
//! resiliences. The cylinder mode is the plain cylinder of the nominal
//! diameter over the clamp length, as solid models with smooth shanks
//! have it; with ends it adds the springs of head and engaged length that
//! such a solid bolt has as well.
//!
//! In a tapped joint the mesh holds the body around the engaged thread,
//! and the wall of the hole carries the foot point: the body deforms there
//! as Blatt 1 counts it with the length l_M of the tapped thread region,
//! Eq. (26) and (27). The chain leaves the axial part of that piece out:
//! against a solid of the cut thread (`tools/fem_reference/check_thread.py`)
//! the sum of bolt and plates is then 2 to 3 % too stiff, with it 6 to 10 %
//! too soft. Its bending part stays: the foot point follows the mean
//! rotation of the wall over the engaged length, while the bolt bends
//! inside it, and the flange of `tests/joint_flange.rs` meets the bending
//! moment of its solid reference only with it.
//!
//! Shear follows the area of each piece. Torsion follows the polar moment
//! 2 I of each piece; the guideline gives no torsional resilience, and a
//! round section has this relation.

use bjc_core::calc::single::bolt_pieces::{BoltPieces, Piece};
use bjc_core::calc::single::point::{point, Point};
use bjc_core::model::Joint;
use bjc_core::shank::MAX_SECTIONS;
use fem_contact::beam::{stiffness, Matrix, Section};
use serde::{Deserialize, Serialize};

use crate::beam_chain::{chain, Link};
use crate::finding::Finding;
use crate::joint_model::POISSON;
use crate::mesh::Mesh;

/// Shear area of a circular section relative to its area.
const SHEAR_SHARE: f64 = 0.9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BoltMode {
    #[default]
    Guideline,
    Equivalent,
    Cylinder,
    CylinderEnds,
    /// Solid of model class III, see `solid_bolts`.
    Solid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FemBolt {
    pub name: String,
    pub fastener: usize,
    pub preload: f64,
    /// One beam with the axial and bending resilience of the bolt over its
    /// length, Blatt 2, Eq. (79).
    pub section: Section,
    /// Stiffness of the bolt between its two reference points.
    pub matrix: Matrix,
    pub foot: [f64; 3],
    pub head: [f64; 3],
    /// The solid of a solid bolt, whose matrix is then zero.
    pub solid: Option<Box<crate::solid_bolts::SolidPart>>,
}

/// The bolting point of every fastener type in use, by the index of the type.
pub fn points(joint: &Joint) -> Result<Vec<Option<Point>>, Finding> {
    let used = joint.used_fasteners();
    let mut found = vec![None; joint.fasteners.len()];
    for fastener in used {
        let known = point(joint, fastener).map_err(|_| Finding::Fastener { fastener })?;
        found[fastener] = Some(known);
    }
    Ok(found)
}

/// Preload of a fastener type: the given value or the smallest preload in
/// service F_Vmin = F_Mzul / alpha_A - F_Z (VDI 2230 Blatt 2, 7.4, R2).
pub fn preload(joint: &Joint, point: &Point) -> (f64, bool) {
    let usable = |value: &f64| value.is_finite() && *value > 0.0;
    match joint.fem.preload.filter(usable) {
        Some(given) => (given, true),
        None => (point.service, false),
    }
}

fn beam(piece: &Piece, length: f64) -> Section {
    let shear_modulus = piece.modulus / (2.0 * (1.0 + POISSON));
    Section {
        axial: 1.0 / piece.resilience(),
        bending: piece.modulus * piece.inertia,
        shear: shear_modulus * piece.area * SHEAR_SHARE,
        torsion: shear_modulus * 2.0 * piece.inertia,
        length,
    }
}

fn spring(piece: &Piece) -> Link {
    Link::Spring {
        axial: 1.0 / piece.resilience(),
        bending: 1.0 / piece.bending(),
        torsion: 1.0 / twist(piece),
    }
}

/// Torsional resilience of a piece, about the polar moment 2 I.
fn twist(piece: &Piece) -> f64 {
    let shear_modulus = piece.modulus / (2.0 * (1.0 + POISSON));
    piece.length / (shear_modulus * 2.0 * piece.inertia)
}

/// Axial resilience of the nut or tapped thread region in the model: none
/// in a tapped joint (see the module doc).
fn nut_resilience(pieces: &BoltPieces, tapped: bool) -> f64 {
    if tapped {
        0.0
    } else {
        pieces.nut.resilience()
    }
}

/// The spring at the foot: nut or tapped thread region and engaged thread
/// core in series.
fn foot(pieces: &BoltPieces, tapped: bool) -> Link {
    let [nut, core] = [&pieces.nut, &pieces.engaged];
    Link::Spring {
        axial: 1.0 / (nut_resilience(pieces, tapped) + core.resilience()),
        bending: 1.0 / (nut.bending() + core.bending()),
        torsion: 1.0 / (twist(nut) + twist(core)),
    }
}

/// One beam with the resiliences of all pieces over `length`: the
/// sections A_ers and I_ers of Eq. (79).
fn equivalent(pieces: &BoltPieces, length: f64, tapped: bool) -> Section {
    let modulus = pieces.shank.modulus;
    let resilience = pieces.resilience() - pieces.nut.resilience() + nut_resilience(pieces, tapped);
    let piece = Piece {
        length,
        area: length / (resilience * modulus),
        inertia: length / (pieces.bending() * modulus),
        modulus,
    };
    beam(&piece, length)
}

/// The links from the foot to the head; beam pieces share `length`.
fn links(pieces: &BoltPieces, length: f64, beams: &[Piece], tapped: bool) -> Vec<Link> {
    let reach: f64 = beams.iter().map(|piece| piece.length).sum();
    let mut found = vec![foot(pieces, tapped)];
    for piece in beams.iter().filter(|piece| piece.length > 0.0) {
        found.push(Link::Beam(beam(piece, length * piece.length / reach)));
    }
    found.push(spring(&pieces.head));
    found
}

/// The pieces of the cylinder of the nominal diameter, with the end pieces
/// of a smooth solid bolt.
fn cylinder(pieces: &BoltPieces, clamp_length: f64) -> BoltPieces {
    let plain = |length: f64| Piece {
        length,
        ..pieces.shank
    };
    BoltPieces {
        head: pieces.head,
        sections: [plain(0.0); MAX_SECTIONS],
        shank: plain(clamp_length),
        thread: plain(0.0),
        engaged: plain(pieces.engaged.length),
        nut: Piece {
            area: pieces.shank.area,
            inertia: pieces.shank.inertia,
            ..pieces.nut
        },
        bore: 0.0,
    }
}

/// The section of one beam with the resiliences of the bolt and the
/// stiffness between its two reference points `length` apart; `tapped`
/// for a bolt in a tapped hole of the mesh (see the module doc).
pub fn stiffnesses(point: &Point, length: f64, mode: BoltMode, tapped: bool) -> (Section, Matrix) {
    let pieces = point.resilience.pieces;
    let clamp_length = point.resilience.clamp_length;
    match mode {
        BoltMode::Guideline => {
            let beams = pieces.free_from_foot();
            let matrix = chain(&links(&pieces, length, &beams, tapped));
            (equivalent(&pieces, length, tapped), matrix)
        }
        BoltMode::Solid => (equivalent(&pieces, length, tapped), [[0.0; 12]; 12]),
        BoltMode::Equivalent => {
            let section = equivalent(&pieces, length, tapped);
            (section, stiffness(&section))
        }
        BoltMode::Cylinder => {
            let mut section = beam(&cylinder(&pieces, clamp_length).shank, length);
            section.axial *= clamp_length / length;
            (section, stiffness(&section))
        }
        BoltMode::CylinderEnds => {
            let plain = cylinder(&pieces, clamp_length);
            let matrix = chain(&links(&plain, length, &[plain.shank], tapped));
            (equivalent(&plain, length, tapped), matrix)
        }
    }
}

/// The beams of all bolts of the joint in the mesh.
pub fn fem_bolts(
    joint: &Joint,
    mesh: &Mesh,
    points: &[Option<Point>],
    mode: BoltMode,
) -> Result<Vec<FemBolt>, Finding> {
    let mut found = Vec::new();
    for (bolt, place) in joint.bolts().iter().enumerate() {
        let missing = Finding::BoltSets { bolt };
        let sets = mesh.bolts.get(bolt).ok_or(missing.clone())?;
        let known = points.get(place.fastener).and_then(|point| point.as_ref());
        let point = known.ok_or(Finding::Fastener {
            fastener: place.fastener,
        })?;
        let height = |node: &usize| mesh.nodes[*node][1];
        // A head on a cone bears over a height; its point lies midway, at
        // the depth where the clamp length starts.
        let low = sets.head.iter().map(height).reduce(f64::min);
        let high = sets.head.iter().map(height).reduce(f64::max);
        let head = low.zip(high).map(|(low, high)| (low + high) / 2.0);
        let head = head.ok_or(missing.clone())?;
        let below = if sets.nut.is_empty() {
            sets.thread.iter().map(height).reduce(f64::max)
        } else {
            sets.nut.first().map(height)
        };
        let foot = below.ok_or(missing.clone())?;
        let length = head - foot;
        if !(length.is_finite() && length > 0.0) {
            return Err(missing);
        }
        let tapped = !joint.assembly.has_nut();
        let (section, matrix) = stiffnesses(point, length, mode, tapped);
        found.push(FemBolt {
            name: place.name.clone(),
            fastener: place.fastener,
            preload: preload(joint, point).0,
            section,
            matrix,
            foot: [place.x, foot, place.z],
            head: [place.x, head, place.z],
            solid: None,
        });
    }
    Ok(found)
}
