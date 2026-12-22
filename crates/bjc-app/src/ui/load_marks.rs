// BoltJointCheck - crates/bjc-app/src/ui/load_marks.rs
// Forces and moments of the loads as arrows in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A force is a straight arrow that starts at its point of application. A
//! moment shows at that point as an arc about its axis together with a
//! vector along the axis, see `moment_marks`. The moment is split as the
//! calculation splits it: the bending part about an axis in the interface
//! plane and the torsional part about y, the direction of the bolt axes.
//!
//! The sizes follow the size of the joint: the largest force gets an arrow
//! of `FORCE_SHARE` of the mark unit, the largest moment part an arc of
//! `ARC_SHARE`, smaller ones shrink down to `SMALLEST` of that. The mark
//! unit is the reach of the model, so the arc of the largest moment spans
//! most of the joint and stands out beyond a bolt circle around its point. The vector
//! of a moment starts `VECTOR_BACK` arc radii behind the centre and ends
//! `VECTOR_FRONT` radii in front of it, so that its heads stand clear of the
//! arc. So every mark stays readable beside a small and beside a large
//! joint.

use std::f64::consts::PI;

use bjc_core::model::{Body, Joint, Load};
use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Vec2, Visuals};

use super::camera::Projection;
use super::moment_marks::{self, Room};
use super::{canvas, marks};
use crate::i18n::fill;

pub const FORCE_COLOR: Color32 = Color32::from_rgb(240, 124, 32);
pub const BENDING_COLOR: Color32 = Color32::from_rgb(226, 92, 178);
pub const TORSION_COLOR: Color32 = Color32::from_rgb(238, 70, 70);
const FORCE_SHARE: f64 = 0.5;
const ARC_SHARE: f64 = 0.6;
const SMALLEST: f64 = 0.45;
const ARC_SWEEP: f64 = 1.5 * PI;
const ARC_STEPS: usize = 36;
const VECTOR_BACK: f64 = 1.0;
const VECTOR_FRONT: f64 = 1.4;
const NM_PER_NMM: f64 = 0.001;
const POINT_RADIUS: f32 = 3.5;
const TAG_OFFSET: Vec2 = Vec2::new(8.0, -4.0);

