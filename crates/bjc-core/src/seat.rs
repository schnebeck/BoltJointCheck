// BoltJointCheck - crates/bjc-core/src/seat.rs
// Seat of the head in the top body: on the face, in a counterbore or in a countersink.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The seat is no value of its own: it follows from the head kind and the
//! counterbore of the fastener type. Choosing a seat for a bolt pattern
//! changes the type of the pattern, so that every bolt of a type keeps
//! one head and one hole. A type that other patterns share is copied
//! first; a type that already has the wanted seat and otherwise the same
//! values is chosen instead of a new copy.

use crate::assembly::{Counterbore, HeadKind};
use crate::countersunk::Countersunk;
use crate::fastener::Fastener;
use crate::model::Joint;

/// Depth and diameter over d_W that a counterbore starts with.
pub const COUNTERBORE_DEPTH: f64 = 0.7;
pub const COUNTERBORE_DIAMETER: f64 = 1.2;
/// Nominal diameter whose countersink stands for the others outside the tables.
const SCALED_FROM: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    /// The head bears on the upper face of the top body.
    Face,
    /// A cylindrical counterbore takes the head.
    Counterbore,
    /// A countersunk head bears in a 90 degree countersink.
    Countersink,
}

impl Seat {
    pub const ALL: [Seat; 3] = [Seat::Face, Seat::Counterbore, Seat::Countersink];

    /// The seat of the fastener type.
    pub fn of(fastener: &Fastener) -> Seat {
        if fastener.head_kind == HeadKind::Countersunk {
            Seat::Countersink
        } else if fastener.counterbore.is_some() {
            Seat::Counterbore
        } else {
            Seat::Face
        }
    }
}

/// A counterbore that fits a head of the bearing diameter `head`.
pub fn counterbore_for(head: f64) -> Counterbore {
    Counterbore {
        depth: COUNTERBORE_DEPTH * head,
        diameter: COUNTERBORE_DIAMETER * head,
    }
}

/// Head and countersink of a countersunk head of the nominal diameter
/// `d`: the standard sizes, outside the tables those of M10 scaled by d.
pub fn countersink_for(d: f64) -> Option<Countersunk> {
    if let Some(head) = Countersunk::standard(d) {
        return Some(head);
    }
    let base = Countersunk::standard(SCALED_FROM)?;
    let scale = d / SCALED_FROM;
    Some(Countersunk {
        head_theoretical: base.head_theoretical * scale,
        head_max: base.head_max * scale,
        head_min: base.head_min * scale,
        head_height: base.head_height * scale,
        transition: base.transition * scale,
        sink_diameter: base.sink_diameter * scale,
        sink_depth: base.sink_depth * scale,
        angle: base.angle,
    })
}

/// Gives the fastener type the seat. A countersunk head that leaves the
/// countersink becomes a hexagon head on the face or a socket head in the
/// counterbore, with the bearing diameter of its standard where there is
/// one.
pub fn set_seat(fastener: &mut Fastener, seat: Seat) {
    if Seat::of(fastener) == seat {
        return;
    }
    let was_countersunk = fastener.head_kind == HeadKind::Countersunk;
    match seat {
        Seat::Face | Seat::Counterbore => {
            if was_countersunk {
                fastener.head_kind = match seat {
                    Seat::Face => HeadKind::Hexagon,
                    _ => HeadKind::Socket,
                };
                fastener.countersunk = None;
                if let Some((bearing, _)) = fastener.standard_sizes() {
                    fastener.head_diameter = bearing;
                }
            }
            fastener.counterbore = match seat {
                Seat::Counterbore => Some(counterbore_for(fastener.head_diameter)),
                _ => None,
            };
        }
        Seat::Countersink => {
            fastener.head_kind = HeadKind::Countersunk;
            fastener.countersunk = countersink_for(fastener.diameter);
            fastener.counterbore = None;
            fastener.washer_head = None;
        }
    }
}

/// Whether two types agree in everything but their names.
fn same_values(a: &Fastener, b: &Fastener) -> bool {
    let renamed = Fastener {
        name: a.name.clone(),
        ..b.clone()
    };
    *a == renamed
}

/// Gives the bolt pattern `index` the seat: it keeps its type if that has
/// the seat, takes another type with the seat and otherwise the same
/// values, changes its type if no other pattern uses it, or gets a copy of
/// its type with the seat. Returns whether the joint changed.
pub fn seat_pattern(joint: &mut Joint, index: usize, seat: Seat) -> bool {
    let Some(current) = joint.patterns.get(index).map(|pattern| pattern.fastener) else {
        return false;
    };
    let Some(kind) = joint.fasteners.get(current) else {
        return false;
    };
    if Seat::of(kind) == seat {
        return false;
    }
    let mut wanted = kind.clone();
    set_seat(&mut wanted, seat);
    let twin = (0..joint.fasteners.len())
        .filter(|other| *other != current)
        .find(|other| same_values(&joint.fasteners[*other], &wanted));
    if let Some(twin) = twin {
        joint.patterns[index].fastener = twin;
        return true;
    }
    let shared = joint
        .patterns
        .iter()
        .enumerate()
        .any(|(other, pattern)| other != index && pattern.fastener == current);
    if !shared {
        joint.fasteners[current] = wanted;
        return true;
    }
    let Some(copy) = joint.copy_fastener(current) else {
        return false;
    };
    let name = joint.fasteners[copy].name.clone();
    joint.fasteners[copy] = Fastener { name, ..wanted };
    joint.patterns[index].fastener = copy;
    true
}
