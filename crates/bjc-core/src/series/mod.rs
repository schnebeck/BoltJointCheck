// BoltJointCheck - crates/bjc-core/src/series/mod.rs
// The joint with one value changed, for a series of variants.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A series changes one value of the joint in steps. Every variant starts
//! from the joint of the user, so the order of the steps does not matter.
//! What hangs on the value follows it only where `Follow` says so; with
//! the present value the joint stays exactly as it is.

mod follow;
pub mod range;

use crate::model::{Joint, Layout, ShapeKind};

pub use follow::{adjustable_bolts, Follow};

const PERCENT: f64 = 100.0;
const TOLERANCE: f64 = 1e-9;

/// The values that a series can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Thickness,
    /// Extent in x or outer diameter of a body.
    SizeA,
    /// Extent in z of a rectangular body.
    SizeB,
    BoltCircle,
    /// Spacing of a line of bolts.
    Spacing,
    SpacingX,
    SpacingZ,
    /// Number of bolts in a line or on a circle.
    Count,
    CountX,
    CountZ,
    /// All loads in percent of the present ones.
    AllLoads,
    /// One load in percent of the present one.
    OneLoad,
    FrictionInterface,
    FrictionThread,
    FrictionHead,
    TighteningFactor,
    /// Utilization of the proof stress during tightening.
    Utilization,
}

/// One value of the joint: its kind and the place of the body, the pattern,
/// the load or the fastener type that has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Quantity {
    pub kind: Kind,
    pub index: usize,
}

impl Kind {
    pub const ALL: [Kind; 17] = [
        Kind::Thickness,
        Kind::SizeA,
        Kind::SizeB,
        Kind::BoltCircle,
        Kind::Spacing,
        Kind::SpacingX,
        Kind::SpacingZ,
        Kind::Count,
        Kind::CountX,
        Kind::CountZ,
        Kind::AllLoads,
        Kind::OneLoad,
        Kind::FrictionInterface,
        Kind::FrictionThread,
        Kind::FrictionHead,
        Kind::TighteningFactor,
        Kind::Utilization,
    ];

    /// Whether the value counts bolts.
    pub fn whole(self) -> bool {
        matches!(self, Kind::Count | Kind::CountX | Kind::CountZ)
    }

    /// Whether the value is a share of the present loads.
    pub fn percent(self) -> bool {
        matches!(self, Kind::AllLoads | Kind::OneLoad)
    }

    /// Whether the value is a length in mm.
    pub fn length(self) -> bool {
        use Kind::{BoltCircle, SizeA, SizeB, Spacing, SpacingX, SpacingZ, Thickness};
        matches!(
            self,
            Thickness | SizeA | SizeB | BoltCircle | Spacing | SpacingX | SpacingZ
        )
    }

    /// Whether the value moves the bolts of a line or a grid against its
    /// reference point, which is the first bolt.
    pub fn grows_layout(self, joint: &Joint, index: usize) -> bool {
        use Kind::{Count, CountX, CountZ, Spacing, SpacingX, SpacingZ};
        let circle = joint
            .patterns
            .get(index)
            .is_some_and(|row| matches!(row.layout, Layout::Circle { .. }));
        matches!(
            self,
            Count | CountX | CountZ | Spacing | SpacingX | SpacingZ
        ) && !circle
    }

    /// The places in the joint that have a value of this kind.
    pub fn places(self, joint: &Joint) -> Vec<usize> {
        let most = [
            1,
            joint.bodies.len(),
            joint.patterns.len(),
            joint.loads.len(),
            joint.fasteners.len(),
        ];
        let most = most.into_iter().max().unwrap_or(1);
        let has = |index: &usize| {
            Quantity {
                kind: self,
                index: *index,
            }
            .value(joint)
            .is_some()
        };
        (0..most).filter(has).collect()
    }
}

