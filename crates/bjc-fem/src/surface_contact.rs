// BoltJointCheck - crates/bjc-fem/src/surface_contact.rs
// State of the interfaces at the points of the mesh surface, for display.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pairs of an interface join a node of the body below to a node of
//! the body above, at the corners and at the mid-side nodes of the faces.
//! A pair slides where the round marked it so or where its shear exceeds
//! the friction times the pressure, as in the interface results. The
//! surface shows corners only; the mid-side nodes of quadratic elements
//! carry most of the pressure, so a corner takes the mean over itself and
//! the mid-side nodes of the surface edges that meet in it, an open pair
//! counting with zero. It is open where none of them is closed, and it
//! slides where more of the closed ones slide than stick. Pairs of the
//! bearings, washers and countersunk heads are left out.

use std::collections::HashMap;

use fem_contact::element::EDGES;
use fem_contact::{Model, Pair};

use crate::steps::Steps;
use crate::surface::Contact;

/// State of one node: open, or closed with its pressure and whether it
/// slides.
type State = Option<(f64, bool)>;

/// The nodes whose pairs give the state of every point: the point itself
/// and the mid-side nodes of its surface edges.
pub(crate) fn samples(
    model: &Model,
    triangles: &[([usize; 3], usize)],
    point_of: &HashMap<usize, u32>,
) -> Vec<Vec<usize>> {
    let mut found: Vec<Vec<usize>> = vec![Vec::new(); point_of.len()];
    for (node, point) in point_of {
        found[*point as usize].push(*node);
    }
    for (triangle, element) in triangles {
        let nodes = model.elements[*element];
        let local = |node: usize| nodes[..4].iter().position(|corner| *corner == node);
        for side in 0..3 {
            let ends = [triangle[side], triangle[(side + 1) % 3]];
            let (Some(first), Some(second)) = (local(ends[0]), local(ends[1])) else {
                continue;
            };
            let edge = EDGES
                .iter()
                .position(|pair| *pair == (first, second) || *pair == (second, first));
            let Some(edge) = edge else {
                continue;
            };
            for end in ends {
                found[point_of[&end] as usize].push(nodes[4 + edge]);
            }
        }
    }
    for list in &mut found {
        list.sort_unstable();
        list.dedup();
    }
    found
}

fn combine(states: &[State]) -> Contact {
    if states.is_empty() {
        return Contact::None;
    }
    let closed: Vec<(f64, bool)> = states.iter().flatten().copied().collect();
    if closed.is_empty() {
        return Contact::Open;
    }
    let pressure =
        (closed.iter().map(|(value, _)| value).sum::<f64>() / states.len() as f64) as f32;
    let sliding = closed.iter().filter(|(_, slides)| *slides).count();
    if 2 * sliding > closed.len() {
        Contact::Sliding(pressure)
    } else {
        Contact::Sticking(pressure)
    }
}

/// State of every point in both steps from the nodes in `samples`.
pub(crate) fn contacts(
    (pairs, interfaces): (&[Pair], usize),
    steps: &Steps,
    samples: &[Vec<usize>],
) -> [Vec<Contact>; 2] {
    std::array::from_fn(|step| {
        let settled = &steps.settled[step];
        let closed = &steps.closed[step];
        let mut states: HashMap<usize, State> = HashMap::new();
        for (index, pair) in pairs.iter().enumerate() {
            if pair.group >= interfaces || pair.blend.is_some() {
                continue;
            }
            let state = closed.get(index).copied().unwrap_or(false).then(|| {
                let [pressure, along, across] = settled.stresses[index];
                let slips = settled.slips.get(index).copied().unwrap_or(false);
                (
                    pressure,
                    slips || along.hypot(across) > pair.friction * pressure,
                )
            });
            states.insert(pair.lower, state);
            states.insert(pair.upper, state);
        }
        let point = |nodes: &Vec<usize>| {
            let found: Vec<State> = nodes
                .iter()
                .filter_map(|node| states.get(node).copied())
                .collect();
            combine(&found)
        };
        samples.iter().map(point).collect()
    })
}
