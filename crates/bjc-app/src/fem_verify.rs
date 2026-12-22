// BoltJointCheck - crates/bjc-app/src/fem_verify.rs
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

use bjc_core::calc::single::reversal::reverses;
use bjc_core::calc::single::supplied::{ClampAt, Supplied};
use bjc_core::calc::single::{supplied_tables, verify_supplied};
use bjc_core::calc::CalcError;
use bjc_core::model::{Joint, Load};
use bjc_core::table::ResultTable;
use bjc_fem::result::{Analysis, BoltResult, InterfaceResult};

/// The loads of the model per fastener type in the result, each with the
/// index of its type. Bolts of the result stand in the order of the joint.
pub fn supplied(joint: &Joint, analysis: &Analysis) -> Vec<(usize, Supplied)> {
    let bolts = joint.bolts();
    let ratio = joint.assembly.load_ratio;
    let reversed = analysis.lower.as_ref().filter(|_| reverses(ratio));
    let mut clamp = smallest_clamp(&analysis.interfaces);
    let mut opened = largest_opening(&analysis.interfaces);
    if let Some(lower) = reversed {
        clamp = clamp.min(smallest_clamp(&lower.interfaces) / ratio.abs());
        let other = largest_opening(&lower.interfaces);
        opened = opened.into_iter().chain(other).reduce(f64::max);
    }
    let clamps: Vec<ClampAt> = match reversed {
        Some(lower) => {
            let states = analysis.bolts.iter().zip(&lower.bolts);
            let worse = states.map(|(upper, lower)| clamp_at(upper).worse(clamp_at(lower)));
            worse.collect()
        }
        None => analysis.bolts.iter().map(clamp_at).collect(),
    };
    let shears = driven(joint).then(|| largest_shears(analysis));
    let of_type = |kind: usize| {
        let pairs = bolts.iter().zip(&analysis.bolts);
        pairs.filter(move |(bolt, _)| bolt.fastener == kind)
    };
    let loads = |kind: &bjc_fem::result::TypeResult| {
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
            lower: analysis.lower.as_ref().map(|lower| {
                let added: Vec<f64> = lower.bolts.iter().map(|bolt| bolt.added).collect();
                let bending: Vec<f64> = lower.bolts.iter().map(|bolt| bolt.bending).collect();
                [pick(&added), pick(&bending)]
            }),
            lower_thread: analysis
                .span
                .as_ref()
                .and_then(|span| span.lower.as_ref())
                .map(|[added, bending]| [pick(added), pick(bending)]),
            clamps: Some(
                bolts
                    .iter()
                    .zip(&clamps)
                    .filter(|(bolt, _)| bolt.fastener == kind.fastener)
                    .map(|(_, clamp)| *clamp)
                    .collect(),
            ),
            opened,
            shears: shears.as_deref().map(pick),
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

/// Smallest clamp load of the interfaces.
fn smallest_clamp(faces: &[InterfaceResult]) -> f64 {
    let clamps = faces.iter().map(|face| face.clamp);
    clamps.fold(f64::INFINITY, f64::min)
}

/// Largest share of an interface that is closed under the preload and open
/// under the loads; none without an interface.
fn largest_opening(faces: &[InterfaceResult]) -> Option<f64> {
    faces.iter().map(|face| face.opened_share).reduce(f64::max)
}

/// Whether a transverse force or a torque about the bolt axes acts.
fn driven(joint: &Joint) -> bool {
    let acts = |load: &Load| load.force[0] != 0.0 || load.force[2] != 0.0 || load.moment[1] != 0.0;
    joint.loads.iter().any(acts)
}

/// Transverse force at every bolt, of the interface and the bolt together,
/// the larger one of both load states.
fn largest_shears(analysis: &Analysis) -> Vec<f64> {
    let whole = |bolt: &BoltResult| bolt.interface_shear + bolt.shear;
    let lower = |place: usize| {
        let state = analysis.lower.as_ref();
        state
            .and_then(|lower| lower.bolts.get(place))
            .map_or(0.0, whole)
    };
    let bolts = analysis.bolts.iter().enumerate();
    bolts
        .map(|(place, bolt)| whole(bolt).max(lower(place)))
        .collect()
}

/// The clamp loads of the model at one bolt.
fn clamp_at(bolt: &BoltResult) -> ClampAt {
    ClampAt {
        residual: bolt.residual_clamp,
        relief: bolt.plate_relief,
        friction: bolt.slip.friction_clamp,
        slip: bolt.slip.safety,
    }
}
