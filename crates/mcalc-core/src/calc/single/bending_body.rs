// MCalc - crates/mcalc-core/src/calc/single/bending_body.rs
// Substitutional bending body of the clamped parts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1.2.2, Eq. (59) to (64) and (67) to
//! (70), and 5.5.3, Eq. (187) and (189).
//!
//! The bending body has the shape of the deformation body of delta_P:
//! cones under the head and above the nut and a sleeve between them. Each
//! cone section from the diameter d_1 to d_2 over the length l has
//! I = 0.295 l tan(phi) d_1^3 d_2^3 / (d_2^3 - d_1^3), Eq. (69), which for
//! the whole cone is Eq. (59); the eccentric clamping adds the share
//! s_sym^2 pi / 4 d_2^2, Eq. (60) and (70). The sleeve has
//! I = b c_T^3 / 12 with b <= D_A,Gr, Eq. (61). The sections add up as
//! sum l_i / (E_i I_i), Eq. (62), (63) and (68); neighbouring layers of
//! the same modulus form one section, so a body of one material gives the
//! single cone of Eq. (59). The bending resilience beta_P of the bolt
//! stress takes the hole off the I_Bers,i of each layer of one material,
//! Eq. (64) and (189).

use std::f64::consts::PI;

use super::stack::{Layer, Solid};

/// Factor 3 pi / 32 of Eq. (69).
const CONE_FACTOR: f64 = 3.0 * PI / 32.0;

/// Bending values of the clamped parts of one bolting point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BendingBody {
    /// Substitutional moment of inertia I_Bers in mm^4, Eq. (62) and (63).
    pub inertia: f64,
    /// I_Bers less the hole, Eq. (64).
    pub inertia_net: f64,
    /// Sum of l_i / (E_i I_Bers,i) in 1/(N mm), Eq. (68).
    pub resilience: f64,
    /// Bending resilience beta_P with the hole taken off, Eq. (187), (189).
    pub resilience_net: f64,
}

/// One section of the body: length, moment of inertia, modulus and the
/// number of its layer of one material.
struct Section {
    length: f64,
    inertia: f64,
    modulus: f64,
    layer: usize,
}

/// Layers with neighbours of the same modulus joined.
fn joined(layers: &[Layer]) -> Vec<Layer> {
    let mut found: Vec<Layer> = Vec::new();
    for layer in layers {
        match found.last_mut() {
            Some(last) if last.modulus == layer.modulus => last.thickness += layer.thickness,
            _ => found.push(*layer),
        }
    }
    found
}

/// Cone section between the diameters `ends`, Eq. (69) and (70).
fn cone(solid: &Solid, length: f64, ends: [f64; 2], offset: f64) -> f64 {
    let [small, large] = ends;
    let cubes = small.powi(3) * large.powi(3) / (large.powi(3) - small.powi(3));
    CONE_FACTOR * length * solid.tangent * cubes + offset * offset * PI / 4.0 * large * large
}

/// The sections of the body for the layers from the head downwards.
fn sections(solid: &Solid, layers: &[Layer], offset: f64, sleeve: f64) -> Vec<Section> {
    let clamp_length: f64 = layers.iter().map(|layer| layer.thickness).sum();
    let upper = solid.cone_height(clamp_length);
    let lower = match solid.coefficient > 1.0 {
        true => clamp_length,
        false => clamp_length - upper,
    };
    let grown = |height: f64| solid.bearing + 2.0 * height * solid.tangent;
    let mut found = Vec::new();
    let mut from = 0.0;
    for (index, layer) in joined(layers).into_iter().enumerate() {
        let to = from + layer.thickness;
        let modulus = layer.modulus;
        let cut = |low: f64, high: f64| [from.max(low), to.min(high)];
        let [top, bottom] = cut(0.0, upper);
        if bottom > top {
            let inertia = cone(solid, bottom - top, [grown(top), grown(bottom)], offset);
            found.push(Section {
                length: bottom - top,
                inertia,
                modulus,
                layer: index,
            });
        }
        let [top, bottom] = cut(upper, lower);
        if bottom > top {
            found.push(Section {
                length: bottom - top,
                inertia: sleeve,
                modulus,
                layer: index,
            });
        }
        let [top, bottom] = cut(lower, clamp_length);
        if bottom > top {
            let ends = [grown(clamp_length - bottom), grown(clamp_length - top)];
            let inertia = cone(solid, bottom - top, ends, offset);
            found.push(Section {
                length: bottom - top,
                inertia,
                modulus,
                layer: index,
            });
        }
        from = to;
    }
    found
}

/// beta_P of Eq. (189): each layer of one material i with its own
/// I_Bers,i = l_i / sum(l / I) less the hole; one material gives Eq. (187).
fn net_resilience(found: &[Section], hole: f64) -> f64 {
    let count = found.last().map_or(0, |section| section.layer + 1);
    let mut sum = 0.0;
    for layer in 0..count {
        let parts = found.iter().filter(|section| section.layer == layer);
        let mut length = 0.0;
        let mut geometric = 0.0;
        let mut modulus = 0.0;
        for section in parts {
            length += section.length;
            geometric += section.length / section.inertia;
            modulus = section.modulus;
        }
        if length > 0.0 {
            sum += length / (modulus * (length / geometric - hole));
        }
    }
    sum
}

/// Bending body of the layers for the eccentricity `offset` (s_sym), the
/// interface of breadth `breadth` and width `width`, and the limiting
/// diameter `limit` (D_A,Gr).
pub fn bending_body(
    solid: &Solid,
    layers: &[Layer],
    offset: f64,
    [breadth, width]: [f64; 2],
    limit: f64,
) -> BendingBody {
    let sleeve = breadth.min(limit) * width.powi(3) / 12.0;
    let hole = PI / 64.0 * solid.hole.powi(4);
    let found = sections(solid, layers, offset, sleeve);
    let length: f64 = found.iter().map(|section| section.length).sum();
    let geometric: f64 = found
        .iter()
        .map(|section| section.length / section.inertia)
        .sum();
    let resilience = found
        .iter()
        .map(|section| section.length / (section.modulus * section.inertia))
        .sum();
    let inertia = length / geometric;
    BendingBody {
        inertia,
        inertia_net: inertia - hole,
        resilience,
        resilience_net: net_resilience(&found, hole),
    }
}
