// BoltJointCheck - crates/bjc-core/src/calc/single/eccentric_layout.rs
// Distances and interface values of an eccentric bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1.2.2 with Eq. (65) and (66), and
//! 5.3.2 with Figure 25 and Table 4.
//!
//! The inputs are distances from the bolt axis S, measured along the line
//! from the bolt towards the load: the load at xi_L >= 0, the edges of the
//! interface at +e_L and -e_O. The axis 0-0 of the laterally symmetric
//! deformation body lies in the middle of the interface, Eq. (66), unless
//! s_sym is given. The coordinate x of the guideline starts on 0-0 and
//! points towards the line of action of the load, so the distance a is
//! never negative; s_sym is the x of the bolt axis. The point U, where
//! opening starts, lies at the edge on the side of the load when
//! a >= s_sym and at the other edge otherwise (Table 4, cases I to III);
//! u is its x.
//!
//! A bolt circle that is concentric with round bodies gives the edges from
//! the radii that all bodies share, the breadth from the pitch, the load
//! from the middle of the wall of a round hollow adjoining structure, and
//! A_D and I_BT from the ring segment of one bolt as in example B5.

use std::f64::consts::PI;

use super::equations_eccentric::{segment_area, segment_inertia};
use crate::calc::CalcError;
use crate::eccentric::Eccentric;
use crate::fastener::Fastener;
use crate::model::{Joint, Layout as BoltLayout, ShapeKind};

/// The values of the guideline for one bolting point. Lengths in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// Eccentricity s_sym of the clamping.
    pub offset: f64,
    /// Distance a of the line of action of F_A from the axis 0-0.
    pub lever: f64,
    /// Distance u of the opening point U from the axis 0-0.
    pub edge: f64,
    /// Width c_T of the interface in the plane of the load.
    pub width: f64,
    /// Breadth b of the interface across that plane.
    pub breadth: f64,
    /// Bearing area A_D of the interface.
    pub area: f64,
    /// Second moment of area I_BT of the interface about 0-0, Eq. (65).
    pub inertia: f64,
}

impl Layout {
    /// Whether the clamping alone opens the interface at one of its edges,
    /// 5.3.2: the pressure F_V / A_D (1 + s_sym x A_D / I_BT) reaches zero
    /// at the point U or at the edge across from it.
    pub fn opened_by_clamping(&self) -> bool {
        let across = self.edge - self.width.copysign(self.edge);
        let least = (self.offset * self.edge).min(self.offset * across);
        self.inertia + least * self.area <= 0.0
    }
}

/// What the joint gives for the values that are left empty.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Found {
    /// Distance xi_L of the load from the bolt axis.
    pub load_distance: Option<f64>,
    /// Edge distances e_L towards the load and e_O on the other side.
    pub edges: Option<[f64; 2]>,
    /// Breadth b: the pitch of the bolt circle.
    pub breadth: Option<f64>,
    /// The joint places the load on the outside of the bolt circle.
    pub load_outside: Option<bool>,
    /// A_D and I_BT of the ring segment of one bolt.
    pub segment: Option<[f64; 2]>,
}

/// Bolt circle of all bolts of the type: centre, radius and count.
fn circle(joint: &Joint, kind: usize) -> Option<([f64; 2], f64, usize)> {
    let mut found = None;
    for pattern in joint
        .patterns
        .iter()
        .filter(|pattern| pattern.fastener == kind)
    {
        let BoltLayout::Circle {
            count, diameter, ..
        } = pattern.layout
        else {
            return None;
        };
        let this = ([pattern.x, pattern.z], diameter / 2.0, count);
        if found.is_some_and(|first| first != this) {
            return None;
        }
        found = Some(this);
    }
    found.filter(|(_, radius, count)| *radius > 0.0 && *count > 0)
}

fn concentric(center: [f64; 2], x: f64, z: f64) -> bool {
    (x - center[0]).hypot(z - center[1]) <= 1e-6 * (1.0 + center[0].hypot(center[1]))
}

/// Inner and outer radius of the interface: the ring that all bodies cover.
fn interface_radii(joint: &Joint, center: [f64; 2]) -> Option<[f64; 2]> {
    let mut radii = [0.0, f64::MAX];
    for body in &joint.bodies {
        let inner = match body.shape {
            ShapeKind::Rectangle => return None,
            ShapeKind::Disc => 0.0,
            ShapeKind::Ring => body.size_b / 2.0,
        };
        if !concentric(center, body.x, body.z) {
            return None;
        }
        radii = [radii[0].max(inner), radii[1].min(body.size_a / 2.0)];
    }
    (radii[0] < radii[1] && !joint.bodies.is_empty()).then_some(radii)
}

