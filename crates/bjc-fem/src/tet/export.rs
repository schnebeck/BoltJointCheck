// BoltJointCheck - crates/bjc-fem/src/tet/export.rs
// Second order tetrahedra of the volume mesh, tagged by body, in the form
// the kernel reads meshes from files.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use crate::msh::MshMesh;
use crate::tet::volume::{body_of, Volume};

/// Corner pairs of the mid-side nodes 4 to 9 in the order of a mesh file.
const FILE_EDGES: [(usize, usize); 6] = [(0, 1), (1, 2), (0, 2), (0, 3), (2, 3), (1, 3)];

/// Tag of a point; tags start at one.
fn tag(point: usize) -> usize {
    point + 1
}

/// The volume as tagged ten-node tetrahedra. A structure takes the tag of
/// its body, so both share the nodes of their common face; two bodies keep
/// their own tags and the reader pairs the nodes they share. Mid-side nodes
/// lie in the middle of their edge.
pub fn to_msh(volume: &Volume) -> MshMesh {
    let mut msh = MshMesh::default();
    for (point, place) in volume.mesh.points.iter().enumerate() {
        msh.nodes.insert(tag(point), *place);
    }
    let mut next = volume.mesh.points.len() + 1;
    let mut mids: HashMap<(usize, usize), usize> = HashMap::new();
    for block in &volume.mesh.blocks {
        let body = volume.parts.get(block.part).copied().map_or(0, body_of);
        for tet in &block.tets {
            let mut nodes = [0usize; 10];
            for slot in 0..4 {
                nodes[slot] = tag(tet[slot]);
            }
            for (slot, (a, b)) in FILE_EDGES.iter().enumerate() {
                let [first, second] = [tet[*a], tet[*b]];
                let key = (first.min(second), first.max(second));
                let mid = *mids.entry(key).or_insert_with(|| {
                    let [p, q] = [volume.mesh.points[first], volume.mesh.points[second]];
                    let place = [0, 1, 2].map(|axis| 0.5 * (p[axis] + q[axis]));
                    msh.nodes.insert(next, place);
                    next += 1;
                    next - 1
                });
                nodes[4 + slot] = mid;
            }
            msh.tetrahedra.push((body + 1, nodes));
        }
    }
    msh
}
