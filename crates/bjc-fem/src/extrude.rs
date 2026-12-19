// BoltJointCheck - crates/bjc-fem/src/extrude.rs
// Piles the plan triangles of every body into layers of ten-node tetrahedra.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;

use crate::extrude_adjoining::adjoin;
use crate::finding::Finding;
use crate::frame::Frame;
use crate::layers::{levels, smallest_height, TALL};
use crate::mesh::{BodyMesh, ABSENT};
use crate::plan::Plan;
use crate::settings::MeshSettings;

/// Nodes and elements while the bodies are piled up.
#[derive(Debug, Default)]
pub struct Pile {
    pub nodes: Vec<[f64; 3]>,
    pub elements: Vec<[usize; 10]>,
    pub mids: HashMap<(usize, usize), usize>,
    pub bodies: Vec<BodyMesh>,
}

/// Six times the volume of the tetrahedron; positive when the corners 0, 1, 2
/// run counter-clockwise seen from corner 3.
pub fn volume6(corners: [[f64; 3]; 4]) -> f64 {
    let edge = |to: usize, axis: usize| corners[to][axis] - corners[0][axis];
    let [a, b, c] = [1, 2, 3].map(|to| [edge(to, 0), edge(to, 1), edge(to, 2)]);
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

impl Pile {
    fn mid(&mut self, first: usize, second: usize) -> usize {
        let key = (first.min(second), first.max(second));
        if let Some(node) = self.mids.get(&key) {
            return *node;
        }
        let [a, b] = [self.nodes[first], self.nodes[second]];
        self.nodes.push([
            (a[0] + b[0]) / 2.0,
            (a[1] + b[1]) / 2.0,
            (a[2] + b[2]) / 2.0,
        ]);
        self.mids.insert(key, self.nodes.len() - 1);
        self.nodes.len() - 1
    }

    fn element(&mut self, mut corners: [usize; 4]) {
        if volume6(corners.map(|node| self.nodes[node])) < 0.0 {
            corners.swap(1, 2);
        }
        let [a, b, c, d] = corners;
        let pairs = [(a, b), (b, c), (c, a), (a, d), (b, d), (c, d)];
        let mids = pairs.map(|(first, second)| self.mid(first, second));
        self.elements.push([
            a, b, c, d, mids[0], mids[1], mids[2], mids[3], mids[4], mids[5],
        ]);
    }

    /// Splits the prism over a plan triangle into three tetrahedra. Every
    /// side face is cut from the lower corner with the smaller plan index to
    /// the upper corner with the larger one, so neighbours cut alike.
    pub(crate) fn prism(&mut self, lower: [usize; 3], upper: [usize; 3]) {
        self.element([lower[0], lower[1], lower[2], upper[2]]);
        self.element([lower[0], lower[1], upper[1], upper[2]]);
        self.element([lower[0], upper[0], upper[1], upper[2]]);
    }

    fn body(
        &mut self,
        plan: &Plan,
        heights: Vec<f64>,
        piles: Vec<u16>,
        members: &[usize],
        limit: usize,
    ) -> Result<(), Finding> {
        let points = plan.points.len();
        let mut corners = vec![ABSENT; points * heights.len()];
        let first_node = self.nodes.len();
        let first_element = self.elements.len();
        for layer in 0..heights.len() - 1 {
            for triangle in members
                .iter()
                .filter(|triangle| piles[**triangle] as usize > layer)
            {
                let mut sorted = plan.triangles[*triangle];
                sorted.sort_unstable();
                let mut at = |level: usize, point: usize| {
                    let slot = &mut corners[level * points + point];
                    if *slot == ABSENT {
                        let place = plan.points[point];
                        self.nodes.push([place[0], heights[level], place[1]]);
                        *slot = (self.nodes.len() - 1) as u32;
                    }
                    *slot as usize
                };
                let lower = sorted.map(|point| at(layer, point));
                let upper = sorted.map(|point| at(layer + 1, point));
                self.prism(lower, upper);
            }
            if self.nodes.len() > limit {
                let nodes = self.nodes.len();
                return Err(Finding::NodeLimit { nodes, limit });
            }
        }
        self.bodies.push(BodyMesh {
            levels: heights,
            corners,
            piles,
            nodes: first_node..self.nodes.len(),
            elements: first_element..self.elements.len(),
            adjoining: None,
        });
        Ok(())
    }
}

/// Piles up all bodies of the joint. The last body ends at the floor of a
/// counterbore inside its circle and has node levels at the depths of the
/// cones of countersinks.
pub fn extrude(
    joint: &Joint,
    frame: &Frame,
    plan: &Plan,
    settings: &MeshSettings,
) -> Result<Pile, Finding> {
    let mut pile = Pile::default();
    let spans = stack_layers(joint);
    let last = spans.len() - 1;
    for (body, span) in spans.iter().enumerate() {
        let sunk = |bolt: &&usize| frame.bolts[**bolt].counterbore.is_some() && body == last;
        let bores: Vec<usize> = frame.regions[body]
            .bolts
            .iter()
            .filter(sunk)
            .copied()
            .collect();
        let floor = |bolt: &usize| {
            span[1]
                - frame.bolts[*bolt]
                    .counterbore
                    .as_ref()
                    .map_or(0.0, |bore| bore.1)
        };
        let floors: Vec<f64> = bores.iter().map(floor).collect();
        if floors.iter().any(|floor| *floor <= span[0]) {
            return Err(Finding::BodySize { body });
        }
        let highest = TALL * smallest_height(plan, &plan.members[body]);
        let least = settings.thin_layers;
        let mut breaks = floors.clone();
        if body == last {
            breaks.extend(crate::cone::heights(joint));
        }
        let heights = levels(*span, &breaks, settings.layer, highest, least);
        crate::trace::line(|| {
            let triangles = plan.members[body].len();
            let layers = heights.len() - 1;
            format!(
                "body {body}: {triangles} plan triangles, {layers} layers, highest {highest:.3} mm"
            )
        });
        let level_of = |height: f64| {
            heights
                .iter()
                .position(|level| (level - height).abs() < 1e-9 * (span[1] - span[0]))
        };
        let mut piles = vec![0_u16; plan.triangles.len()];
        for triangle in &plan.members[body] {
            let center = plan.centroid(*triangle);
            let inside = |bolt: &&usize| {
                frame.bolts[**bolt]
                    .counterbore
                    .as_ref()
                    .is_some_and(|bore| bore.0.contains(center))
            };
            let end = bores
                .iter()
                .find(inside)
                .and_then(|bolt| level_of(floor(bolt)));
            piles[*triangle] = end.unwrap_or(heights.len() - 1) as u16;
        }
        pile.body(
            plan,
            heights,
            piles,
            &plan.members[body],
            settings.node_limit,
        )?;
        if pile.bodies[body].elements.is_empty() {
            return Err(Finding::EmptyBody { body });
        }
        if frame.regions[body].adjoining.is_some() {
            adjoin(&mut pile, joint, plan, body, settings)?;
        }
    }
    Ok(pile)
}