/// Radius of the line of action: the middle of the wall of a round hollow
/// structure on a body, the uppermost one first.
fn load_radius(joint: &Joint, center: [f64; 2]) -> Option<f64> {
    let round = |shape: ShapeKind| shape != ShapeKind::Rectangle;
    joint.bodies.iter().rev().find_map(|body| {
        let structure = body.adjoining.filter(|_| round(body.shape))?;
        let wall = structure.wall?;
        concentric(center, structure.x, structure.z).then(|| (structure.size_a - wall) / 2.0)
    })
}

/// The values that the joint gives for the type `kind`: on a bolt circle
/// that is concentric with round bodies.
pub fn found(joint: &Joint, kind: usize, eccentric: &Eccentric) -> Found {
    let Some((center, radius, count)) = circle(joint, kind) else {
        return Found::default();
    };
    let Some([inner, outer]) = interface_radii(joint, center) else {
        return Found::default();
    };
    let load = load_radius(joint, center);
    let outside = load.map_or(eccentric.load_outside, |load| load > radius);
    let [inward, outward] = [radius - inner, outer - radius];
    let hole = joint.fasteners[kind].hole_diameter;
    Found {
        load_distance: load.map(|load| (load - radius).abs()),
        edges: Some(if outside {
            [outward, inward]
        } else {
            [inward, outward]
        }),
        breadth: Some(2.0 * PI * radius / count as f64),
        load_outside: load.map(|_| outside),
        segment: Some(segment([inner, outer], radius, count, hole)),
    }
}

/// A_D and I_BT of the ring segment between the radii `inner` and `outer`
/// that one of `count` bolts on the radius `radius` carries, as in example
/// B5 of the guideline: A_D = pi (r_a^2 - r_i^2) / n - pi / 4 d_h^2 and
/// I_BT = t c_T^3 (r_a^2 + 4 r_a r_i + r_i^2) / (36 r_s (r_a + r_i)) with
/// the pitch t = 2 pi r_s / n.
fn segment([inner, outer]: [f64; 2], radius: f64, count: usize, hole: f64) -> [f64; 2] {
    let pitch = 2.0 * PI * radius / count as f64;
    [
        segment_area([inner, outer], count as f64, hole),
        segment_inertia(pitch, [inner, outer], radius),
    ]
}

/// The values of the guideline for the type `kind`; a value that is
/// neither given nor found in the joint is an error.
pub fn layout(joint: &Joint, kind: usize, eccentric: &Eccentric) -> Result<Layout, CalcError> {
    let fastener: &Fastener = &joint.fasteners[kind];
    let found = found(joint, kind, eccentric);
    let missing = CalcError::EccentricValue;
    let load = eccentric
        .load_distance
        .or(found.load_distance)
        .ok_or(missing)?;
    let [found_load, found_far] = found.edges.map_or([None, None], |edges| edges.map(Some));
    let edge_load = eccentric.edge_load.or(found_load).ok_or(missing)?;
    let edge_far = eccentric.edge_far.or(found_far).ok_or(missing)?;
    let breadth = eccentric.breadth.or(found.breadth).ok_or(missing)?;
    let half_hole = fastener.hole_diameter / 2.0;
    if load < 0.0 || edge_load <= half_hole || edge_far <= half_hole || breadth <= 0.0 {
        return Err(missing);
    }
    let middle = (edge_load - edge_far) / 2.0;
    let (offset, direction) = match eccentric.offset {
        Some(offset) => (offset, 1.0),
        None if load >= middle => (-middle, 1.0),
        None => (middle, -1.0),
    };
    let lever = offset + direction * load;
    let edges = [
        offset + direction * edge_load,
        offset - direction * edge_far,
    ];
    let edge = match lever >= offset {
        true => edges[0].max(edges[1]),
        false => edges[0].min(edges[1]),
    };
    let width = edge_load + edge_far;
    let hole = PI / 4.0 * fastener.hole_diameter.powi(2);
    let rectangle = [breadth * width - hole, breadth * width.powi(3) / 12.0];
    let own_edges = eccentric.edge_load.is_some() || eccentric.edge_far.is_some();
    let [area, inertia] = found.segment.filter(|_| !own_edges).unwrap_or(rectangle);
    let area = eccentric.area.unwrap_or(area);
    let inertia = eccentric.inertia.unwrap_or(inertia);
    if lever < 0.0 || area <= 0.0 || inertia <= 0.0 {
        return Err(missing);
    }
    Ok(Layout {
        offset,
        lever,
        edge,
        width,
        breadth,
        area,
        inertia,
    })
}
