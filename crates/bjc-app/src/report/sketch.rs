// BoltJointCheck - crates/bjc-app/src/report/sketch.rs
// Top view of the joint as outlines for the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sketch shows the interface plane as VDI 2230 Blatt 2 draws it: z runs
//! to the right, x upwards. Points are pairs of (z, x) in millimetres.

use std::f64::consts::TAU;

use bjc_core::geometry::{body_bounds, joint_bounds};
use bjc_core::model::{Body, Joint, ShapeKind};

use crate::i18n::tr;

const CIRCLE_CORNERS: usize = 72;
/// Half width of a load mark in millimetres of the model.
const LOAD_MARK: f64 = 2.5;
/// Distance in mm below which a bolt counts as standing in the middle.
const CENTRAL: f64 = 1e-3;
const UPPER_RIGHT: [f64; 2] = [1.0, 1.0];

/// The name of a round mark.
pub struct Name {
    pub text: String,
    pub center: [f64; 2],
    pub radius: f64,
    /// Direction away from the middle of the bolts, where the name goes first.
    pub away: [f64; 2],
}

pub struct Sketch {
    pub caption: String,
    /// Closed outlines of bodies, bolts and load marks.
    pub outlines: Vec<Vec<[f64; 2]>>,
    /// Names of bolts and loads.
    pub names: Vec<Name>,
    pub min: [f64; 2],
    pub max: [f64; 2],
}

fn circle(center: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    let corner = |index: usize| {
        let angle = TAU * index as f64 / CIRCLE_CORNERS as f64;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]
    };
    (0..CIRCLE_CORNERS).map(corner).collect()
}

fn body(body: &Body) -> Vec<Vec<[f64; 2]>> {
    let center = [body.z, body.x];
    match body.shape {
        ShapeKind::Rectangle => {
            let outline = body_bounds(body);
            let (low, high) = (outline.min, outline.max);
            vec![vec![
                [low[1], low[0]],
                [high[1], low[0]],
                [high[1], high[0]],
                [low[1], high[0]],
            ]]
        }
        ShapeKind::Disc => vec![circle(center, body.size_a / 2.0)],
        ShapeKind::Ring => vec![
            circle(center, body.size_a / 2.0),
            circle(center, body.size_b / 2.0),
        ],
    }
}

/// Direction from `middle` to `point`; a point in the middle has none of its own.
fn away(point: [f64; 2], middle: [f64; 2]) -> [f64; 2] {
    let way = [point[0] - middle[0], point[1] - middle[1]];
    if way[0].hypot(way[1]) < CENTRAL {
        UPPER_RIGHT
    } else {
        way
    }
}

/// Top view of the joint, or nothing while the joint is empty.
pub fn top_view(joint: &Joint) -> Option<Sketch> {
    let plan = joint_bounds(joint)?;
    let mut outlines: Vec<Vec<[f64; 2]>> = joint.bodies.iter().flat_map(body).collect();
    let mut names = Vec::new();
    let bolts = joint.bolts();
    let count = bolts.len().max(1) as f64;
    let middle = [
        bolts.iter().map(|bolt| bolt.z).sum::<f64>() / count,
        bolts.iter().map(|bolt| bolt.x).sum::<f64>() / count,
    ];
    for bolt in &bolts {
        outlines.push(circle([bolt.z, bolt.x], bolt.diameter / 2.0));
        names.push(Name {
            text: bolt.name.clone(),
            center: [bolt.z, bolt.x],
            radius: bolt.diameter / 2.0,
            away: away([bolt.z, bolt.x], middle),
        });
    }
    for load in &joint.loads {
        let [x, _, z] = load.point;
        outlines.push(vec![
            [z - LOAD_MARK, x],
            [z, x + LOAD_MARK],
            [z + LOAD_MARK, x],
            [z, x - LOAD_MARK],
        ]);
        names.push(Name {
            text: load.name.clone(),
            center: [z, x],
            radius: LOAD_MARK,
            away: UPPER_RIGHT,
        });
    }
    Some(Sketch {
        caption: tr("report.sketch").to_string(),
        outlines,
        names,
        min: [plan.min[1] - LOAD_MARK, plan.min[0] - LOAD_MARK],
        max: [plan.max[1] + LOAD_MARK, plan.max[0] + LOAD_MARK],
    })
}
