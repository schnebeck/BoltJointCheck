// MCalc - crates/mcalc-fem/src/solid_shape.rs
// Outline of a solid bolt along its axis: radii, node levels and zones.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The solid bolt of VDI 2230 Blatt 2:2014-12, 7.2.2.5, is a body of
//! revolution about the axis y. From the top: the head as a cylinder of
//! the bearing diameter d_W over the head height k, the shank of the
//! nominal diameter d over the shank length l_1, the free thread of the
//! substitute diameter, and either the engaged thread in the tapped body or
//! the nut, a cylinder of its bearing diameter over its height m into
//! which the thread is merged. The bearing planes and the engaged length
//! come from the node sets of the mesh, so the bolt fits the plates.
//!
//! A countersunk head is the cone of its countersink instead (see
//! `solid_cone`); the section near the head then lies half a diameter
//! under the bottom of the head.
//!
//! Node levels lie at every change of section, at the cut of the preload
//! and at the three sections of the reference calculation: half a diameter
//! above the start of the clamp length, its middle and half a diameter
//! under the head. Between them the levels follow the layer height.

use mcalc_core::data::fastener::head_height;
use mcalc_core::data::parts;
use mcalc_core::data::thread::Thread;
use mcalc_core::fastener::Fastener;
use mcalc_core::fem::MeshLevel;
use mcalc_core::fem_solid::{SolidSettings, ThreadDiameter};

use crate::finding::Finding;
use crate::solid_cone::HeadCone;

/// Height of a nut over d where the table has no row.
const NUT_HEIGHT: f64 = 0.9;
/// Distance of the outer sections from the ends of the clamp length, over d.
const SECTION: f64 = 0.5;

/// The outline of one solid bolt.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Place of the axis in x and z.
    pub axis: [f64; 2],
    /// Angle of the first spoke of the plan from the x axis towards z.
    pub turn: f64,
    /// Radii of the rings of the plan, ascending.
    pub radii: Vec<f64>,
    /// Heights of the node levels, ascending.
    pub levels: Vec<f64>,
    /// For every layer the number of rings it fills.
    pub reach: Vec<usize>,
    /// Rings around the axis that stay empty: one for a ring like a washer.
    pub start: usize,
    /// Elements around the circumference.
    pub divisions: usize,
    /// Level of the preload cut, which is the middle section.
    pub cut: usize,
    /// Levels of the section near the thread and under the head.
    pub low: usize,
    pub high: usize,
    /// Level where the clamp length starts and level of the bottom of the
    /// head: the head bearing, or the inner edge of a countersunk cone.
    pub base: usize,
    pub head: usize,
    /// Radius of the clearance hole; bearing faces lie outside it.
    pub hole: f64,
    /// Radius of the free loaded thread.
    pub thread: f64,
    /// Height range of the engaged thread of a tapped joint.
    pub engaged: Option<[f64; 2]>,
    /// Height of the nut bearing plane of a through-bolt joint.
    pub nut: Option<f64>,
    /// The cone of a countersunk head.
    pub cone: Option<HeadCone>,
}

/// Where the bolt meets the plates: heights from the mesh sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    pub axis: [f64; 2],
    /// Angle of the first spoke of the plan from the x axis towards z.
    pub turn: f64,
    pub head: f64,
    /// Bearing plane of the nut, or the range of the engaged thread.
    pub nut: Option<f64>,
    pub engaged: Option<[f64; 2]>,
    /// The cone of a countersunk head; `head` is then its seat.
    pub cone: Option<HeadCone>,
}

/// Diameter of the free loaded thread for the setting.
pub fn thread_diameter(thread: &Thread, choice: ThreadDiameter) -> f64 {
    match choice {
        ThreadDiameter::Core => thread.d3,
        ThreadDiameter::Stress => thread.stress_diameter(),
        ThreadDiameter::Nominal => thread.d,
    }
}

/// Elements around the circumference for the settings and the mesh level.
pub fn divisions(settings: &SolidSettings, level: MeshLevel) -> usize {
    let standard = match level {
        MeshLevel::Coarse => 8,
        MeshLevel::Fine => 16,
    };
    settings
        .divisions
        .map_or(standard, |value| value.max(6) as usize)
}

/// Splits `[low, high]` into layers no higher than `step`; a range of no
/// height adds no level.
fn split(low: f64, high: f64, step: f64, levels: &mut Vec<f64>) {
    if high - low <= 1e-9 * step {
        return;
    }
    let count = ((high - low) / step).ceil().max(1.0) as usize;
    for index in 1..=count {
        levels.push(low + (high - low) * index as f64 / count as f64);
    }
}

