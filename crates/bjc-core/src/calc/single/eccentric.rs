// BoltJointCheck - crates/bjc-core/src/calc/single/eccentric.rs
// Load factor, opening limit and bending stress of an eccentric bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, R0, R2, R3, R8 and R9; 5.1.2.2,
//! Eq. (67) to (72); 5.3.1.2, Eq. (91) and (92); 5.3.1.3, Eq. (96) to
//! (98); 5.3.2, Eq. (102) to (104); 5.5.2.1, Eq. (149); 5.5.3, Eq. (184)
//! to (188).
//!
//! The load factor Phi*_en = n (delta**_P + delta_PZu) / (delta_S +
//! delta*_P) takes the place of Phi_n in R3 to R12. For the bolt loads of
//! a rigid body model n is 1 for the additional bolt load and 0 for the
//! relief of the interface, as for a concentric bolting point.
//!
//! A working moment M_B at the bolting point counts positive in the sense
//! of F_A a, where it opens the interface at the edge U on the side of
//! the load (Table 4). It acts together with F_A: the lower load of the
//! fatigue check takes both with the load ratio.
//!
//! The additional stress follows Eq. (186) with I_3 / W_S = d_S / 2 and
//! the bending moment M_Sb of Eq. (184): sigma_SAb = (Phi*_en F_A +
//! Phi*_m / s_sym M_B) / A_S + M_Sb d_S / (2 I_3), with M_Sb = beta_P /
//! beta_S ((a - Phi*_en s_sym) F_A + M_B (1 - sgn(s_sym) Phi*_m)). Without
//! M_B this is Eq. (188), with l_ers = beta_S E_S I_3, and gives a = 0
//! without a division by zero. The bending moment counts with its amount:
//! where it is negative, the fibre on the other side of the bolt carries
//! it. Check R8 adds M_Sb / W_b on the cross-section A_0, Eq. (149).

use super::bending_body::{bending_body, BendingBody};
use super::eccentric_layout::{layout, Layout};
use super::equations::load_factor;
use super::equations_eccentric::{
    eccentric_resilience, moment_load_per_moment, opening_per_force, opening_per_moment,
};
use super::resilience::Resilience;
use super::reversal::reverses;
use super::stack::layers;
use crate::assembly::JointKind;
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::eccentric::Eccentric;
use crate::fastener::Fastener;
use crate::model::Joint;

/// Upper factor of G' = (1.5 ... 2) d_W for a tapped thread joint, Eq. (55).
const TAPPED_LIMIT_FACTOR: f64 = 2.0;

/// What an eccentric bolting point adds to the clamp load demand of each
/// bolt.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Opening {
    /// Clamp load F_KA per newton of F_A that prevents opening, (R2/3).
    pub per_axial: f64,
    /// Clamp load F_KA of the working moment M_B in N, (R2/3).
    pub moment: f64,
    /// Relief of the interface by M_B in N, -Phi*_m / s_sym M_B of Eq.
    /// (102); it adds to the relief (1 - Phi*_en) F_A.
    pub relief: f64,
}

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
    /// Load factor Phi*_en of the additional bolt load.
    pub additional_factor: f64,
    /// Working moment M_B at the bolting point in N mm.
    pub moment: f64,
    /// Load factor Phi*_m of the working moment, Eq. (98), with the load
    /// introduction of the additional bolt load.
    pub moment_factor: f64,
    /// Additional bolt load Phi*_m / s_sym M_B in N, Eq. (96).
    pub moment_load: f64,
    /// Phi*_m / s_sym of the relief of the interface in 1/mm.
    pub moment_relief: f64,
    /// Clamp loads that prevent opening and the relief of M_B.
    pub opening: Opening,
    /// Limiting size G or G' of the interface width, (R0/1) and (R0/2).
    pub limit: f64,
    /// Bending moment M_Sb of Eq. (184) in two parts: beta_P / beta_S (a -
    /// Phi*_en s_sym) in mm per newton of F_A and beta_P / beta_S M_B (1 -
    /// sgn(s_sym) Phi*_m) in N mm.
    pub bending: [f64; 2],
    /// Stress area A_S in mm^2 and section modulus W_S = 2 I_3 / d_S in
    /// mm^3 of the thread, Eq. (186).
    pub section: [f64; 2],
    /// Load factor of the relief of the interface, n Phi*_eK.
    pub relief_factor: f64,
}

