// BoltJointCheck - crates/bjc-core/src/calc/single/equations.rs
// The equations of VDI 2230 Blatt 1 that the single bolt verification uses, one function each.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11. Every function takes plain numbers, so
//! the verification and the tests against the examples of Annex B use the
//! same formula: a test feeds in the values the guideline prints and
//! compares with the result it prints. Lengths in mm, forces in N,
//! stresses in N/mm^2, resiliences in mm/N.

use std::f64::consts::PI;

/// Friction term of a thread with a flank angle of 60 degrees, Eq. (124).
pub const FLANK_FRICTION: f64 = 1.155;

/// Resilience l / (E A) of a cylindrical piece, Eq. (19) to (31); with the
/// second moment of area I in place of A its bending resilience, Eq. (33).
pub fn bar_resilience(length: f64, modulus: f64, area: f64) -> f64 {
    length / (modulus * area)
}

/// Tangent of the cone angle of a through-bolt joint, Eq. (43), from
/// beta_L = l_K / d_W and y = D'_A / d_W.
pub fn cone_tangent_through(length_ratio: f64, diameter_ratio: f64) -> f64 {
    0.362 + 0.032 * (length_ratio / 2.0).ln() + 0.153 * diameter_ratio.ln()
}

/// Tangent of the cone angle of a tapped thread joint, Eq. (44).
pub fn cone_tangent_tapped(length_ratio: f64, diameter_ratio: f64) -> f64 {
    0.348 + 0.013 * length_ratio.ln() + 0.193 * diameter_ratio.ln()
}

/// Limiting outside diameter D_A,Gr = d_W + w l_K tan phi, Eq. (39).
pub fn limit_diameter(bearing: f64, coefficient: f64, clamp_length: f64, tangent: f64) -> f64 {
    bearing + coefficient * clamp_length * tangent
}

/// Resilience of a cone section of the length `length` that starts with
/// the diameter `start`, Eq. (46); two such sections of l_K / 2 give Eq. (40).
pub fn cone_resilience(start: f64, length: f64, hole: f64, tangent: f64, modulus: f64) -> f64 {
    let end = start + 2.0 * length * tangent;
    let ratio = (start + hole) * (end - hole) / ((start - hole) * (end + hole));
    ratio.ln() / (modulus * hole * PI * tangent)
}

/// Resilience of a sleeve section, Eq. (49).
pub fn sleeve_resilience(length: f64, outer: f64, hole: f64, modulus: f64) -> f64 {
    4.0 * length / (modulus * PI * (outer * outer - hole * hole))
}

/// Supplement delta_PZu = (w - 1) delta_M of a tapped thread joint, Eq. (81).
pub fn tapped_supplement(coefficient: f64, nut_resilience: f64) -> f64 {
    (coefficient - 1.0) * nut_resilience
}

/// Load factor Phi = (delta_loading + delta_PZu) / (delta_S +
/// delta_clamping): concentric with delta_P in both places, Eq. (80) and
/// (82); eccentric with delta**_P and delta*_P, Eq. (91) and (92).
pub fn load_factor(loading: f64, supplement: f64, bolt: f64, clamping: f64) -> f64 {
    (loading + supplement) / (bolt + clamping)
}

/// Loss of preload by embedding F_Z = f_Z / (delta_S + delta_P), (R4/1).
pub fn embedding_loss(embedding: f64, bolt: f64, parts: f64) -> f64 {
    embedding / (bolt + parts)
}

/// Minimum assembly preload F_Mmin = F_Kerf + (1 - Phi) F_A + F_Z +
/// Delta F'_Vth, (R5/1).
pub fn min_assembly_preload(required: f64, relieved: f64, embedding: f64, thermal: f64) -> f64 {
    required + relieved + embedding + thermal
}

/// Thread term P / (pi d_2) + 1.155 mu_Gmin of Eq. (124) and (R7/2).
pub fn thread_term(pitch: f64, pitch_diameter: f64, friction: f64) -> f64 {
    pitch / (PI * pitch_diameter) + FLANK_FRICTION * friction
}

/// Permitted assembly preload F_Mzul = A_0 nu R_p0.2 / sqrt(1 + 3 (3/2 d_2
/// / d_0 (P / (pi d_2) + 1.155 mu_Gmin))^2), (R7/2).
pub fn permitted_preload(
    area: f64,
    diameter: f64,
    utilization: f64,
    proof_stress: f64,
    pitch_diameter: f64,
    term: f64,
) -> f64 {
    let stress_ratio = 1.5 * pitch_diameter / diameter * term;
    area * utilization * proof_stress / (1.0 + 3.0 * stress_ratio * stress_ratio).sqrt()
}

/// Thread moment M_G = F_M d_2 / 2 (P / (pi d_2) + 1.155 mu_Gmin), Eq. (124)
/// and (R8/3).
pub fn thread_moment(preload: f64, pitch_diameter: f64, term: f64) -> f64 {
    preload * pitch_diameter / 2.0 * term
}

