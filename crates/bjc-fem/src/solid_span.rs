// BoltJointCheck - crates/bjc-fem/src/solid_span.rs
// Solid bolts with the stress diameter in the free thread.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The solid bolts are meshed once more with d_S in the free thread. The
//! template keeps its plan and its levels, so only the nodes of the ring
//! of the free thread move; elements and node numbers stay. The change of
//! the element stiffness of the bolts is the stiffness with the moved
//! nodes less the one of the main run, both assembled on the numbering of
//! the model; it lies on the places of the matrix the model already has.

use std::ops::Range;

use bjc_core::fem_solid::ThreadDiameter;
use fem_contact::kernel::assemble;
use fem_contact::kernel::{Base, Entry};
use fem_contact::Model;

use crate::finding::Finding;
use crate::solid_bolts::append;
use crate::thread_span::Span;

/// Stiffness entries of the elements `range` with the node positions `nodes`.
fn entries(
    model: &Model,
    nodes: &[[f64; 3]],
    range: Range<usize>,
    base: &Base,
    limit: usize,
) -> Result<Vec<Entry>, Finding> {
    let part = Model {
        nodes: nodes.to_vec(),
        elements: model.elements[range.clone()].to_vec(),
        materials: model.materials.clone(),
        element_material: model.element_material[range].to_vec(),
        couplings: model.couplings.clone(),
        frames: model.frames.clone(),
        ..Model::default()
    };
    Ok(assemble(&part, &base.numbering, limit)?.entries)
}

/// The change of the stiffness entries and the node positions of the model.
pub type Variant = (Vec<Entry>, Vec<[f64; 3]>);

/// The change of the stiffness entries and the node positions of the
/// model with d_S in the free thread of the solid bolts; none where the
/// template changes its elements.
pub fn solid_variant(span: &Span) -> Result<Option<Variant>, Finding> {
    let mesh = span.mesh;
    let parts = span
        .stage
        .bolts
        .iter()
        .filter_map(|bolt| bolt.solid.as_ref());
    let Some(first) = parts.clone().map(|part| part.nodes.start).min() else {
        return Ok(None);
    };
    let start = parts.map(|part| part.elements.start).min().unwrap_or(0);
    let mut joint = span.stage.joint.clone();
    joint.fem.solid.thread = ThreadDiameter::Stress;
    let mut plain = mesh.clone();
    plain.nodes.truncate(first);
    plain.elements.truncate(start);
    append(&joint, &mut plain)?;
    let same = plain.nodes.len() == mesh.nodes.len() && plain.elements == mesh.elements;
    if !same {
        crate::trace::line(|| "thread span: the template changes its elements".to_string());
        return Ok(None);
    }
    let range = start..mesh.elements.len();
    let base = span.contact.base;
    let limit = span.contact.limits.entries;
    let before = entries(span.model, &mesh.nodes, range.clone(), base, limit)?;
    let after = entries(span.model, &plain.nodes, range, base, limit)?;
    let mut change: Vec<Entry> = after;
    change.extend(
        before
            .into_iter()
            .map(|(column, row, value)| (column, row, -value)),
    );
    change.sort_unstable_by_key(|entry| (entry.0, entry.1));
    let mut merged: Vec<Entry> = Vec::with_capacity(change.len());
    for entry in change {
        match merged.last_mut() {
            Some(last) if (last.0, last.1) == (entry.0, entry.1) => last.2 += entry.2,
            _ => merged.push(entry),
        }
    }
    Ok(Some((merged, plain.nodes)))
}