fn norm(vector: [f64; 3]) -> f64 {
    vector.iter().map(|part| part * part).sum::<f64>().sqrt()
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(vector: [f64; 3]) -> Option<[f64; 3]> {
    let size = norm(vector);
    (size > 0.0).then(|| vector.map(|part| part / size))
}

/// Bending part and torsional part of a moment.
pub fn parts(moment: [f64; 3]) -> [[f64; 3]; 2] {
    [[moment[0], 0.0, moment[2]], [0.0, moment[1], 0.0]]
}

/// Sizes of the marks of one joint.
pub struct Scale {
    /// Length in mm that the shares refer to.
    unit: f64,
    largest_force: f64,
    largest_moment: f64,
}

impl Scale {
    pub fn of(joint: &Joint, unit: f64) -> Scale {
        let forces = joint.loads.iter().map(|load| norm(load.force));
        let moments = joint.loads.iter().flat_map(|load| parts(load.moment));
        Scale {
            unit,
            largest_force: forces.fold(0.0, f64::max),
            largest_moment: moments.map(norm).fold(0.0, f64::max),
        }
    }

    fn share(size: f64, largest: f64) -> f64 {
        SMALLEST + (1.0 - SMALLEST) * size / largest
    }

    /// Tip of the arrow of the force of `load`; nothing without a force.
    pub fn force_tip(&self, load: &Load) -> Option<[f64; 3]> {
        let along = unit(load.force)?;
        let size = norm(load.force);
        let length = FORCE_SHARE * self.unit * Scale::share(size, self.largest_force);
        Some([0, 1, 2].map(|axis| load.point[axis] + along[axis] * length))
    }

    /// Radius of the arc of the moment part `moment`.
    fn arc_radius(&self, moment: [f64; 3]) -> f64 {
        ARC_SHARE * self.unit * Scale::share(norm(moment), self.largest_moment)
    }

    /// Points of the arc of the moment part `moment` about `center`, in the
    /// sense of rotation of the moment; nothing without a moment.
    pub fn arc(&self, center: [f64; 3], moment: [f64; 3]) -> Option<Vec<[f64; 3]>> {
        let axis = unit(moment)?;
        // Any direction that is not the axis gives the first radius.
        let helper = if axis[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let first = unit(cross(helper, axis))?;
        let second = cross(axis, first);
        let radius = self.arc_radius(moment);
        let point = |step: usize| {
            let angle = ARC_SWEEP * step as f64 / ARC_STEPS as f64;
            let (sin, cos) = angle.sin_cos();
            [0, 1, 2].map(|at| center[at] + radius * (first[at] * cos + second[at] * sin))
        };
        Some((0..=ARC_STEPS).map(point).collect())
    }

    /// Tail and tip of the vector of the moment part `moment`: along its
    /// axis through `center`, in the sense of the moment; nothing without a
    /// moment.
    pub fn axis(&self, center: [f64; 3], moment: [f64; 3]) -> Option<[[f64; 3]; 2]> {
        let axis = unit(moment)?;
        let radius = self.arc_radius(moment);
        let reach = |share: f64| [0, 1, 2].map(|at| center[at] + axis[at] * radius * share);
        Some([reach(-VECTOR_BACK), reach(VECTOR_FRONT)])
    }

    /// Points that the marks of the loads reach beyond the model.
    pub fn extent(&self, joint: &Joint) -> Vec<[f64; 3]> {
        let mut points = Vec::new();
        for load in &joint.loads {
            points.extend(self.force_tip(load));
            for part in parts(load.moment) {
                points.extend(self.arc(load.point, part).into_iter().flatten());
                points.extend(self.axis(load.point, part).into_iter().flatten());
            }
        }
        points
    }
}

/// Text of a moment in N mm, shown in N m.
fn moment_text(moment: [f64; 3]) -> String {
    marks::number(norm(moment) * NM_PER_NMM)
}

/// Middle of the bodies in the interface plane.
fn middle(joint: &Joint) -> [f64; 3] {
    let count = joint.bodies.len().max(1) as f64;
    let sum = |pick: fn(&Body) -> f64| joint.bodies.iter().map(pick).sum::<f64>() / count;
    [sum(|body| body.x), 0.0, sum(|body| body.z)]
}

/// Draws the loads of the joint: plumb line to the interface plane, point
/// of application, force arrow and moments with their values. `heads` are
/// the tops of the bolt heads on the surface; the values keep clear of them.
/// They keep clear of the areas `taken` too; the result adds their own.
pub fn paint(
    painter: &Painter,
    visuals: &Visuals,
    projection: &Projection,
    (joint, heads): (&Joint, &[Pos2]),
    scale: &Scale,
    taken: Vec<Rect>,
) -> Vec<Rect> {
    let backdrop = visuals.extreme_bg_color;
    let mut room = Room {
        middle: projection.point(middle(joint)),
        heads,
        taken,
        lines: Vec::new(),
    };
    for load in &joint.loads {
        let origin = projection.point(load.point);
        let foot = projection.point([load.point[0], 0.0, load.point[2]]);
        painter.line_segment([origin, foot], canvas::thin(visuals));
        painter.circle_filled(origin, POINT_RADIUS, FORCE_COLOR);
        let mut named = origin;
        if let Some(tip) = scale.force_tip(load) {
            named = projection.point(tip);
            marks::arrow(painter, projection, load.point, tip, FORCE_COLOR);
        }
        room.block_line([origin, foot]);
        room.block_line([origin, named]);
        let force = marks::number(norm(load.force));
        let text = match norm(load.force) > 0.0 {
            true => fill("view.force", &[&load.name, &force]),
            false => load.name.clone(),
        };
        // The force tag comes last, on top of the moments, and the values of
        // the moments keep clear of it.
        let anchor = Align2::LEFT_BOTTOM;
        let position = named + TAG_OFFSET;
        room.taken
            .push(marks::tag_area(painter, position, anchor, &text));
        let [bending, torsion] = parts(load.moment);
        let drawn = [
            (bending, "view.bending", BENDING_COLOR),
            (torsion, "view.torsion", TORSION_COLOR),
        ];
        for (part, key, color) in drawn {
            let text = fill(key, &[&moment_text(part)]);
            let at = (load.point, part);
            moment_marks::paint(
                painter, backdrop, projection, scale, at, &text, color, &mut room,
            );
        }
        marks::tag(painter, backdrop, position, anchor, &text, FORCE_COLOR);
    }
    room.taken
}
