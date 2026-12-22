// BoltJointCheck - crates/bjc-core/src/examples.rs
// Joints that the program starts with and that the tests build on.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::assembly::{Assembly, JointKind};
use crate::fastener::Fastener;
use crate::material::Material;
use crate::model::{Body, Joint, Layout, Load, Pattern, ShapeKind};

fn block(name: &str, size: [f64; 2], thickness: f64) -> Body {
    Body {
        name: name.to_string(),
        shape: ShapeKind::Rectangle,
        size_a: size[0],
        size_b: size[1],
        x: 0.0,
        z: 0.0,
        thickness,
        material: Material::steel(),
        adjoining: None,
        groove: None,
        temperature: crate::model::ROOM_TEMPERATURE,
        modulus_hot: None,
        hot: Default::default(),
    }
}

impl Joint {
    /// Two plates held by four bolts under an eccentric load.
    pub fn example() -> Joint {
        let size = [120.0, 200.0];
        let bolt = |index: usize, x: f64, z: f64| Pattern::single(&format!("S{index}"), x, z);
        Joint {
            bodies: vec![block("P1", size, 20.0), block("P2", size, 15.0)],
            fasteners: vec![Fastener::example()],
            patterns: vec![
                bolt(1, -40.0, -75.0),
                bolt(2, -40.0, 75.0),
                bolt(3, 40.0, 75.0),
                bolt(4, 40.0, -75.0),
            ],
            loads: vec![Load {
                name: "L1".to_string(),
                point: [0.0, 60.0, 120.0],
                force: [3000.0, 8000.0, 0.0],
                moment: [0.0, 0.0, 0.0],
                plate_pressure: false,
            }],
            assembly: Assembly::example(),
            fem: Default::default(),
        }
    }

    /// A bar on a base, held by a row of four tapped thread joints and
    /// pulled at its end.
    pub fn example_row() -> Joint {
        let row = Pattern {
            name: "S".to_string(),
            x: 0.0,
            z: -37.5,
            fastener: 0,
            layout: Layout::Line {
                count: 4,
                spacing: 25.0,
                angle: 90.0,
            },
        };
        Joint {
            bodies: vec![
                block("P1", [40.0, 140.0], 30.0),
                block("P2", [40.0, 100.0], 50.0),
            ],
            fasteners: vec![Fastener {
                bolt_length: 70.0,
                ..Fastener::example()
            }],
            patterns: vec![row],
            loads: vec![Load {
                name: "L1".to_string(),
                point: [0.0, 50.0, 50.0],
                force: [0.0, 6000.0, 0.0],
                moment: [0.0, 0.0, 0.0],
                plate_pressure: false,
            }],
            fem: Default::default(),
            assembly: Assembly {
                joint_kind: JointKind::Tapped,
                bedding_height: 40.0,
                ..Assembly::example()
            },
        }
    }
}
