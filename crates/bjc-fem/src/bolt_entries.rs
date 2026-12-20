// BoltJointCheck - crates/bjc-fem/src/bolt_entries.rs
// Stiffness of the bolts in the two load steps.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The preload of VDI 2230 Blatt 2:2014-12, 7.2.2.2, is a relative
//! displacement of the nodes in the shank: the bolt is free only along its
//! axis while it is tightened and carries bending, shear and torsion all
//! the time. Under preload a beam therefore acts with its matrix less the
//! axial rows and columns, a solid bolt with the springs that keep its cut
//! a cross-section (see `solid_cut`). Under the working loads the beam acts
//! whole; forces keep its axial part at the preload in the state under
//! preload, while its other part goes on from what it carried there.

use fem_contact::beam::forces;
pub use fem_contact::beam::split;
use fem_contact::kernel::{transformed, Base, Entry, Run};
use fem_contact::Dof;

use crate::fem_bolts::FemBolt;
use crate::finding::Finding;
use crate::outcome::ends;

fn reference(coupling: usize, component: usize) -> Dof {
    Dof::Reference {
        coupling,
        component,
    }
}

/// Sums of unknowns at the twelve places of the beam of the bolt.
fn places(base: &Base, index: usize) -> Result<Vec<Vec<(usize, f64)>>, Finding> {
    let terms = |place: usize| base.terms(reference(2 * index + place / 6, place % 6));
    Ok((0..12).map(terms).collect::<Result<_, _>>()?)
}

/// Entries of the beams between the two reference points of every bolt.
pub fn beam_entries(base: &Base, bolts: &[FemBolt]) -> Result<Vec<Entry>, Finding> {
    let mut entries = Vec::new();
    for (index, bolt) in bolts.iter().enumerate() {
        if let Some(part) = &bolt.solid {
            entries.extend(crate::solid_cut::lock_entries(base, part, part.lock)?);
            entries.extend(crate::solid_cut::section_entries(base, part)?);
            continue;
        }
        entries.extend(transformed(&bolt.matrix, &places(base, index)?));
    }
    Ok(entries)
}

/// Entries of the bolts under preload: the beams without their axial part,
/// the solid bolts with the springs of their cut.
pub fn preload_entries(base: &Base, bolts: &[FemBolt]) -> Result<Vec<Entry>, Finding> {
    let mut entries = Vec::new();
    for (index, bolt) in bolts.iter().enumerate() {
        if let Some(part) = &bolt.solid {
            entries.extend(crate::solid_cut::section_entries(base, part)?);
            continue;
        }
        let (bent, _) = split(&bolt.matrix);
        entries.extend(transformed(&bent, &places(base, index)?));
    }
    Ok(entries)
}

/// Entries of the bolts under the working loads and the forces that keep
/// the axial part of the beams at their preload in the state `first`.
pub(crate) fn beams(
    base: &Base,
    bolts: &[FemBolt],
    first: &Run,
    forces_out: &mut [f64],
) -> Result<Vec<Entry>, Finding> {
    let mut entries = Vec::new();
    for (index, bolt) in bolts.iter().enumerate() {
        if let Some(part) = &bolt.solid {
            let added = crate::solid_cut::thread_added(part, first, index, bolt.preload);
            let axial = crate::solid_cut::axial_stiffness(part, added);
            crate::solid_cut::hold(base, part, first, axial, forces_out)?;
            entries.extend(crate::solid_cut::lock_entries(base, part, axial)?);
            entries.extend(crate::solid_cut::section_entries(base, part)?);
            continue;
        }
        let (_, axial) = split(&bolt.matrix);
        let held = forces(&axial, &ends(first, index));
        for place in 0..12 {
            let dof = reference(2 * index + place / 6, place % 6);
            base.load(forces_out, dof, held[place])?;
        }
        entries.extend(transformed(&bolt.matrix, &places(base, index)?));
    }
    Ok(entries)
}
