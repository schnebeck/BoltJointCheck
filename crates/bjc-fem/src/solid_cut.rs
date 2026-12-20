// BoltJointCheck - crates/bjc-fem/src/solid_cut.rs
// The preload cut of a solid bolt: open under preload, locked under the working loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The mechanical preload of VDI 2230 Blatt 2:2014-12, 7.2.2.2: the shank
//! is cut across its middle. Under preload the two faces of the cut are
//! free; the preload pulls them towards each other through two
//! distributing couplings, the lower face up and the upper face down, so
//! the bolt is stretched and the plates are pressed by exactly the
//! preload. The two halves of the bolt hang on the plates through the
//! ties of head, nut and engaged thread. The faces then overlap by the
//! shortening of the bolt.
//!
//! The cut stays a cross-section of the shank, as the relative displacement
//! of the nodes in the shank of 7.2.2.2 keeps it: stiff springs between the
//! reference points of the two couplings hold the faces together across
//! the axis and against turning, and leave them free only along the axis.
//! The bolt therefore carries bending and shear under preload, and the
//! springs keep what they carry under the working loads.
//!
//! Under the working loads every node pair of the cut is joined by stiff
//! springs in all three directions, and forces hold the springs free of
//! strain in the state under preload. The bolt is then one piece,
//! shortened by the overlap, as a tightened bolt is.
//!
//! Along the axis the springs of the pairs together carry the resilience
//! of the engaged thread that the model lacks (Blatt 2, 7.3.1.3): delta_G
//! plus delta_M of Blatt 1 less what the model shows between the core where
//! the clamp length starts and the plate ring there under preload. Where
//! the model is that soft already, the springs stay stiff. The bending of
//! the bolt keeps the stiff springs between the two couplings.

use fem_contact::kernel::{Base, Entry, Run};
use fem_contact::Dof;

use crate::finding::Finding;
use crate::solid_bolts::SolidPart;

/// Displacement of the upper node relative to the lower one along an
/// axis, as a sum of unknowns times factors.
fn relative(
    base: &Base,
    [lower, upper]: [usize; 2],
    axis: usize,
) -> Result<Vec<(usize, f64)>, Finding> {
    let node = |node: usize| Dof::Node { node, axis };
    let mut terms = base.terms(node(upper))?;
    let below = base.terms(node(lower))?;
    terms.extend(
        below
            .into_iter()
            .map(|(unknown, factor)| (unknown, -factor)),
    );
    Ok(terms)
}

/// Entries of the springs that hold the two faces of the cut together
/// across the axis and against turning: translation along x and z and
/// rotation about all three axes of the reference points.
pub fn section_entries(base: &Base, part: &SolidPart) -> Result<Vec<Entry>, Finding> {
    let [lower, upper] = part.couplings;
    let across = part.lock * part.cut.len() as f64;
    let turning = part.lock * part.spread.max(f64::MIN_POSITIVE);
    let mut entries = Vec::new();
    for (component, stiffness) in [
        (0, across),
        (2, across),
        (3, turning),
        (4, turning),
        (5, turning),
    ] {
        let reference = |coupling: usize| Dof::Reference {
            coupling,
            component,
        };
        let mut terms = base.terms(reference(upper))?;
        let below = base.terms(reference(lower))?;
        terms.extend(
            below
                .into_iter()
                .map(|(unknown, factor)| (unknown, -factor)),
        );
        base.form(&mut entries, &terms, stiffness);
    }
    Ok(entries)
}

/// Resilience in mm/N that the engaged thread of bolt `index` lacks in the
/// model, from the state under the preload `preload`.
pub fn thread_added(part: &SolidPart, run: &Run, index: usize, preload: f64) -> f64 {
    if preload <= 0.0 {
        return 0.0;
    }
    let core = run.references[part.probe][1];
    let ring = run.references[2 * index][1];
    let shown = (core - ring).abs() / preload;
    (part.engaged_resilience - shown).max(0.0)
}

/// Stiffness of a spring of the cut along the axis for the resilience
/// `added` of all pairs together; the locking stiffness without one.
pub fn axial_stiffness(part: &SolidPart, added: f64) -> f64 {
    if added <= 0.0 {
        return part.lock;
    }
    1.0 / (added * part.cut.len().max(1) as f64)
}

/// Entries of the springs that lock the cut, with `axial` along the axis.
pub fn lock_entries(base: &Base, part: &SolidPart, axial: f64) -> Result<Vec<Entry>, Finding> {
    let mut entries = Vec::new();
    for pair in &part.cut {
        for axis in 0..3 {
            let stiffness = if axis == 1 { axial } else { part.lock };
            base.form(&mut entries, &relative(base, *pair, axis)?, stiffness);
        }
    }
    Ok(entries)
}

/// Forces that keep the locking springs, `axial` along the axis, free of
/// strain in the state `run`.
pub fn hold(
    base: &Base,
    part: &SolidPart,
    run: &Run,
    axial: f64,
    forces: &mut [f64],
) -> Result<(), Finding> {
    for [lower, upper] in &part.cut {
        for axis in 0..3 {
            let opening = run.moves[*upper][axis] - run.moves[*lower][axis];
            let stiffness = if axis == 1 { axial } else { part.lock };
            let force = stiffness * opening;
            base.load(forces, Dof::Node { node: *upper, axis }, force)?;
            base.load(forces, Dof::Node { node: *lower, axis }, -force)?;
        }
    }
    Ok(())
}
