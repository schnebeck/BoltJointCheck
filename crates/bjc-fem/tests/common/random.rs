// BoltJointCheck - crates/bjc-fem/tests/common/random.rs
// Test helper: random joints from a fixed seed.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{Counterbore, JointKind};
use bjc_core::material::Material;
use bjc_core::model::{Body, Joint, Layout, Pattern, ShapeKind};

/// Linear congruential generator with a fixed seed: the cases are the same
/// in every run.
pub struct Dice(pub u64);

impl Dice {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    fn pick(&mut self, count: usize) -> usize {
        ((self.unit() * count as f64) as usize).min(count - 1)
    }
}

fn body(shape: ShapeKind, sizes: [f64; 2], thickness: f64) -> Body {
    Body {
        name: "body".to_string(),
        shape,
        size_a: sizes[0],
        size_b: sizes[1],
        x: 0.0,
        z: 0.0,
        thickness,
        material: Material::steel(),
        adjoining: None,
        groove: None,
        temperature: bjc_core::model::ROOM_TEMPERATURE,
        modulus_hot: None,
        hot: Default::default(),
    }
}

/// A joint of two or three bodies with one pattern. The sizes span two
/// orders of magnitude; one case in eight carries a size that cannot work.
pub fn joint(case: usize, dice: &mut Dice) -> Joint {
    let scale = 10.0_f64.powf(dice.between(0.0, 2.0));
    let shape = ShapeKind::ALL[dice.pick(3)];
    let first = dice.between(60.0, 140.0) * scale;
    let second = match shape {
        ShapeKind::Ring => first * dice.between(0.3, 0.6),
        _ => dice.between(60.0, 140.0) * scale,
    };
    let reach = match shape {
        ShapeKind::Rectangle => first.min(second) / 2.0,
        ShapeKind::Disc => first / 2.0,
        ShapeKind::Ring => (first + second) / 4.0,
    };
    let wall = match shape {
        ShapeKind::Ring => (first - second) / 2.0,
        _ => reach,
    };
    let mut joint = Joint::default();
    for _ in 0..2 + dice.pick(2) {
        let grow = [1.0, 1.0, 0.85, 1.2][dice.pick(4)];
        let sizes = match shape {
            ShapeKind::Ring => [first * grow, second / grow],
            _ => [first * grow, second * grow],
        };
        joint
            .bodies
            .push(body(shape, sizes, dice.between(5.0, 30.0) * scale));
    }
    let diameter = wall * dice.between(0.08, 0.2);
    let kind = &mut joint.fasteners[0];
    kind.diameter = diameter;
    kind.hole_diameter = 1.1 * diameter;
    kind.head_diameter = dice.between(1.5, 2.0) * diameter;
    kind.nut.bearing_diameter = dice.between(1.5, 2.0) * diameter;
    kind.bolt_length = dice.between(20.0, 80.0) * scale;
    if dice.pick(4) == 0 {
        let depth = joint.bodies.last().map_or(1.0, |last| last.thickness) * dice.between(0.2, 0.5);
        kind.counterbore = Some(Counterbore {
            depth,
            diameter: 2.4 * diameter,
        });
    }
    joint.assembly.joint_kind = JointKind::ALL[dice.pick(2)];
    let spacing = dice.between(3.0, 5.0) * diameter;
    let ringed = matches!(shape, ShapeKind::Ring);
    let (layout, start) = match case % 4 {
        0 => (
            Layout::Single,
            if ringed { [reach, 0.0] } else { [0.0, 0.0] },
        ),
        1 => (
            Layout::Line {
                count: 2 + dice.pick(3),
                spacing,
                angle: if ringed { 90.0 } else { 0.0 },
            },
            if ringed {
                [reach, -spacing]
            } else {
                [-spacing, 0.0]
            },
        ),
        2 => (
            Layout::Grid {
                count_x: 2,
                count_z: 2 + dice.pick(2),
                spacing_x: spacing,
                spacing_z: spacing,
            },
            if ringed {
                [reach - spacing / 2.0, -spacing]
            } else {
                [-spacing / 2.0, -spacing]
            },
        ),
        _ => (
            Layout::Circle {
                count: 3 + dice.pick(6),
                diameter: 2.0 * (if ringed { reach } else { 0.6 * reach }),
                angle: dice.between(0.0, 90.0),
            },
            [0.0, 0.0],
        ),
    };
    let mut pattern = Pattern::single("S", start[0], start[1]);
    pattern.layout = layout;
    joint.patterns.push(pattern);
    match case % 16 {
        7 => joint.bodies[0].thickness = 0.0,
        15 => joint.fasteners[0].head_diameter = joint.fasteners[0].hole_diameter,
        11 => joint.patterns[0].x += 3.0 * reach,
        3 => joint.bodies[1].size_a = f64::NAN,
        _ => {}
    }
    joint
}