/// Polar section modulus W_P = pi / 16 d^3.
pub fn polar_modulus(diameter: f64) -> f64 {
    PI / 16.0 * diameter.powi(3)
}

/// Comparative stress sigma_red,B = sqrt(sigma_z^2 + 3 (k_tau tau)^2), (R8/4).
pub fn comparative_stress(tension: f64, torsion: f64, torsion_share: f64) -> f64 {
    (tension * tension + 3.0 * (torsion_share * torsion).powi(2)).sqrt()
}

/// Plastic polar section modulus W_Ppl = pi/12 (d_0^3 - d_b^3) of the
/// smallest cross-section with the bore d_b of a hollow bolt, Eq. (162)
/// and examples B3 and B4.
pub fn plastic_polar_modulus(diameter: f64, bore: f64) -> f64 {
    PI / 12.0 * (diameter.powi(3) - bore.powi(3))
}

/// Polar section modulus W_P = pi/16 (d^4 - d_b^4) / d of a tube.
pub fn hollow_polar_modulus(diameter: f64, bore: f64) -> f64 {
    PI / 16.0 * (diameter.powi(4) - bore.powi(4)) / diameter
}

/// Diameter that takes the place of d_0 in (R7/2) for a tube: (R7/2)
/// counts with W_Ppl / A_0 = d_0 / 6, and the tube has
/// (d_0^3 - d_b^3) / (d_0^2 - d_b^2) / 6, example B3.
pub fn plastic_diameter(diameter: f64, bore: f64) -> f64 {
    (diameter.powi(3) - bore.powi(3)) / (diameter.powi(2) - bore.powi(2))
}

/// Preload F_V1 after the first loading of a bolt tightened beyond the
/// yield point, Eq. (163): the force at which the hardened bolt yields
/// under tension and the share `torsion_share` of the torsion `torsion`,
/// less the additional load, the embedding and a thermal gain
/// `thermal_gain` < 0 of the preload.
pub fn preload_after_yield(
    area: f64,
    yield_stress: f64,
    torsion: f64,
    torsion_share: f64,
    [additional, embedding, thermal_gain]: [f64; 3],
) -> f64 {
    let tension = (yield_stress.powi(2) - 3.0 * (torsion_share * torsion).powi(2)).sqrt();
    area * tension - additional + thermal_gain - embedding
}

/// Fatigue limit sigma_ASV = 0.85 (150 / d + 45) of bolts rolled before
/// heat treatment, (R9/5-1).
pub fn fatigue_limit_rolled_before(diameter: f64) -> f64 {
    0.85 * (150.0 / diameter + 45.0)
}

/// Fatigue limit sigma_ASG = (2 - F_Sm / F_0,2min) sigma_ASV of bolts
/// rolled after heat treatment, Eq. (171) and (R9/5-2).
pub fn fatigue_limit_rolled_after(rolled_before: f64, mean_ratio: f64) -> f64 {
    (2.0 - mean_ratio) * rolled_before
}

/// Fatigue strength of finite life sigma_AZS = sigma_AS (N_D / N_Z)^k,
/// Eq. (173) and (174).
pub fn finite_life(limit: f64, cycle_ratio: f64, exponent: f64) -> f64 {
    limit * cycle_ratio.powf(exponent)
}

/// Tangent of half the flank angle of the thread, tan 30 degrees.
const FLANK_TANGENT: f64 = 0.577_350_269_189_625_8;

/// Term P / 2 + (a - b) tan 30 degrees of the shear areas, Eq. (197) and (198).
pub fn thread_overlap(pitch: f64, outer: f64, inner: f64) -> f64 {
    pitch / 2.0 + (outer - inner) * FLANK_TANGENT
}

/// Strength ratio R_S of internal and bolt thread, Eq. (199), with the
/// nominal diameter d, the pitch diameter d_2 = D_2, the minor diameter D_1
/// of the internal thread and the tensile strengths R_m of both.
pub fn strength_ratio(
    diameter: f64,
    pitch_diameter: f64,
    internal_minor: f64,
    pitch: f64,
    internal_strength: f64,
    bolt_strength: f64,
) -> f64 {
    let outer = diameter * thread_overlap(pitch, diameter, pitch_diameter);
    let inner = internal_minor * thread_overlap(pitch, pitch_diameter, internal_minor);
    outer / inner * internal_strength / bolt_strength
}

/// Tightening torque M_A = F_M (0.16 P + 0.58 d_2 mu_G + D_Km / 2 mu_K),
/// (R13/1); `head_factor` raises mu_K on a cone seat.
pub fn tightening_torque(
    preload: f64,
    pitch: f64,
    pitch_diameter: f64,
    thread_friction: f64,
    friction_diameter: f64,
    head_friction: f64,
) -> f64 {
    let thread_share = 0.16 * pitch + 0.58 * pitch_diameter * thread_friction;
    preload * (thread_share + friction_diameter / 2.0 * head_friction)
}
