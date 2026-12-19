// BoltJointCheck - crates/bjc-core/src/calc/single/bolt_pieces.rs
// Cylindrical pieces of the bolt with their axial and bending resilience.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1.1.1 and 5.1.1.2. The bolt is a
//! series of cylindrical pieces: head, shank, free loaded thread, engaged
//! thread core and nut or tapped thread region. Each piece has the
//! substitutional length of the guideline and the section that goes with
//! it. The axial resilience delta_S is the sum of l_i / (E A_i), Eq. (19)
//! to (31); the bending resilience beta_S is the sum of l_i / (E I_i) with
//! the same lengths, Eq. (33) and (34).
//!
//! A countersunk head has an internal drive; Blatt 1 gives no value for
//! its form and allows the values of Eq. (30) and (31) as an
//! approximation, so it takes l_SK = 0.4 d of Eq. (31).
//!
//! A hollow bolt loses its bore in every piece of the bolt itself; the nut
//! or tapped thread region keeps A_N, as in example B3.
//!
//! The shank is the sections of the type, such as a waist or a centring
//! collar, and the plain shank over the rest of l_1, each a piece of its
//! own, Eq. (19) with delta_1, delta_2 and so on.
//!
//! Shank and free thread lie between the bearing planes and together span
//! the clamp length l_K. Head, engaged core and nut region stand for the
//! compliance of the load transfer at the two ends; they have no length of
//! their own in the clamped stack.

use std::f64::consts::PI;

use super::equations::bar_resilience;
use crate::assembly::{HeadKind, JointKind};
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::model::Joint;
use crate::shank::{CrossSection, MAX_SECTIONS};

/// Substitutional extension length of the head over d, Eq. (30) and (31).
const HEAD_LENGTH_HEXAGON: f64 = 0.5;
const HEAD_LENGTH_SOCKET: f64 = 0.4;
/// Substitutional length of the engaged thread core over d, Eq. (22).
const ENGAGED_CORE_LENGTH: f64 = 0.5;
/// Substitutional length of the nut or tapped thread region over d, Eq. (26) and (27).
const NUT_LENGTH_THROUGH: f64 = 0.4;
const NUT_LENGTH_TAPPED: f64 = 0.33;

/// One cylindrical piece of the bolt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// Substitutional length l_i in mm.
    pub length: f64,
    /// Cross-section A_i in mm^2.
    pub area: f64,
    /// Second moment of area I_i in mm^4.
    pub inertia: f64,
    /// Modulus of elasticity in N/mm^2.
    pub modulus: f64,
}

impl Piece {
    fn round(length: f64, area: f64, modulus: f64) -> Piece {
        Piece {
            length,
            area,
            inertia: area * area / (4.0 * PI),
            modulus,
        }
    }

    /// A cylinder of the diameter `diameter` with the bore `bore`.
    fn tube(length: f64, diameter: f64, bore: f64, modulus: f64) -> Piece {
        let section = CrossSection { diameter, bore };
        Piece {
            length,
            area: section.area(),
            inertia: PI / 64.0 * (diameter.powi(4) - bore.powi(4)),
            modulus,
        }
    }

    /// Axial resilience l_i / (E A_i) in mm/N.
    pub fn resilience(&self) -> f64 {
        bar_resilience(self.length, self.modulus, self.area)
    }

    /// Bending resilience l_i / (E I_i) in 1/(N mm), Eq. (33).
    pub fn bending(&self) -> f64 {
        bar_resilience(self.length, self.modulus, self.inertia)
    }
}

/// The pieces of a bolt from the head to the nut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltPieces {
    pub head: Piece,
    /// The listed sections of the shank from the head downwards; the
    /// unused ones have no length.
    pub sections: [Piece; MAX_SECTIONS],
    /// The plain shank under the listed sections.
    pub shank: Piece,
    pub thread: Piece,
    pub engaged: Piece,
    pub nut: Piece,
    /// Bore d_b of a hollow bolt; zero for a solid one.
    pub bore: f64,
}

impl BoltPieces {
    pub fn all(&self) -> Vec<Piece> {
        let mut found = vec![self.head];
        found.extend(self.sections);
        found.extend([self.shank, self.thread, self.engaged, self.nut]);
        found
    }

    /// The pieces between the bearing planes from the foot upwards: free
    /// thread, plain shank and the listed sections.
    pub fn free_from_foot(&self) -> Vec<Piece> {
        let mut found = vec![self.thread, self.shank];
        found.extend(self.sections.iter().rev());
        found
    }

    /// Axial resilience delta_S of the bolt in mm/N.
    pub fn resilience(&self) -> f64 {
        self.all().iter().map(Piece::resilience).sum()
    }

    /// Bending resilience beta_S of the bolt in 1/(N mm), Eq. (34).
    pub fn bending(&self) -> f64 {
        self.all().iter().map(Piece::bending).sum()
    }

    /// The same bolt with the free loaded thread as a cylinder of the
    /// stress diameter d_S in place of the core diameter d_3.
    pub fn with_stress_thread(mut self, thread: &Thread) -> BoltPieces {
        let piece = self.thread;
        let diameter = thread.stress_diameter();
        self.thread = Piece::tube(piece.length, diameter, self.bore, piece.modulus);
        self
    }
}

/// Nut or tapped thread region, Eq. (24) to (27): the tapped region has the
/// modulus of the body it is cut into.
fn nut(joint: &Joint, fastener: &Fastener, thread: &Thread) -> Piece {
    let tapped = joint.bodies.first().map(|body| body.material.modulus);
    let (length_factor, modulus) = match (joint.assembly.joint_kind, tapped) {
        (JointKind::Tapped, Some(modulus)) => (NUT_LENGTH_TAPPED, modulus),
        _ => (NUT_LENGTH_THROUGH, fastener.modulus_bolt),
    };
    Piece::round(length_factor * thread.d, thread.nominal_area(), modulus)
}

/// The pieces of a bolt of the type `fastener` over the clamp length.
pub fn bolt_pieces(
    joint: &Joint,
    fastener: &Fastener,
    thread: &Thread,
    clamp_length: f64,
) -> BoltPieces {
    let modulus = fastener.modulus_bolt;
    let bore = fastener.bore_diameter();
    let tube = |length: f64, diameter: f64| Piece::tube(length, diameter, bore, modulus);
    let mut sections = [tube(0.0, thread.d); MAX_SECTIONS];
    for (slot, section) in sections.iter_mut().zip(&fastener.shank_sections) {
        *slot = tube(section.length, section.diameter);
    }
    let head_factor = match fastener.head_kind {
        HeadKind::Hexagon => HEAD_LENGTH_HEXAGON,
        HeadKind::Socket | HeadKind::Countersunk => HEAD_LENGTH_SOCKET,
    };
    let free = clamp_length - fastener.shank_length;
    BoltPieces {
        head: tube(head_factor * thread.d, thread.d),
        sections,
        shank: tube(
            fastener.plain_shank_length().max(0.0),
            fastener.shank_diameter(),
        ),
        thread: tube(free, thread.d3),
        engaged: tube(ENGAGED_CORE_LENGTH * thread.d, thread.d3),
        nut: nut(joint, fastener, thread),
        bore,
    }
}
