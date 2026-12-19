// BoltJointCheck - crates/bjc-fem/src/free_parts.rs
// Plate resilience of the model from the preload alone on plates that are held nowhere.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 1 takes the plate resilience of free plates: only head
//! and nut press on them. The working model holds a face of the joint and
//! couples the load face rigidly to its reference point. Both stiffen the
//! plates near the bolts; a held face that reaches up to the bearing ring
//! of a nut even makes the resilience depend on the mesh, since the edge
//! between the held face and the free ring sharpens with every finer mesh.
//! The plate resilience of the result therefore comes from a run of its
//! own on the same mesh: the bolts take their preload, three nodes of the
//! lowest face hold the joint statically determinate (see `free_hold`),
//! and the interfaces settle as in the preload step of the working model.
//! O-rings stay out; their forces are no part of the plates.
//!
//! A solid bolt measures its own resilience against the plates of the
//! working model (see `solid_section`); its joint keeps the plate
//! resilience of the working model.

use bjc_core::model::Joint;
use fem_contact::kernel::{places, Base, Contact, Run};
use fem_contact::Limits;

use crate::bolt_entries::beam_entries;
use crate::contact::pairs;
use crate::fem_bolts::FemBolt;
use crate::fem_setup::{build, Hold};
use crate::finding::Finding;
use crate::mesh::Mesh;
use crate::seal::Seals;
use crate::steps::{preload_step, Stage};
use crate::washers::WasherPart;
use crate::watch::Watch;

/// The joint as the free run takes it.
pub struct Free<'a> {
    pub joint: &'a Joint,
    pub mesh: &'a Mesh,
    pub bolts: &'a [FemBolt],
    pub washers: &'a [WasherPart],
    pub limits: &'a Limits,
    /// Coefficient of friction of the interfaces; none for sticking pairs.
    pub friction: Option<f64>,
}

/// The state of the free plates under preload alone. A sliding state that
/// does not settle gives way to sticking pairs, as in the working model.
pub fn free_run(free: &Free, watch: &Watch) -> Result<Run, Finding> {
    let mut setup = build(free.mesh, free.joint, free.bolts, Hold::Points)?;
    crate::washers::materials(&mut setup.model, free.washers);
    let mut base = Base::new(&setup.model, free.limits)?;
    let given = free.joint.assembly.friction_interface;
    let mut pairs = pairs(free.mesh, free.friction.unwrap_or(given));
    pairs.extend(crate::washers::pairs(free.mesh, free.washers));
    pairs.extend(setup.cone_pairs.iter().map(|(_, pair)| *pair));
    let mut spots = places(&base, &pairs)?;
    spots.extend(beam_entries(&base, free.bolts)?);
    base.prepare(&spots)?;
    drop(spots);
    watch.check()?;
    let quiet = fem_contact::kernel::Watch::new(None, f64::INFINITY);
    let contact = Contact {
        base: &base,
        pairs: &pairs,
        limits: free.limits,
        watch: &quiet,
    };
    let seal = Seals::default();
    let stage = Stage {
        joint: free.joint,
        bolts: free.bolts,
        setup: &setup,
        ends: None,
        seal: &seal,
    };
    let settled = match preload_step(&contact, watch, &stage, free.friction) {
        Err(Finding::Contact { .. }) if free.friction.is_some() => {
            preload_step(&contact, watch, &stage, None)
        }
        other => other,
    }?;
    Ok(settled.run)
}
