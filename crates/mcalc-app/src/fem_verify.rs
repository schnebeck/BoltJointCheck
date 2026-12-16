// MCalc - crates/mcalc-app/src/fem_verify.rs
// Hands the bolt loads of the finite element result to the single-bolt verification.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The model holds its bolts as beams, so the bolt loads are a direct
//! result (VDI 2230 Blatt 2:2014-12, 7.3.3.2). Per fastener type the bolt
//! with the largest nominal stress of the additional loads is verified.

use mcalc_core::calc::single::supplied::{ClampAt, SlipShares, Supplied};
use mcalc_core::calc::single::{supplied_tables, verify_supplied};
use mcalc_core::calc::CalcError;
use mcalc_core::model::Joint;
use mcalc_core::table::ResultTable;
use mcalc_fem::result::Analysis;

/// The loads of the model per fastener type in the result, each with the
/// index of its type. Bolts of the result stand in the order of the joint.
pub fn supplied(joint: &Joint, analysis: &Analysis) -> Vec<(usize, Supplied)> {
    let bolts = joint.bolts();
    let clamps = analysis.interfaces.iter().map(|face| face.clamp);
    let clamp = clamps.fold(f64::INFINITY, f64::min);
    let shares = analysis.interfaces.iter().map(|face| face.sliding_share);
    let sliding = SlipShares {
        working: shares.fold(0.0, f64::max),
        raised: analysis
            .raised
            .map(|raised| (raised.scale, raised.sliding_share)),
    };
    let of_type = |kind: usize| {
        let pairs = bolts.iter().zip(&analysis.bolts);
        pairs.filter(move |(bolt, _)| bolt.fastener == kind)
    };
    let loads = |kind: &mcalc_fem::result::TypeResult| {
        // The values of the bolts of this type, out of those of all bolts.
        let pick = |values: &[f64]| -> Vec<f64> {
            let pairs = bolts.iter().zip(values);
            let own = pairs.filter(|(bolt, _)| bolt.fastener == kind.fastener);
            own.map(|(_, value)| *value).collect()
        };
        let found = Supplied {
            preload: kind.preload,
            forces: of_type(kind.fastener).map(|(_, bolt)| bolt.added).collect(),
            moments: of_type(kind.fastener)
                .map(|(_, bolt)| bolt.bending)
                .collect(),
            clamp,
            stress_thread: analysis
                .span
                .as_ref()
                .map(|span| [pick(&span.added), pick(&span.bending)]),
            lower: analysis
                .lower
                .as_ref()
                .map(|lower| [pick(&lower.added), pick(&lower.bending)]),
            lower_thread: analysis
                .span
                .as_ref()
                .and_then(|span| span.lower.as_ref())
                .map(|[added, bending]| [pick(added), pick(bending)]),
            sliding: Some(sliding),
            clamps: Some(
                of_type(kind.fastener)
                    .map(|(_, bolt)| clamp_at(bolt))
                    .collect(),
            ),
        };
        (kind.fastener, found)
    };
    analysis.types.iter().map(loads).collect()
}

/// Index of the highest loaded bolt of every fastener type, counted over
/// all bolts of the joint.
pub fn highest(joint: &Joint, analysis: &Analysis) -> Vec<usize> {
    let bolts = joint.bolts();
    let mut found = Vec::new();
    for (kind, loads) in supplied(joint, analysis) {
        let Ok(result) = verify_supplied(joint, kind, &loads) else {
            continue;
        };
        let of_type = bolts
            .iter()
            .enumerate()
            .filter(|(_, bolt)| bolt.fastener == kind);
        let place = of_type.map(|(index, _)| index).nth(
            result
                .taken
                .map_or(result.preload.governing, |taken| taken.bolt),
        );
        found.extend(place);
    }
    found
}

/// The tables of the single-bolt verification with the loads of the model.
pub fn tables(joint: &Joint, analysis: &Analysis) -> Result<Vec<ResultTable>, CalcError> {
    supplied_tables(joint, &supplied(joint, analysis))
}

/// The clamp loads of the model at one bolt.
fn clamp_at(bolt: &mcalc_fem::result::BoltResult) -> ClampAt {
    ClampAt {
        residual: bolt.residual_clamp,
        relief: bolt.plate_relief,
        shear: bolt.interface_shear,
    }
}