/// The lower ends of the sections of the shank from the head downwards,
/// each with its radius: the listed sections, then the plain shank of the
/// radius `plain`. An end near a level in `keys` moves onto it, any other
/// end above `base` becomes a level of its own.
fn section_ends(
    fastener: &Fastener,
    head: f64,
    plain: f64,
    d: f64,
    base: f64,
    keys: &mut Vec<f64>,
) -> Vec<(f64, f64)> {
    let mut ends = Vec::new();
    let mut depth = 0.0;
    for section in &fastener.shank_sections {
        depth += section.length;
        ends.push((head - depth, section.diameter / 2.0));
    }
    ends.push((head - fastener.shank_length.max(0.0), plain));
    for end in ends.iter_mut() {
        let near = keys
            .iter()
            .copied()
            .find(|key| (key - end.0).abs() < 0.15 * d);
        match near {
            Some(key) => end.0 = key,
            None if end.0 > base => keys.push(end.0),
            None => {}
        }
    }
    ends
}

/// The outline of a bolt of the type `fastener` at the seat.
pub fn shape(
    fastener: &Fastener,
    thread: &Thread,
    settings: &SolidSettings,
    level: MeshLevel,
    seat: Seat,
) -> Result<Shape, Finding> {
    let d = thread.d;
    let k = match seat.cone {
        Some(cone) => cone.crown() - seat.head,
        None => settings
            .head_height
            .or_else(|| head_height(fastener.head_kind, d))
            .ok_or(Finding::Settings)?,
    };
    let thread_radius = thread_diameter(thread, settings.thread) / 2.0;
    let shank_radius = d / 2.0;
    let head_radius = seat
        .cone
        .map_or(fastener.head_diameter / 2.0, |cone| cone.outer());
    // The bottom of the head: the bearing plane, or the inner edge of the cone.
    let under = seat.cone.map_or(seat.head, |cone| cone.under());
    let (bottom, base, outer) = match (seat.nut, seat.engaged) {
        (Some(plane), _) => {
            let height = parts::nut(d).map_or(NUT_HEIGHT * d, |[_, m]| m);
            (plane - height, plane, fastener.nut.bearing_diameter / 2.0)
        }
        (None, Some([low, high])) => (low, high, thread_radius),
        (None, None) => return Err(Finding::Settings),
    };
    let clamp = seat.head - base;
    let usable = [k, clamp, thread_radius, head_radius, outer];
    if usable
        .iter()
        .any(|value| !(value.is_finite() && *value > 0.0))
    {
        return Err(Finding::Settings);
    }
    let mut radii = vec![thread_radius, shank_radius, head_radius, outer];
    radii.extend(fastener.shank_sections.iter().map(|s| s.diameter / 2.0));
    radii.sort_by(f64::total_cmp);
    radii.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * d);
    let reach_of = |radius: f64| {
        radii
            .iter()
            .filter(|r| **r <= radius * (1.0 + 1e-9))
            .count()
    };
    let edge = std::f64::consts::PI * d / divisions(settings, level) as f64;
    let step = edge.max(d / 4.0);
    let gap = (SECTION * d).min(clamp / 4.0);
    let middle = (base + seat.head) / 2.0;
    let mut keys = vec![
        base,
        base + gap,
        middle,
        under - gap,
        under,
        seat.head,
        seat.head + k,
    ];
    keys.extend(seat.cone.map(|cone| cone.rim()));
    let ends = section_ends(fastener, seat.head, shank_radius, d, base, &mut keys);
    keys.sort_by(f64::total_cmp);
    let mut levels = vec![bottom];
    for key in keys {
        let last = *levels.last().unwrap_or(&bottom);
        split(last, key, step, &mut levels);
    }
    let find = |height: f64| {
        let close = |value: &f64| (value - height).abs() <= 1e-9 * d.max(height.abs());
        levels.iter().position(close).ok_or(Finding::Settings)
    };
    let reach: Vec<usize> = levels
        .windows(2)
        .map(|pair| {
            let mid = (pair[0] + pair[1]) / 2.0;
            let section = ends.iter().find(|(end, _)| mid > *end);
            let radius = if mid > under {
                head_radius
            } else if let Some((_, radius)) = section {
                *radius
            } else if mid > base {
                thread_radius
            } else {
                outer
            };
            reach_of(radius)
        })
        .collect();
    Ok(Shape {
        axis: seat.axis,
        turn: seat.turn,
        cut: find(middle)?,
        low: find(base + gap)?,
        high: find(under - gap)?,
        base: find(base)?,
        head: find(under)?,
        hole: fastener.hole_diameter / 2.0,
        thread: thread_radius,
        engaged: seat.engaged,
        nut: seat.nut,
        cone: seat.cone,
        start: 0,
        divisions: divisions(settings, level),
        radii,
        levels,
        reach,
    })
}
