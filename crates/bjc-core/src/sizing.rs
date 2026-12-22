// BoltJointCheck - crates/bjc-core/src/sizing.rs
// The joint with another bolt size and strength class.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every bolt of the joint takes the size and the class; parts, loads,
//! friction and tightening stay. What depends on the size follows it:
//!
//! - thread: the coarse pitch;
//! - head, hole, nut and washers: the sizes of the standards;
//! - counterbore: in proportion to the bearing diameter of the head;
//! - bolt length: the shortest standard length that fills the nut with full
//!   thread, or that keeps the ratio of engaged length to d in a tapped
//!   body, as far as the body is deep enough;
//! - shank: a standard thread is longer by twice the difference of the
//!   diameters, the shank takes the rest.
//!
//! A bolt that is no standard bolt keeps its size, since no rule says how
//! its shank, bore or fit would change.

use crate::calc::single::resilience::clamp_length;
use crate::data::thread;
use crate::fastener::Fastener;
use crate::fittings::NutClass;
use crate::model::Joint;
use crate::strength_class::StrengthClass;

/// Nominal lengths of DIN EN ISO 4762, Table 1, in mm.
const LENGTHS: [f64; 36] = [
    2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0,
    60.0, 65.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0, 140.0, 150.0, 160.0, 180.0, 200.0,
    220.0, 240.0, 260.0, 280.0, 300.0,
];
/// Largest incomplete thread at the end of the bolt, in pitches, DIN EN ISO
/// 4762, Figure 1.
const INCOMPLETE_PITCHES: f64 = 2.0;
/// Growth of the thread length of a standard bolt over that of d.
const THREAD_GROWTH: f64 = 2.0;
const TOLERANCE: f64 = 1e-6;

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOLERANCE
}

/// Whether the bolt is a standard bolt whose sizes follow from d.
pub fn standard_bolt(fastener: &Fastener) -> bool {
    let special = fastener.fitted
        || fastener.bore.is_some()
        || fastener.chamfer.is_some()
        || fastener.interface_bearing.is_some()
        || !fastener.shank_sections.is_empty();
    !special
}

/// Whether every bolt in use can take another size.
pub fn resizable(joint: &Joint) -> bool {
    let used = joint.used_fasteners();
    let known = used.iter().filter_map(|index| joint.fasteners.get(*index));
    !used.is_empty() && known.clone().count() == used.len() && known.clone().all(standard_bolt)
}

/// Whether the standards give every bolt in use its sizes for the nominal
/// diameter.
pub fn has_sizes(joint: &Joint, diameter: f64) -> bool {
    let known = |kind: &Fastener| {
        let mut twin = kind.clone();
        twin.diameter = diameter;
        twin.standard_sizes().is_some()
    };
    let used = joint.used_fasteners();
    let mut kinds = used.iter().filter_map(|index| joint.fasteners.get(*index));
    kinds.all(known)
}

/// The shortest standard length from `least` on; above the longest one
/// `least` itself.
pub(crate) fn length_from(least: f64) -> f64 {
    let fits = |length: &f64| *length >= least - TOLERANCE;
    LENGTHS.into_iter().find(fits).unwrap_or(least)
}

/// The longest standard length up to `most`, if there is one.
pub(crate) fn length_up_to(most: f64) -> Option<f64> {
    let fits = |length: &f64| *length <= most + TOLERANCE;
    LENGTHS.into_iter().rev().find(fits)
}

/// The length of the resized bolt `after`, which was `before`.
fn bolt_length(joint: &Joint, before: &Fastener, after: &Fastener) -> f64 {
    // What the head adds to the nominal length of a countersunk screw.
    let head = after.bolt_length - after.length_below_bearing();
    let base = clamp_length(joint, after) + head;
    if joint.assembly.has_nut() {
        let incomplete = INCOMPLETE_PITCHES * after.pitch;
        return length_from(base + after.nut_height() + incomplete);
    }
    let engaged = before.length_below_bearing() - clamp_length(joint, before);
    let wanted = length_from(base + engaged * after.diameter / before.diameter);
    let depth = joint.bodies.first().map_or(0.0, |body| body.thickness);
    let deepest = base + depth;
    if wanted <= deepest + TOLERANCE {
        return wanted;
    }
    length_up_to(deepest)
        .filter(|length| *length > base)
        .unwrap_or(deepest)
}

/// The bolt type with the nominal diameter `diameter`; none without
/// standard sizes for it.
fn resized(joint: &Joint, before: &Fastener, diameter: f64) -> Option<Fastener> {
    let mut after = before.clone();
    after.diameter = diameter;
    after.pitch = thread::coarse(diameter)?.pitch;
    if !after.apply_standard_sizes() {
        return None;
    }
    if let Some(bore) = &mut after.counterbore {
        let ratio = after.head_diameter / before.head_diameter;
        bore.depth *= ratio;
        bore.diameter *= ratio;
    }
    after.bolt_length = bolt_length(joint, before, &after);
    if before.shank_length > 0.0 {
        let longer = after.bolt_length - before.bolt_length;
        let thread = THREAD_GROWTH * (diameter - before.diameter);
        let most = clamp_length(joint, &after);
        after.shank_length = (before.shank_length + longer - thread).clamp(0.0, most);
    }
    Some(after)
}

/// The joint with all bolts of the size and the class. A bolt that has
/// the size already keeps all its sizes; the nut takes the lowest class
/// that carries the bolt if its own does not. None where a bolt cannot
/// take the size.
pub fn with_bolts(joint: &Joint, diameter: f64, class: StrengthClass) -> Option<Joint> {
    let mut found = joint.clone();
    for index in joint.used_fasteners() {
        let before = joint.fasteners.get(index)?;
        let mut after = if same(before.diameter, diameter) {
            before.clone()
        } else if standard_bolt(before) {
            resized(joint, before, diameter)?
        } else {
            return None;
        };
        if after.strength != class {
            after.set_strength(class);
        }
        if !after.nut.carries(class) {
            after.nut.class = NutClass::matching(class);
        }
        found.fasteners[index] = after;
    }
    Some(found)
}

/// Sizes that the bolt standard puts in brackets as not preferred, DIN EN
/// ISO 4014.
const IN_BETWEEN: [f64; 11] = [
    3.5, 7.0, 14.0, 18.0, 22.0, 27.0, 33.0, 39.0, 45.0, 52.0, 60.0,
];

/// Whether the bolt standard prefers the nominal diameter.
pub fn preferred(diameter: f64) -> bool {
    !IN_BETWEEN.iter().any(|size| same(*size, diameter))
}

/// The classes and materials that stand beside `class` in a choice: those
/// of the same kind of bolt.
pub fn family(class: StrengthClass) -> Vec<StrengthClass> {
    let kind = |class: StrengthClass| {
        let name = class.designation();
        match (class.number(), class.stainless()) {
            (Some(_), _) => "material",
            (None, None) => "steel",
            (None, Some(_)) => &name[..2],
        }
    };
    let wanted = kind(class);
    let all = StrengthClass::ALL.into_iter();
    all.filter(|other| kind(*other) == wanted).collect()
}

/// Whether the joint has all its bolts of this size and class.
pub fn has_bolts(joint: &Joint, diameter: f64, class: StrengthClass) -> bool {
    let used = joint.used_fasteners();
    let mut known = used.iter().filter_map(|index| joint.fasteners.get(*index));
    known.all(|kind| same(kind.diameter, diameter) && kind.strength == class)
}
