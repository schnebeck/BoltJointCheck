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

pub struct Sketch {
    pub caption: String,
    /// Closed outlines of bodies, bolts and load marks.
    pub outlines: Vec<Vec<[f64; 2]>>,
    /// Names of bolts and loads with the point they belong to.
    pub names: Vec<([f64; 2], String)>,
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

/// Top view of the joint, or nothing while the joint is empty.
pub fn top_view(joint: &Joint) -> Option<Sketch> {
    let plan = joint_bounds(joint)?;
    let mut outlines: Vec<Vec<[f64; 2]>> = joint.bodies.iter().flat_map(body).collect();
    let mut names = Vec::new();
    for bolt in &joint.bolts() {
        outlines.push(circle([bolt.z, bolt.x], bolt.diameter / 2.0));
        names.push((
            [bolt.z + bolt.diameter / 2.0, bolt.x + bolt.diameter / 2.0],
            bolt.name.clone(),
        ));
    }
    for load in &joint.loads {
        let [x, _, z] = load.point;
        outlines.push(vec![
            [z - LOAD_MARK, x],
            [z, x + LOAD_MARK],
            [z + LOAD_MARK, x],
            [z, x - LOAD_MARK],
        ]);
        names.push(([z + LOAD_MARK, x + LOAD_MARK], load.name.clone()));
    }
    Some(Sketch {
        caption: tr("report.sketch").to_string(),
        outlines,
        names,
        min: [plan.min[1] - LOAD_MARK, plan.min[0] - LOAD_MARK],
        max: [plan.max[1] + LOAD_MARK, plan.max[0] + LOAD_MARK],
    })
}
