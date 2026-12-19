// BoltJointCheck - crates/bjc-fem/src/extrude_adjoining.rs
// Piles the layers of an adjoining structure onto the outer face of its body.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The structure grows over its plan triangles from the outer face of the
//! body. Its level at that face takes the corner nodes of the body, and
//! the mid-side nodes follow from the shared corners, so body and
//! structure form one solid without an interface. Its layers follow the
//! rules of the body layers.

use bjc_core::adjoining::span;
use bjc_core::model::Joint;

use crate::extrude::Pile;
use crate::finding::Finding;
use crate::layers::{levels, smallest_height, TALL};
use crate::mesh::{AdjoiningMesh, ABSENT};
use crate::plan::Plan;
use crate::settings::MeshSettings;

/// Adds the structure of the body `body`, whose layers stand in the pile
/// as its last entry.
pub fn adjoin(
    pile: &mut Pile,
    joint: &Joint,
    plan: &Plan,
    body: usize,
    settings: &MeshSettings,
) -> Result<(), Finding> {
    let wrong = Finding::BodySize { body };
    let reach = span(joint, body).ok_or(wrong.clone())?;
    let triangles = plan.adjoining[body].clone();
    if triangles.is_empty() {
        return Err(wrong);
    }
    let below = reach[1] <= pile.bodies[body].levels[0] + 1e-12;
    let highest = TALL * smallest_height(plan, &triangles);
    let heights = levels(reach, &[], settings.layer, highest, settings.thin_layers);
    crate::trace::line(|| {
        let count = triangles.len();
        let layers = heights.len() - 1;
        format!(
            "adjoining {body}: {count} plan triangles, {layers} layers, highest {highest:.3} mm"
        )
    });
    let points = plan.points.len();
    let mut corners = vec![ABSENT; points * heights.len()];
    let [own, base] = if below {
        [heights.len() - 1, 0]
    } else {
        [0, pile.bodies[body].levels.len() - 1]
    };
    for triangle in &triangles {
        for point in plan.triangles[*triangle] {
            let node = pile.bodies[body].corners[base * points + point];
            if node == ABSENT {
                return Err(wrong);
            }
            corners[own * points + point] = node;
        }
    }
    for layer in 0..heights.len() - 1 {
        for triangle in &triangles {
            let mut sorted = plan.triangles[*triangle];
            sorted.sort_unstable();
            let mut at = |level: usize, point: usize| {
                let slot = &mut corners[level * points + point];
                if *slot == ABSENT {
                    let place = plan.points[point];
                    pile.nodes.push([place[0], heights[level], place[1]]);
                    *slot = (pile.nodes.len() - 1) as u32;
                }
                *slot as usize
            };
            let lower = sorted.map(|point| at(layer, point));
            let upper = sorted.map(|point| at(layer + 1, point));
            pile.prism(lower, upper);
        }
        if pile.nodes.len() > settings.node_limit {
            let nodes = pile.nodes.len();
            let limit = settings.node_limit;
            return Err(Finding::NodeLimit { nodes, limit });
        }
    }
    let nodes = pile.nodes.len();
    let elements = pile.elements.len();
    let mesh = &mut pile.bodies[body];
    mesh.nodes.end = nodes;
    mesh.elements.end = elements;
    mesh.adjoining = Some(AdjoiningMesh {
        levels: heights,
        corners,
        triangles,
        below,
    });
    Ok(())
}
