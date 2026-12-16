// MCalc - crates/mcalc-core/src/calc/single/eccentric.rs
// Load factor, opening limit and bending stress of an eccentric bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, R0, R2, R3 and R9; 5.1.2.2,
//! Eq. (67) to (72); 5.3.1.2, Eq. (91) and (92); 5.3.2, Eq. (104) and
//! (107) with M_B = 0; 5.5.3, Eq. (185) to (188).
//!
//! The load factor Phi*_en = n (delta**_P + delta_PZu) / (delta_S +
//! delta*_P) takes the place of Phi_n in R3 to R12. For the bolt loads of
//! a rigid body model n is 1 for the additional bolt load and 0 for the
//! relief of the interface, as for a concentric bolting point.
//!
//! Eq. (188) is used in the form sigma_SAb = F_A / A_S (Phi + (a - Phi
//! s_sym) (beta_P / beta_S) (d_S / 2) A_S / I_3), which is the same with
//! l_ers = beta_S E_S I_3 and gives a = 0 without a division by zero. The
//! bending share counts with its amount: where it is negative, the fibre
//! on the other side of the bolt carries it.

use super::bending_body::{bending_body, BendingBody};
use super::eccentric_layout::{layout, Layout};
use super::equations::load_factor;
use super::equations_eccentric::{
    bending_stress_per_force, eccentric_resilience, opening_per_force,
};
use super::resilience::Resilience;
use super::stack::layers;
use crate::assembly::JointKind;
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::eccentric::Eccentric;
use crate::model::Joint;

/// Upper factor of G' = (1.5 ... 2) d_W for a tapped thread joint, Eq. (55).
const TAPPED_LIMIT_FACTOR: f64 = 2.0;

/// The eccentric values of the bolting points of one fastener type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eccentricity {
    pub layout: Layout,
    pub body: BendingBody,
    /// Resilience delta*_P under eccentric clamping in mm/N, Eq. (68).
    pub parts_clamping: f64,
    /// Resilience delta**_P under eccentric loading in mm/N, Eq. (72).
    pub parts_loading: f64,
    /// Load factor Phi*_eK for load introduction under the head, Eq. (92).
    pub load_factor: f64,
    /// Clamp load F_KA per newton of F_A that prevents opening, (R2/3).
    pub opening: f64,
    /// Limiting size G or G' of the interface width, (R0/1) and (R0/2).
    pub limit: f64,
    /// Additional stress sigma_SAb per newton of F_A in 1/mm^2, Eq. (188).
    pub stress: f64,
    /// Axial load F_Aab at which opening starts under the smallest preload
    /// F_Mzul / alpha_A - F_Z, Eq. (104); none where it does not open.
    pub opening_limit: Option<f64>,
}

impl Eccentricity {
    /// F_Aab of Eq. (104) with M_B = 0 for the preload `preload` and the
    /// load factor of the relief `factor`.
    fn opening_limit(&self, preload: f64, factor: f64) -> Option<f64> {
        let Layout {
            offset,
            lever,
            edge,
            area,
            inertia,
            ..
        } = self.layout;
        let above = inertia + area * edge * offset;
        let below = inertia * (1.0 - factor) + area * edge * (lever - factor * offset);
        (below > 0.0).then(|| preload * above / below)
    }

    /// Takes the smallest preload of the verification into account.
    pub fn with_preload(mut self, preload: f64, factor: f64) -> Eccentricity {
        self.opening_limit = self.opening_limit(preload, factor);
        self
    }
}

/// Additional stress sigma_SAb per newton of F_A, Eq. (188), for the load
/// factor `factor`, the distances s_sym and a and the ratio beta_P / beta_S
/// of the bending resiliences of the parts without the hole and the bolt.
pub fn stress_per_force(
    thread: &Thread,
    factor: f64,
    [offset, lever]: [f64; 2],
    ratio: f64,
) -> f64 {
    let core_inertia = std::f64::consts::PI / 64.0 * thread.d3.powi(4);
    let stress = [thread.stress_diameter(), thread.stress_area()];
    bending_stress_per_force(factor, [offset, lever], ratio, stress, core_inertia)
}

/// G of a through-bolt joint with the thinner one of the clamped bodies,
/// G' of a tapped thread joint.
pub fn width_limit(joint: &Joint, bearing: f64) -> f64 {
    match joint.assembly.joint_kind {
        JointKind::Through => {
            let thinnest = joint.bodies.iter().map(|body| body.thickness);
            thinnest.fold(f64::MAX, f64::min) + bearing
        }
        JointKind::Tapped => TAPPED_LIMIT_FACTOR * bearing,
    }
}

/// The eccentric values of the type `kind` with the eccentric inputs
/// `values`. The load factors of `resilience` change to Phi*_en.
pub fn eccentric(
    joint: &Joint,
    kind: usize,
    thread: &Thread,
    resilience: &mut Resilience,
    values: &Eccentric,
) -> Result<Eccentricity, CalcError> {
    let found = layout(joint, kind, values)?;
    let fastener = &joint.fasteners[kind];
    let layers = layers(joint, fastener);
    let width = [found.breadth, found.width];
    let limit = resilience.limit_diameter;
    let body = bending_body(&resilience.solid, &layers, found.offset, width, limit);
    let offset = found.offset;
    let parts = resilience.parts;
    let parts_clamping = eccentric_resilience(parts, [offset, offset], body.resilience);
    let parts_loading = eccentric_resilience(parts, [found.lever, offset], body.resilience);
    let load_factor = load_factor(
        parts_loading,
        resilience.supplement,
        resilience.bolt,
        parts_clamping,
    );
    let below = found.inertia + offset * found.edge * found.area;
    if below <= 0.0 {
        return Err(CalcError::EccentricOpens);
    }
    let opening = opening_per_force([offset, found.lever], found.edge, found.area, found.inertia);
    let [bolt_share, clamp_share] = joint.assembly.introduction.factors(resilience.clamp_length);
    resilience.load_factor = load_factor;
    resilience.factor_bolt = bolt_share * load_factor;
    resilience.factor_clamp = clamp_share * load_factor;
    let factor = resilience.factor_bolt;
    let ratio = body.resilience_net / resilience.bolt_bending;
    let distances = [found.offset, found.lever];
    Ok(Eccentricity {
        layout: found,
        body,
        parts_clamping,
        parts_loading,
        load_factor,
        opening,
        limit: width_limit(joint, resilience.bearing),
        stress: stress_per_force(thread, factor, distances, ratio),
        opening_limit: None,
    })
}
