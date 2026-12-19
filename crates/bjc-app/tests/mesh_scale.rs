// BoltJointCheck - crates/bjc-app/tests/mesh_scale.rs
// Tests of the parts that set the colour scale of the FE mesh.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::ui::mesh_colors::{point_colors, Scale};
use bjc_app::ui::mesh_view::{Coloring, MeshShown, ScaleBasis};
use bjc_fem::surface::{Contact, Part, Surface};

/// Displacement of the body and of the bolt, in mm.
const BODY_MOVE: f32 = 0.02;
const BOLT_MOVE: f32 = 0.15;
const TOLERANCE: f64 = 1e-6;

/// One triangle of a body and one of a bolt, of equal area.
fn surface() -> Surface {
    let points = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 5.0],
        [1.0, 0.0, 5.0],
        [0.0, 1.0, 5.0],
    ];
    let moved = |index: usize| {
        let length = if index < 3 { BODY_MOVE } else { BOLT_MOVE };
        [0.0, length, 0.0]
    };
    let moves: Vec<[f32; 3]> = (0..points.len()).map(moved).collect();
    Surface {
        moves: [moves.clone(), moves],
        stresses: [vec![0.0; 6], vec![0.0; 6]],
        triangles: vec![[0, 1, 2], [3, 4, 5]],
        parts: vec![Part::Body(0), Part::Bolt(0)],
        contacts: [vec![Contact::None; 6], vec![Contact::None; 6]],
        rods: Vec::new(),
        points,
    }
}

/// Top of the scale and the parts that set it.
fn top(basis: ScaleBasis, bolts: bool) -> (f64, ScaleBasis) {
    let shown = MeshShown {
        on: true,
        coloring: Coloring::Displacement,
        step: 0,
        deformed: false,
        basis,
    };
    match point_colors(&surface(), shown, bolts).1 {
        Scale::Ramp { span, basis, .. } => (span[1], basis),
        other => panic!("no ramp: {other:?}"),
    }
}

fn assert_top(found: (f64, ScaleBasis), value: f32, basis: ScaleBasis) {
    assert!((found.0 - f64::from(value)).abs() < TOLERANCE, "{found:?}");
    assert_eq!(found.1, basis);
}

#[test]
fn bodies_keep_their_scale_whether_bolts_show_or_not() {
    assert_top(top(ScaleBasis::Plates, true), BODY_MOVE, ScaleBasis::Plates);
    assert_top(
        top(ScaleBasis::Plates, false),
        BODY_MOVE,
        ScaleBasis::Plates,
    );
}

#[test]
fn bolts_set_the_scale_when_chosen() {
    assert_top(top(ScaleBasis::Bolts, true), BOLT_MOVE, ScaleBasis::Bolts);
    assert_top(top(ScaleBasis::All, true), BOLT_MOVE, ScaleBasis::All);
}

#[test]
fn hidden_bolts_leave_the_scale_to_the_parts_shown() {
    assert_top(top(ScaleBasis::Bolts, false), BODY_MOVE, ScaleBasis::All);
}