/// Where the layout keeps the value, as a length or as a number of bolts.
enum Slot<'a> {
    Length(&'a mut f64),
    Number(&'a mut usize),
}

fn layout_slot(kind: Kind, layout: &mut Layout) -> Option<Slot<'_>> {
    match (kind, layout) {
        (Kind::BoltCircle, Layout::Circle { diameter, .. }) => Some(Slot::Length(diameter)),
        (Kind::Spacing, Layout::Line { spacing, .. }) => Some(Slot::Length(spacing)),
        (Kind::SpacingX, Layout::Grid { spacing_x, .. }) => Some(Slot::Length(spacing_x)),
        (Kind::SpacingZ, Layout::Grid { spacing_z, .. }) => Some(Slot::Length(spacing_z)),
        (Kind::Count, Layout::Line { count, .. } | Layout::Circle { count, .. }) => {
            Some(Slot::Number(count))
        }
        (Kind::CountX, Layout::Grid { count_x, .. }) => Some(Slot::Number(count_x)),
        (Kind::CountZ, Layout::Grid { count_z, .. }) => Some(Slot::Number(count_z)),
        _ => None,
    }
}

impl Quantity {
    /// The value in the joint; none where the joint has no such value.
    pub fn value(self, joint: &Joint) -> Option<f64> {
        let body = joint.bodies.get(self.index);
        let used = joint.used_fasteners().contains(&self.index);
        let bolt = joint.fasteners.get(self.index).filter(|_| used);
        match self.kind {
            Kind::Thickness => body.map(|body| body.thickness),
            Kind::SizeA => body.map(|body| body.size_a),
            Kind::SizeB => body
                .filter(|body| body.shape == ShapeKind::Rectangle)
                .map(|body| body.size_b),
            Kind::AllLoads => (self.index == 0 && !joint.loads.is_empty()).then_some(PERCENT),
            Kind::OneLoad => joint.loads.get(self.index).map(|_| PERCENT),
            Kind::FrictionInterface => {
                (self.index == 0).then_some(joint.assembly.friction_interface)
            }
            Kind::FrictionThread => bolt.map(|bolt| bolt.friction_thread),
            Kind::FrictionHead => bolt.map(|bolt| bolt.friction_head),
            Kind::TighteningFactor => bolt.map(|bolt| bolt.tightening_factor),
            // Tightening beyond the yield point sets the stress itself.
            Kind::Utilization => bolt
                .filter(|bolt| bolt.beyond_yield.is_none())
                .map(|bolt| bolt.utilization),
            _ => {
                let mut layout = joint.patterns.get(self.index)?.layout.clone();
                match layout_slot(self.kind, &mut layout)? {
                    Slot::Length(length) => Some(*length),
                    Slot::Number(count) => Some(*count as f64),
                }
            }
        }
    }

    /// The joint with the value in place of its own; none where it has no
    /// such value.
    pub fn applied(self, joint: &Joint, value: f64, follow: Follow) -> Option<Joint> {
        let present = self.value(joint)?;
        let mut found = joint.clone();
        if (present - value).abs() <= TOLERANCE {
            return Some(found);
        }
        self.set(&mut found, value)?;
        follow::adjust(self, joint, &mut found, follow);
        Some(found)
    }

    fn set(self, joint: &mut Joint, value: f64) -> Option<()> {
        let index = self.index;
        match self.kind {
            Kind::Thickness => joint.bodies.get_mut(index)?.thickness = value,
            Kind::SizeA => joint.bodies.get_mut(index)?.size_a = value,
            Kind::SizeB => joint.bodies.get_mut(index)?.size_b = value,
            Kind::AllLoads | Kind::OneLoad => {
                let all = self.kind == Kind::AllLoads;
                let chosen = |place: &usize| all || *place == index;
                let loads = joint.loads.iter_mut().enumerate();
                for (_, load) in loads.filter(|(place, _)| chosen(place)) {
                    let parts = load.force.iter_mut().chain(&mut load.moment);
                    parts.for_each(|part| *part *= value / PERCENT);
                }
            }
            Kind::FrictionInterface => joint.assembly.friction_interface = value,
            Kind::FrictionThread => joint.fasteners.get_mut(index)?.friction_thread = value,
            Kind::FrictionHead => joint.fasteners.get_mut(index)?.friction_head = value,
            Kind::TighteningFactor => joint.fasteners.get_mut(index)?.tightening_factor = value,
            Kind::Utilization => joint.fasteners.get_mut(index)?.utilization = value,
            _ => match layout_slot(self.kind, &mut joint.patterns.get_mut(index)?.layout)? {
                Slot::Length(length) => *length = value,
                Slot::Number(count) => *count = value.round().max(1.0) as usize,
            },
        }
        Some(())
    }
}