impl Eccentricity {
    /// F_Aab of Eq. (104) for the preload `preload` and the load factor of
    /// the relief `factor`, with the working moment `working`.
    fn limit_with(&self, preload: f64, factor: f64, working: f64) -> Option<f64> {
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
        let relief = self.moment_relief;
        let moment = area * edge * (1.0 - relief * offset) - relief * inertia;
        (below > 0.0).then(|| (preload * above - working * moment) / below)
    }

    /// F_Aab at the smallest preload in service `preload`. Loads that
    /// reverse with the load ratio `ratio` turn M_B as well; the smaller
    /// limit of both states counts.
    pub fn opening_limit_at(&self, preload: f64, ratio: f64) -> Option<f64> {
        let limit = |working: f64| self.limit_with(preload, self.relief_factor, working);
        let upper = limit(self.moment);
        if !reverses(ratio) {
            return upper;
        }
        let lower = limit(ratio * self.moment);
        upper.zip(lower).map(|(upper, lower)| upper.min(lower))
    }

    /// Amount of the additional bending moment M_Sb of the bolt in N mm at
    /// the axial load `axial` together with the share `share` of M_B, Eq.
    /// (184).
    pub fn bolt_moment(&self, axial: f64, share: f64) -> f64 {
        (self.bending[0] * axial + self.bending[1] * share).abs()
    }

    /// Additional bolt load F_SA in N at the axial load `axial` together
    /// with the share `share` of M_B, Eq. (96).
    pub fn added_load(&self, axial: f64, share: f64) -> f64 {
        self.additional_factor * axial + self.moment_load * share
    }

    /// Amount of the additional stress sigma_SAb in N/mm^2 at the axial
    /// load `axial` together with M_B, Eq. (186), in the fibre where
    /// tension and bending add up; also where the load relieves the bolt.
    pub fn stress(&self, axial: f64) -> f64 {
        self.stress_at(axial, 1.0)
    }

    /// `stress` with the share `share` of M_B.
    pub fn stress_at(&self, axial: f64, share: f64) -> f64 {
        let [area, modulus] = self.section;
        self.added_load(axial, share).abs() / area + self.bolt_moment(axial, share) / modulus
    }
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

/// Stress area A_S and section modulus W_S = 2 I_3 / d_S of the thread,
/// both less the bore of a hollow bolt.
fn thread_section(fastener: &Fastener, thread: &Thread) -> [f64; 2] {
    let core = thread.d3.powi(4) - fastener.bore_diameter().powi(4);
    let core_inertia = std::f64::consts::PI / 64.0 * core;
    [
        fastener.thread_section(thread).area(),
        2.0 * core_inertia / thread.stress_diameter(),
    ]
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
    if found.opened_by_clamping() {
        return Err(CalcError::EccentricOpens);
    }
    let [bolt_share, clamp_share] = joint.assembly.introduction.factors(resilience.clamp_length);
    resilience.load_factor = load_factor;
    resilience.factor_bolt = bolt_share * load_factor;
    resilience.factor_clamp = clamp_share * load_factor;
    let factor = resilience.factor_bolt;
    let resiliences = [resilience.bolt, parts_clamping];
    let per_moment = moment_load_per_moment(offset, body.resilience, resiliences);
    let moment = values.working_moment();
    let moment_factor = bolt_share * per_moment * offset;
    let moment_relief = clamp_share * per_moment;
    let ratio = body.resilience_net / resilience.bolt_bending;
    let lever = found.lever - factor * offset;
    let turned = 1.0 - offset.signum() * moment_factor;
    let distances = [offset, found.lever];
    Ok(Eccentricity {
        layout: found,
        body,
        parts_clamping,
        parts_loading,
        load_factor,
        additional_factor: factor,
        moment,
        moment_factor,
        moment_load: bolt_share * per_moment * moment,
        moment_relief,
        opening: Opening {
            per_axial: opening_per_force(distances, found.edge, found.area, found.inertia),
            moment: moment * opening_per_moment(offset, found.edge, found.area, found.inertia),
            relief: -moment_relief * moment,
        },
        limit: width_limit(joint, resilience.bearing),
        bending: [ratio * lever, ratio * moment * turned],
        section: thread_section(fastener, thread),
        relief_factor: resilience.factor_clamp,
    })
}
