// BoltJointCheck - crates/bjc-core/src/calc/bedded_row.rs
// Bolt row, beam section and end loads of the elastically bedded beam.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bolts of the row lie on one line at equal pitch t. The beam reaches
//! half a pitch beyond the first and the last bolt, so its length is
//! l = n_S * t. The coordinate along the row starts at the end away from the
//! loads; every load acts at the other end or beyond it.

use super::CalcError;
use crate::model::{Joint, Load, ShapeKind};

/// Share of the row length within which positions count as equal.
const POSITION_TOLERANCE: f64 = 1e-6;
/// Share of the load moments below which a moment about the row counts as none.
const MOMENT_TOLERANCE: f64 = 1e-6;

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// Indices of the bolts, counted from the end away from the loads.
    pub order: Vec<usize>,
    /// Pitch t.
    pub pitch: f64,
    /// Start of the beam in x and z.
    pub start: [f64; 2],
    /// Unit vector along the row in x and z, towards the loads.
    pub axis: [f64; 2],
}

impl Row {
    pub fn length(&self) -> f64 {
        self.order.len() as f64 * self.pitch
    }

    /// Coordinate of the point along the row and its distance beside it.
    fn place(&self, x: f64, z: f64) -> [f64; 2] {
        let offset = [x - self.start[0], z - self.start[1]];
        let along = offset[0] * self.axis[0] + offset[1] * self.axis[1];
        let beside = offset[0] * self.axis[1] - offset[1] * self.axis[0];
        [along, beside]
    }

    fn reversed(&self) -> Row {
        let length = self.length();
        Row {
            order: self.order.iter().rev().copied().collect(),
            pitch: self.pitch,
            start: [
                self.start[0] + length * self.axis[0],
                self.start[1] + length * self.axis[1],
            ],
            axis: [-self.axis[0], -self.axis[1]],
        }
    }
}

/// The row through all bolts, counted along the direction from the first
/// bolt of the table to the one farthest from it.
pub(crate) fn line(joint: &Joint) -> Result<Row, CalcError> {
    let bolts = &joint.bolts();
    let first = bolts.first().ok_or(CalcError::NoBolts)?;
    let distance = |index: usize| (bolts[index].x - first.x).hypot(bolts[index].z - first.z);
    let farthest = (0..bolts.len()).fold(0, |best, index| {
        if distance(index) > distance(best) {
            index
        } else {
            best
        }
    });
    let span = distance(farthest);
    if span <= 0.0 {
        return Err(CalcError::NotARow);
    }
    let axis = [
        (bolts[farthest].x - first.x) / span,
        (bolts[farthest].z - first.z) / span,
    ];
    let probe = Row {
        order: Vec::new(),
        pitch: 0.0,
        start: [first.x, first.z],
        axis,
    };
    let mut places: Vec<(usize, [f64; 2])> = bolts
        .iter()
        .enumerate()
        .map(|(index, bolt)| (index, probe.place(bolt.x, bolt.z)))
        .collect();
    places.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    let tolerance = POSITION_TOLERANCE * span;
    let low = places[0].1[0];
    let pitch = (places[places.len() - 1].1[0] - low) / (places.len() - 1) as f64;
    let regular = places.iter().enumerate().all(|(step, (_, place))| {
        let expected = low + step as f64 * pitch;
        (place[0] - expected).abs() <= tolerance && place[1].abs() <= tolerance
    });
    if !regular {
        return Err(CalcError::NotARow);
    }
    let lead = low - pitch / 2.0;
    Ok(Row {
        order: places.iter().map(|(index, _)| *index).collect(),
        pitch,
        start: [first.x + lead * axis[0], first.z + lead * axis[1]],
        axis,
    })
}

/// The row with its coordinate running towards the loads.
pub fn row(joint: &Joint) -> Result<Row, CalcError> {
    let row = line(joint)?;
    let length = row.length();
    let tolerance = POSITION_TOLERANCE * length;
    let along = |load: &Load| row.place(load.point[0], load.point[2])[0];
    if joint
        .loads
        .iter()
        .all(|load| along(load) >= length - tolerance)
    {
        Ok(row)
    } else if joint.loads.iter().all(|load| along(load) <= tolerance) {
        Ok(row.reversed())
    } else {
        Err(CalcError::LoadInsideRow)
    }
}

/// Width b and height h of the beam: the body above the interface, a
/// rectangle with one side along the row.
pub fn section(joint: &Joint, row: &Row) -> Result<[f64; 2], CalcError> {
    let body = joint.bodies.get(1).ok_or(CalcError::BeamSection)?;
    if body.shape != ShapeKind::Rectangle {
        return Err(CalcError::BeamSection);
    }
    let width = if row.axis[0].abs() <= POSITION_TOLERANCE {
        body.size_a
    } else if row.axis[1].abs() <= POSITION_TOLERANCE {
        body.size_b
    } else {
        return Err(CalcError::BeamSection);
    };
    if width <= 0.0 || body.thickness <= 0.0 {
        return Err(CalcError::BeamSection);
    }
    Ok([width, body.thickness])
}

/// Force F_B and moment M_B at the loaded end of the beam. F_B is positive
/// as a tensile load of the bolts. M_B follows the sign rule of the beam
/// equations: a tensile force at the distance e beyond the end gives
/// M_B = -F * e. Moments about the row itself are not carried by the model.
pub fn end_loads(joint: &Joint, row: &Row) -> Result<[f64; 2], CalcError> {
    let length = row.length();
    let [axis_x, axis_z] = row.axis;
    let mut force = 0.0;
    let mut lifting = 0.0;
    let mut about_row = 0.0;
    let mut scale = 0.0;
    for load in &joint.loads {
        let [along, beside] = row.place(load.point[0], load.point[2]);
        let height = load.point[1];
        let pull = load.force[1];
        let push_along = load.force[0] * axis_x + load.force[2] * axis_z;
        let push_beside = load.force[0] * axis_z - load.force[2] * axis_x;
        let moment_lifting = load.moment[2] * axis_x - load.moment[0] * axis_z;
        let moment_row = load.moment[0] * axis_x + load.moment[2] * axis_z;
        force += pull;
        lifting += (along - length) * pull - height * push_along + moment_lifting;
        about_row += beside * pull - height * push_beside + moment_row;
        let force_size = load.force.iter().map(|part| part.abs()).sum::<f64>();
        let moment_size = load.moment.iter().map(|part| part.abs()).sum::<f64>();
        scale += force_size * length + moment_size;
    }
    if about_row.abs() > MOMENT_TOLERANCE * scale {
        return Err(CalcError::LoadBesideRow);
    }
    Ok([force, -lifting])
}
