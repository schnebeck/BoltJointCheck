// BoltJointCheck - crates/bjc-core/src/calc/single/equations_eccentric.rs
// The equations of VDI 2230 Blatt 1 for eccentric clamping and loading, one function each.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1.2.2, 5.3.1.2, 5.5.3 and example
//! B5. As in calc::single::equations every function takes plain numbers.

use std::f64::consts::PI;

/// Area A_D = pi (r_a^2 - r_i^2) / n - pi / 4 d_h^2 of the ring segment
/// between the radii `inner` and `outer` that one of `count` bolts carries,
/// example B5.
pub fn segment_area([inner, outer]: [f64; 2], count: f64, hole: f64) -> f64 {
    PI / count * (outer * outer - inner * inner) - PI / 4.0 * hole * hole
}

/// Moment of inertia I_BT = t c_T^3 (r_a^2 + 4 r_a r_i + r_i^2) / (36 r_s
/// (r_a + r_i)) of the ring segment with the pitch t on the radius r_s,
/// example B5.
pub fn segment_inertia(pitch: f64, [inner, outer]: [f64; 2], radius: f64) -> f64 {
    let width = outer - inner;
    let sum = outer * outer + 4.0 * outer * inner + inner * inner;
    pitch * width.powi(3) * sum / (36.0 * radius * (outer + inner))
}

/// Clamp load F_KA per newton of F_A that prevents opening, (R2/3) with
/// M_B = 0: (a - s_sym) u A_D / (I_BT + s_sym u A_D).
pub fn opening_per_force([offset, lever]: [f64; 2], edge: f64, area: f64, inertia: f64) -> f64 {
    (lever - offset) * edge * area / (inertia + offset * edge * area)
}

/// Clamp load F_KA per N mm of the working moment M_B that prevents
/// opening, second term of (R2/3): u A_D / (I_BT + s_sym u A_D).
pub fn opening_per_moment(offset: f64, edge: f64, area: f64, inertia: f64) -> f64 {
    edge * area / (inertia + offset * edge * area)
}

/// Additional bolt load per N mm of the working moment M_B with n = 1,
/// Phi*_m / s_sym of Eq. (96) with Phi*_m of Eq. (98): s_sym l_K /
/// (E_P I_Bers) / (delta_S + delta*_P). `bending` is l_K / (E_P I_Bers),
/// `resiliences` are delta_S and delta*_P = delta_P + s_sym^2 `bending`.
/// The form needs no division by s_sym.
pub fn moment_load_per_moment(offset: f64, bending: f64, resiliences: [f64; 2]) -> f64 {
    offset * bending / (resiliences[0] + resiliences[1])
}

/// Substitutional moment of inertia of a cone section from the diameter
/// `small` to `large` over the length `length`, Eq. (69), with the share
/// s_sym^2 pi / 4 D^2 of eccentric clamping, Eq. (70); a whole cone with
/// l tan phi = (D_A - d_W) / 2 gives Eq. (59) and (60).
pub fn cone_inertia(length: f64, tangent: f64, [small, large]: [f64; 2], offset: f64) -> f64 {
    let cubes = small.powi(3) * large.powi(3) / (large.powi(3) - small.powi(3));
    3.0 * PI / 32.0 * length * tangent * cubes + offset * offset * PI / 4.0 * large * large
}

/// Moment of inertia b c_T^3 / 12 of the substitutional sleeve, Eq. (61).
pub fn sleeve_inertia(breadth: f64, width: f64) -> f64 {
    breadth * width.powi(3) / 12.0
}

/// Resilience delta*_P = delta_P + s_sym^2 l_K / (E_P I_Bers) under
/// eccentric clamping, Eq. (67); with a s_sym in place of s_sym^2 the
/// resilience delta**_P under eccentric loading, Eq. (71). `bending` is
/// l_K / (E_P I_Bers), or the sum of Eq. (68) and (72).
pub fn eccentric_resilience(parts: f64, distances: [f64; 2], bending: f64) -> f64 {
    parts + distances[0] * distances[1] * bending
}

/// Substitutional moment of inertia I_Bers = l / sum(l_i / I_i) of
/// sections in series, Eq. (62) and (63); each entry is [l_i, I_i].
pub fn series_inertia(sections: &[[f64; 2]]) -> f64 {
    let length: f64 = sections.iter().map(|[length, _]| length).sum();
    let geometric: f64 = sections
        .iter()
        .map(|[length, inertia]| length / inertia)
        .sum();
    length / geometric
}

/// Additional stress sigma_SAb per newton of F_A, Eq. (188):
/// Phi / A_S (1 + (1 / Phi - s_sym / a) l_K / l_ers E_S / E_P pi a d_S^3 /
/// (8 I_Bers)). With beta_P = l_K / (E_P I_Bers) and beta_S = l_ers /
/// (E_S I_3) it reads Phi / A_S + |a - Phi s_sym| (beta_P / beta_S) pi d_S^3
/// / (8 A_S I_3), which needs no division by a or Phi; `ratio` is beta_P /
/// beta_S. The bending share counts with its amount.
pub fn bending_stress_per_force(
    factor: f64,
    [offset, lever]: [f64; 2],
    ratio: f64,
    [stress_diameter, stress_area]: [f64; 2],
    core_inertia: f64,
) -> f64 {
    let arm = (lever - factor * offset).abs();
    let bending = PI * stress_diameter.powi(3) / (8.0 * stress_area * core_inertia);
    factor / stress_area + arm * ratio * bending
}
