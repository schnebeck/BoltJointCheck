// BoltJointCheck - crates/bjc-fem/tests/common/valid.rs
// Test helper: random joints in the range the input checks accept.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(dead_code)]

use bjc_core::assembly::{Counterbore, JointKind};
use bjc_core::fastener::Fastener;
use bjc_core::material::Material;
use bjc_core::model::{Body, Joint, Layout, Pattern, ShapeKind};
use bjc_core::validate::{has_errors, validate, IssueKind, Section};

/// Linear congruential generator: the same seed gives the same joints.
pub struct Dice(pub u64);

impl Dice {
    pub fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// A value between the bounds with an even spread of its magnitude.
    pub fn decades(&mut self, low: f64, high: f64) -> f64 {
        low * (high / low).powf(self.unit())
    }

    pub fn pick(&mut self, count: usize) -> usize {
        ((self.unit() * count as f64) as usize).min(count - 1)
    }
}

fn body(shape: ShapeKind, sizes: [f64; 2], place: [f64; 2], thickness: f64) -> Body {
    Body {
        name: format!("B{:.0}", sizes[0]),
        shape,
        size_a: sizes[0],
        size_b: sizes[1],
        x: place[0],
        z: place[1],
        thickness,
        material: Material::steel(),
        adjoining: None,
        groove: None,
        temperature: bjc_core::model::ROOM_TEMPERATURE,
        modulus_hot: None,
        hot: Default::default(),
    }
}

/// The bodies: the first one sets the sizes, the others repeat it, differ
/// by a little or by much, lie beside it by a little, or change the shape.
fn bodies(dice: &mut Dice, extent: f64) -> Vec<Body> {
    let round = dice.pick(2) == 1;
    let ringed = round && dice.pick(2) == 1;
    let second = extent * dice.between(0.5, 1.2);
    let bore = extent * dice.between(0.25, 0.6);
    let count = [1, 2, 2, 2, 3, 3][dice.pick(6)];
    let mut list = Vec::new();
    for index in 0..count {
        let grow = match (index, dice.pick(6)) {
            (0, _) | (_, 0) | (_, 1) => 1.0,
            (_, 2) => 0.85,
            (_, 3) => 1.2,
            _ => 1.0 + dice.between(-0.01, 0.01),
        };
        let shift = match (index, dice.pick(5)) {
            (0, _) | (_, 0) | (_, 1) | (_, 2) => 0.0,
            (_, 3) => extent * dice.between(-0.03, 0.03),
            _ => extent * dice.between(-0.001, 0.001),
        };
        let other_shape = index > 0 && dice.pick(4) == 0;
        let shape = match (round, ringed, other_shape) {
            (false, _, false) | (true, _, true) => ShapeKind::Rectangle,
            (true, true, false) => ShapeKind::Ring,
            _ => ShapeKind::Disc,
        };
        let sizes = match shape {
            ShapeKind::Rectangle if round => [extent * grow, extent * grow],
            ShapeKind::Rectangle => [extent * grow, second * grow],
            ShapeKind::Disc => [extent.min(if round { extent } else { second }) * grow, 0.0],
            ShapeKind::Ring => [extent * grow, bore / grow],
        };
        let thickness = extent * dice.decades(0.005, 0.3);
        list.push(body(shape, sizes, [shift, 0.0], thickness));
    }
    list
}

/// Width of material the bolts of a body can use: the wall of a ring, the
/// shorter side or the diameter otherwise.
fn width(body: &Body) -> f64 {
    match body.shape {
        ShapeKind::Rectangle => body.size_a.min(body.size_b),
        ShapeKind::Disc => body.size_a,
        ShapeKind::Ring => (body.size_a - body.size_b) / 2.0,
    }
}

fn fastener(dice: &mut Dice, diameter: f64, stack: &[Body]) -> Fastener {
    let mut kind = Fastener::example();
    let hole = diameter * dice.between(1.05, 1.15);
    kind.diameter = diameter;
    kind.pitch = diameter / 8.0;
    kind.hole_diameter = hole;
    kind.head_diameter = hole * dice.between(1.12, 1.9);
    kind.nut.bearing_diameter = hole * dice.between(1.12, 1.9);
    kind.outer_diameter = 3.0 * hole;
    kind.base_diameter = 3.0 * hole;
    let top = stack.last().map_or(1.0, |last| last.thickness);
    let mut clamped: f64 = stack.iter().map(|part| part.thickness).sum();
    if dice.pick(4) == 0 {
        let depth = top * dice.between(0.2, 0.6);
        kind.counterbore = Some(Counterbore {
            depth,
            diameter: kind.head_diameter * dice.between(1.05, 1.4),
        });
        clamped -= depth;
    }
    kind.shank_length = 0.2 * clamped;
    kind.bolt_length = 1.2 * clamped;
    kind
}

