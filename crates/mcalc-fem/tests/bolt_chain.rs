// MCalc - crates/mcalc-fem/tests/bolt_chain.rs
// The bolt chain of a fastener type has the resiliences of VDI 2230 Blatt 1.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::calc::single::point::{point, Point};
use mcalc_core::project::Project;
use mcalc_fem::beam::{forces, Matrix};
use mcalc_fem::fem_bolts::{stiffnesses, BoltMode};

/// Bolting point of the tapped sample B1 of Blatt 1.
fn sample_point() -> Point {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("vdi-2230-1-b1.mcalc")).expect("sample file");
    point(&project.joint, 0).expect("bolting point")
}

/// Motion of the head along `place` under a unit load there, foot held.
fn head_motion(matrix: &Matrix, place: usize) -> f64 {
    let mut block = [[0.0; 7]; 6];
    for (row, line) in block.iter_mut().enumerate() {
        line[..6].copy_from_slice(&matrix[6 + row][6..12]);
        line[6] = if row == place { 1.0 } else { 0.0 };
    }
    for pivot in 0..6 {
        let top = block[pivot];
        for (row, line) in block.iter_mut().enumerate() {
            if row == pivot {
                continue;
            }
            let factor = line[pivot] / top[pivot];
            for (value, upper) in line.iter_mut().zip(top.iter()) {
                *value -= factor * upper;
            }
        }
    }
    block[place][6] / block[place][place]
}

#[test]
fn the_guideline_chain_has_delta_s_and_beta_s() {
    let point = sample_point();
    let pieces = point.resilience.pieces;
    let length = point.resilience.clamp_length;
    let (_, matrix) = stiffnesses(&point, length, BoltMode::Guideline, false);
    let axial = head_motion(&matrix, 1);
    let bending = head_motion(&matrix, 3);
    let near = |found: f64, wanted: f64| (found - wanted).abs() < 1e-6 * wanted;
    assert!(
        near(axial, pieces.resilience()),
        "{axial} {}",
        pieces.resilience()
    );
    assert!(
        near(bending, pieces.bending()),
        "{bending} {}",
        pieces.bending()
    );
}

#[test]
fn the_moment_runs_linearly_and_the_cylinder_carries_more() {
    // The head tilts and shifts against the held foot, as a bearing plate
    // does under a working load. The moment is linear along the bolt; its
    // two end values follow from the chain. The smooth cylinder of the
    // nominal diameter is stiffer in bending than the bolt of Blatt 1 and
    // takes a larger moment at both ends.
    let point = sample_point();
    let length = point.resilience.clamp_length;
    let mut motion = [0.0; 12];
    motion[9] = 1e-4;
    motion[8] = 2e-4;
    let ends = |mode: BoltMode| {
        let (_, matrix) = stiffnesses(&point, length, mode, false);
        let raised = forces(&matrix, &motion);
        // Moment along the bolt: minus the end moment at the foot, the end
        // moment at the head.
        (-raised[3], raised[9], raised[8])
    };
    let (foot, head, shear) = ends(BoltMode::Guideline);
    // Equilibrium about the foot: the end moments differ by the moment of
    // the transverse force at the head.
    let balance = (head - foot) + shear * length;
    assert!(
        balance.abs() < 1e-6 * foot.abs().max(head.abs()),
        "{balance}"
    );
    let (foot_cylinder, head_cylinder, _) = ends(BoltMode::CylinderEnds);
    assert!(foot_cylinder.abs() > foot.abs() && head_cylinder.abs() > head.abs());
}
