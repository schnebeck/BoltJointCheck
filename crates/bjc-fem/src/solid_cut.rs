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

/// Entries of the springs that lock the cut.
pub fn lock_entries(base: &Base, part: &SolidPart) -> Result<Vec<Entry>, Finding> {
    let mut entries = Vec::new();
    for pair in &part.cut {
        for axis in 0..3 {
            base.form(&mut entries, &relative(base, *pair, axis)?, part.lock);
        }
    }
    Ok(entries)
}

/// Forces that keep the locking springs free of strain in the state `run`.
pub fn hold(base: &Base, part: &SolidPart, run: &Run, forces: &mut [f64]) -> Result<(), Finding> {
    for [lower, upper] in &part.cut {
        for axis in 0..3 {
            let opening = run.moves[*upper][axis] - run.moves[*lower][axis];
            let force = part.lock * opening;
            base.load(forces, Dof::Node { node: *upper, axis }, force)?;
            base.load(forces, Dof::Node { node: *lower, axis }, -force)?;
        }
    }
    Ok(())
}
