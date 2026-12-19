// BoltJointCheck - crates/bjc-app/src/ui/mesh_colors.rs
// Colours of the points of the finite element mesh in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Displacement, stress and interface pressure run along one colour ramp
//! from zero to the top of the scale. The top is the value that 98 % of
//! the area of the parts of the chosen basis does not exceed: the peaks at
//! edges, under the bearings and at the preload section of solid bolts
//! would otherwise leave the rest of the model in the colour of zero. A
//! basis without a part on view gives way to all parts shown. Every point stands for a third of the
//! triangles around it, so the fine mesh at the bolts does not outweigh
//! the coarse one away from them. Points above the top take its colour. The pressure and the state of the interfaces colour only the
//! points of interface pairs; an open pair is grey. Hidden bolts and
//! washers count neither for the top of the scale nor for the largest
//! value.

use bjc_fem::surface::{Contact, Part, Surface};
use eframe::egui::Color32;

use super::bolt_marks::ramp;
use super::mesh_view::{Coloring, MeshShown, ScaleBasis};

/// Share of the area at or below the top of a clipped scale.
pub const CLIP_SHARE: f64 = 0.98;
pub const OPEN: Color32 = Color32::from_rgb(150, 150, 150);
pub const STICKING: Color32 = Color32::from_rgb(70, 150, 90);
pub const SLIDING: Color32 = Color32::from_rgb(230, 160, 40);

/// What the colours of the points mean.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scale {
    /// Colours of the parts.
    Parts,
    /// A ramp from `span[0]` to `span[1]`; `largest` is the largest value,
    /// above the top where the scale is clipped; `basis` the parts that
    /// set the top.
    Ramp {
        span: [f64; 2],
        largest: f64,
        basis: ScaleBasis,
    },
    /// Sticking, sliding and open interface pairs.
    States,
}

fn length(vector: [f32; 3]) -> f64 {
    vector
        .iter()
        .map(|value| f64::from(*value).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn pressure(contact: Contact) -> Option<f64> {
    match contact {
        Contact::Sticking(value) | Contact::Sliding(value) => Some(f64::from(value)),
        _ => None,
    }
}

/// Whether a triangle of `part` is drawn; `bolts` shows the bolts and
/// washers.
pub fn shows(part: Part, bolts: bool) -> bool {
    bolts || matches!(part, Part::Body(_))
}

/// Area of every point: a third of each triangle around it among those
/// that `counted` accepts by their index.
fn point_areas(surface: &Surface, counted: impl Fn(usize) -> bool) -> Vec<f64> {
    let mut areas = vec![0.0; surface.points.len()];
    for (_, triangle) in surface
        .triangles
        .iter()
        .enumerate()
        .filter(|(index, _)| counted(*index))
    {
        let [a, b, c] = triangle.map(|point| surface.points[point as usize].map(f64::from));
        let (u, v) = (
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        );
        let normal = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let area = normal.iter().map(|part| part * part).sum::<f64>().sqrt() / 2.0;
        for point in triangle {
            areas[*point as usize] += area / 3.0;
        }
    }
    areas
}

/// The value below which the share `share` of the area lies.
fn quantile(values: &[f64], areas: &[f64], share: f64) -> f64 {
    let mut sorted: Vec<(f64, f64)> = values
        .iter()
        .zip(areas)
        .filter(|(value, area)| value.is_finite() && **area > 0.0)
        .map(|(value, area)| (*value, *area))
        .collect();
    sorted.sort_by(|left, right| left.0.total_cmp(&right.0));
    let total: f64 = sorted.iter().map(|(_, area)| area).sum();
    let mut below = 0.0;
    for (value, area) in &sorted {
        below += area;
        if below >= share * total {
            return *value;
        }
    }
    sorted.last().map_or(0.0, |(value, _)| *value)
}

/// Whether the colouring shows the interfaces only.
pub fn interfaces_only(coloring: Coloring) -> bool {
    matches!(coloring, Coloring::Pressure | Coloring::Contact)
}

/// Colour of every point with the meaning of the colours; none for the
/// colouring by part.
pub fn point_colors(
    surface: &Surface,
    shown: MeshShown,
    bolts: bool,
) -> (Option<Vec<Color32>>, Scale) {
    let step = shown.results();
    let contacts = &surface.contacts[step];
    let values: Vec<f64> = match shown.coloring {
        Coloring::Parts => return (None, Scale::Parts),
        Coloring::Contact => {
            let color = |contact: &Contact| match contact {
                Contact::Sticking(_) => STICKING,
                Contact::Sliding(_) => SLIDING,
                _ => OPEN,
            };
            return (Some(contacts.iter().map(color).collect()), Scale::States);
        }
        Coloring::Displacement => shown.moves(surface).iter().map(|m| length(*m)).collect(),
        Coloring::Stress => surface.stresses[step]
            .iter()
            .map(|s| f64::from(*s))
            .collect(),
        Coloring::Pressure => contacts
            .iter()
            .map(|contact| pressure(*contact).unwrap_or(f64::NAN))
            .collect(),
    };
    let visible = |index: usize| shows(surface.parts[index], bolts);
    let seen = point_areas(surface, visible);
    let largest = values
        .iter()
        .zip(&seen)
        .filter(|(value, area)| value.is_finite() && **area > 0.0)
        .fold(0.0, |most, (value, _)| f64::max(most, *value));
    let of_basis = |index: usize| visible(index) && shown.basis.counts(surface.parts[index]);
    let basis = if (0..surface.triangles.len()).any(of_basis) {
        shown.basis
    } else {
        ScaleBasis::All
    };
    let inside = |index: usize| {
        let all = shown.coloring != Coloring::Pressure;
        let triangle = surface.triangles[index];
        visible(index)
            && basis.counts(surface.parts[index])
            && (all
                || triangle
                    .iter()
                    .all(|point| contacts[*point as usize] != Contact::None))
    };
    let top = quantile(&values, &point_areas(surface, inside), CLIP_SHARE);
    let color = |value: &f64| {
        if value.is_finite() {
            ramp(value / top.max(1e-30))
        } else {
            OPEN
        }
    };
    let span = [0.0, top];
    let colors = values.iter().map(color).collect();
    (
        Some(colors),
        Scale::Ramp {
            span,
            largest,
            basis,
        },
    )
}