/// One pattern around the anchor. Spacings start at holes that almost
/// touch; the anchor may lie close to an edge.
fn pattern(dice: &mut Dice, index: usize, anchor: [f64; 2], hole: f64, reach: f64) -> Pattern {
    let pitch = hole * (1.0 + dice.decades(0.1, 6.0));
    let angle = [0.0, 90.0, dice.between(0.0, 180.0)][dice.pick(3)];
    let layout = match dice.pick(4) {
        0 => Layout::Single,
        1 => Layout::Line {
            count: 2 + dice.pick(4),
            spacing: pitch,
            angle,
        },
        2 => Layout::Grid {
            count_x: 2 + dice.pick(2),
            count_z: 2 + dice.pick(2),
            spacing_x: pitch,
            spacing_z: pitch * dice.between(0.8, 1.5),
        },
        _ => Layout::Circle {
            count: 3 + dice.pick(8),
            diameter: 2.0 * reach * dice.between(0.3, 1.0),
            angle,
        },
    };
    let mut pattern = Pattern::single(&format!("S{}", index + 1), anchor[0], anchor[1]);
    pattern.fastener = index;
    pattern.layout = layout;
    pattern
}

/// A random joint; the input checks may still refuse it.
pub fn draft(dice: &mut Dice) -> Joint {
    let extent = dice.decades(30.0, 3000.0);
    let mut joint = Joint {
        bodies: bodies(dice, extent),
        fasteners: Vec::new(),
        ..Joint::default()
    };
    joint.assembly.joint_kind = JointKind::ALL[dice.pick(2)];
    let first = joint.bodies[0].clone();
    let narrow = joint.bodies.iter().map(width).fold(f64::MAX, f64::min);
    let diameter = narrow * dice.decades(0.04, 0.3);
    let types = 1 + usize::from(dice.pick(3) == 0);
    for index in 0..types {
        let size = diameter * [1.0, 0.6, 1.0, 1.5][if index == 0 { 0 } else { 1 + dice.pick(3) }];
        let kind = fastener(dice, size, &joint.bodies);
        let hole = kind.hole_diameter;
        joint.fasteners.push(kind);
        let ring = first.shape == ShapeKind::Ring;
        let middle = (first.size_a + first.size_b) / 4.0;
        // Rings carry circles about the centre or other patterns on the wall.
        let on_wall = ring && dice.pick(3) > 0;
        let reach = match (ring, on_wall) {
            (true, false) => middle,
            (true, true) => width(&first) / 2.0,
            _ => width(&first) / 2.0 - hole * (0.5 + dice.decades(0.1, 4.0)),
        };
        let turn = dice.between(0.0, std::f64::consts::TAU);
        let away = if on_wall { middle } else { 0.0 };
        let off = if ring {
            0.0
        } else {
            reach * dice.between(0.0, 1.0)
        };
        let anchor = [
            first.x + (away + off) * turn.cos(),
            first.z + (away + off) * turn.sin(),
        ];
        let mut row = pattern(dice, index, anchor, hole, reach.abs());
        if ring && !on_wall {
            row.x = first.x;
            row.z = first.z;
            let count = 3 + dice.pick(8);
            row.layout = Layout::Circle {
                count,
                diameter: 2.0 * middle,
                angle: dice.between(0.0, 90.0),
            };
        }
        joint.patterns.push(row);
    }
    joint
}

/// Whether the input checks let the mesher have the joint: no error and no
/// finding that holds the finite element run back. A single body counts,
/// the mesher has to mesh it as well.
pub fn accepted(joint: &Joint) -> bool {
    let issues = validate(joint);
    let holds = |kind: IssueKind| kind.section() == Section::Fem && kind != IssueKind::FemOneBody;
    !has_errors(&issues) && !issues.iter().any(|issue| holds(issue.kind))
}

/// The next joint the input checks accept, after at most `tries` drafts.
pub fn joint(dice: &mut Dice, tries: usize) -> Option<Joint> {
    (0..tries).map(|_| draft(dice)).find(accepted)
}
