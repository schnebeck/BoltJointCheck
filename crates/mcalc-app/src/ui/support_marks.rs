// MCalc - crates/mcalc-app/src/ui/support_marks.rs
// The held face of the finite element calculation as pins in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Short arrows point at the held face: around the lateral surface, or from
//! below or above at the lower or upper face. A round body gets its pins on
//! a circle, a rectangle one per side. The faces of an adjoining structure
//! get theirs in the same way about the outline of the structure; on its
//! inner surface they point outwards.

use std::f64::consts::TAU;

use eframe::egui::{Color32, Painter};
use mcalc_core::adjoining::{span, Adjoining};
use mcalc_core::fem::Face;
use mcalc_core::geometry::stack_layers;
use mcalc_core::model::{Body, Joint, ShapeKind};

use super::camera::Projection;
use super::marks;

pub const COLOR: Color32 = Color32::from_rgb(64, 200, 190);
/// Length of a pin as a share of the mark unit.
const PIN_SHARE: f64 = 0.14;
const ROUND_PINS: usize = 8;
const SIDE_PINS: usize = 4;
/// Share of the half size at which the pins stand on a lower or upper face.
const INSET: f64 = 0.6;

/// A pin: where it touches the face and the direction it points in.
pub struct Pin {
    pub tip: [f64; 3],
    pub along: [f64; 3],
}

/// Horizontal directions of the pins of a body.
fn directions(body: &Body) -> Vec<[f64; 2]> {
    let count = match body.shape {
        ShapeKind::Rectangle => SIDE_PINS,
        ShapeKind::Disc | ShapeKind::Ring => ROUND_PINS,
    };
    let angle = |index: usize| TAU * index as f64 / count as f64;
    (0..count)
        .map(|index| [angle(index).cos(), angle(index).sin()])
        .collect()
}

/// Distance of the outline from the centre of the body in a direction that
/// `directions` gives.
fn reach(body: &Body, direction: [f64; 2]) -> f64 {
    match body.shape {
        ShapeKind::Rectangle => {
            (direction[0] * body.size_a / 2.0).abs() + (direction[1] * body.size_b / 2.0).abs()
        }
        ShapeKind::Disc | ShapeKind::Ring => body.size_a / 2.0,
    }
}

/// Distance from the centre at which a pin stands on a lower or upper face:
/// on the material of a ring, inside the outline of the other shapes.
fn standing(body: &Body, direction: [f64; 2]) -> f64 {
    match body.shape {
        ShapeKind::Ring => (body.size_a + body.size_b) / 4.0,
        ShapeKind::Rectangle | ShapeKind::Disc => INSET * reach(body, direction),
    }
}

/// The outline of the structure as a body of its own: same shape family,
/// its sizes and place.
fn outline(body: &Body, part: &Adjoining) -> Body {
    let shape = match body.shape {
        ShapeKind::Rectangle => ShapeKind::Rectangle,
        ShapeKind::Disc | ShapeKind::Ring => ShapeKind::Disc,
    };
    Body {
        shape,
        size_a: part.size_a,
        size_b: part.size_b,
        x: part.x,
        z: part.z,
        adjoining: None,
        groove: None,
        ..body.clone()
    }
}

/// Pins on a face of the structure of the body `index`; nothing without one.
fn structure_pins(joint: &Joint, index: usize, face: Face) -> Vec<Pin> {
    let body = &joint.bodies[index];
    let (Some(part), Some(reach_y)) = (body.adjoining, span(joint, index)) else {
        return Vec::new();
    };
    let shape = outline(body, &part);
    let below = reach_y[1] <= stack_layers(joint)[index][0] + 1e-9;
    let wall = part.wall.unwrap_or(0.0);
    let pin = |direction: [f64; 2]| {
        let edge = reach(&shape, direction);
        let at = |distance: f64, height: f64| {
            [
                shape.x + direction[0] * distance,
                height,
                shape.z + direction[1] * distance,
            ]
        };
        let middle = (reach_y[0] + reach_y[1]) / 2.0;
        match face {
            Face::AdjoiningInner => Pin {
                tip: at(edge - wall, middle),
                along: [direction[0], 0.0, direction[1]],
            },
            Face::End => {
                let standing = match part.wall {
                    Some(wall) => edge - wall / 2.0,
                    None => INSET * edge,
                };
                let (height, up) = if below {
                    (reach_y[0], 1.0)
                } else {
                    (reach_y[1], -1.0)
                };
                Pin {
                    tip: at(standing, height),
                    along: [0.0, up, 0.0],
                }
            }
            _ => Pin {
                tip: at(edge, middle),
                along: [-direction[0], 0.0, -direction[1]],
            },
        }
    };
    directions(&shape).into_iter().map(pin).collect()
}

/// The pins of the held face; nothing while the settings name a body that
/// the joint does not have.
pub fn pins(joint: &Joint) -> Vec<Pin> {
    let held = joint.fem.support_face();
    let layers = stack_layers(joint);
    let (Some(body), Some(layer)) = (joint.bodies.get(held.body), layers.get(held.body)) else {
        return Vec::new();
    };
    if matches!(
        held.face,
        Face::End | Face::AdjoiningOuter | Face::AdjoiningInner
    ) {
        return structure_pins(joint, held.body, held.face);
    }
    let pin = |direction: [f64; 2]| {
        let at = |distance: f64, height: f64| {
            [
                body.x + direction[0] * distance,
                height,
                body.z + direction[1] * distance,
            ]
        };
        match held.face {
            Face::Outer => Pin {
                tip: at(reach(body, direction), (layer[0] + layer[1]) / 2.0),
                along: [-direction[0], 0.0, -direction[1]],
            },
            Face::Bottom => Pin {
                tip: at(standing(body, direction), layer[0]),
                along: [0.0, 1.0, 0.0],
            },
            _ => Pin {
                tip: at(standing(body, direction), layer[1]),
                along: [0.0, -1.0, 0.0],
            },
        }
    };
    directions(body).into_iter().map(pin).collect()
}

/// Draws the pins with a length of `PIN_SHARE` of the mark unit `unit`.
pub fn paint(painter: &Painter, projection: &Projection, joint: &Joint, unit: f64) {
    let length = PIN_SHARE * unit;
    for pin in pins(joint) {
        let tail = [0, 1, 2].map(|axis| pin.tip[axis] - pin.along[axis] * length);
        marks::arrow(painter, projection, tail, pin.tip, COLOR);
    }
}
