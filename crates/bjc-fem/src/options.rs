// BoltJointCheck - crates/bjc-fem/src/options.rs
// What a finite element calculation is asked for beside the joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use fem_contact::Limits;

use crate::fem_bolts::BoltMode;
use crate::mesh::Mesh;
use crate::watch::Stop;

/// How the closed parts of the interface take shear.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Friction {
    /// Coulomb's law with the interface friction of the joint.
    #[default]
    Joint,
    /// Coulomb's law with the given coefficient.
    Given(f64),
    /// Closed pairs stick.
    Sticking,
}

/// Settings of a calculation beyond those the joint holds itself.
#[derive(Debug, Clone, Default)]
pub struct Options {
    pub mode: BoltMode,
    /// Axial force that pulls the two ends of every bolt apart. With a
    /// value the loads, the held face and the load face of the joint are
    /// left out and the foot of the first bolt is held.
    pub ends: Option<f64>,
    pub limits: Limits,
    pub friction: Friction,
    /// Signal that ends the calculation at its next round.
    pub stop: Option<Stop>,
    /// Factor on the stiffness of the springs that tie solid bolts to the
    /// plates; without a value 1.
    pub solid_tie: Option<f64>,
    /// Leaves the resilience of the thread turns of Blatt 1 out of solid
    /// bolts, for comparisons with models whose thread is merged.
    pub bare_thread: bool,
    /// Mesh of the bodies built beforehand, for comparisons of meshers;
    /// without one the free tetrahedral mesher meshes the bodies.
    pub mesh: Option<Mesh>,
}
