// BoltJointCheck - crates/bjc-app/tests/joint_diagram.rs
// The joint diagram stays on its panel and carries the forces to scale.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::joint_diagram::{drawing, Drawing, Ink, Panel, PANEL};
use bjc_core::calc::single::diagram::{diagrams, JointDiagram};
use bjc_core::project::Project;

const SAMPLES: [&str; 6] = [
    include_str!("../../../samples/bolt-pattern.bjc"),
    include_str!("../../../samples/flange-circle.bjc"),
    include_str!("../../../samples/vdi-2230-1-b1.bjc"),
    include_str!("../../../samples/vdi-2230-1-b2.bjc"),
    include_str!("../../../samples/vdi-2230-1-b3.bjc"),
    include_str!("../../../samples/vdi-2230-1-b5.bjc"),
];

/// Height of the words of a line, as in the drawing.
const LINE: f32 = 4.2;

fn diagram(text: &str) -> JointDiagram {
    let joint = Project::from_text(text).expect("sample").joint;
    diagrams(&joint).remove(0)
}

fn assert_on_panel(drawing: &Drawing) {
    for panel in &drawing.panels {
        let ends = panel.strokes.iter().flat_map(|line| [line.from, line.to]);
        for at in ends.chain(panel.words.iter().map(|word| word.at)) {
            for axis in [0, 1] {
                assert!((0.0..=PANEL[axis]).contains(&at[axis]), "{at:?}");
            }
        }
    }
}

/// Length of the thick upright bar of the colour `ink`.
fn bar(panel: &Panel, ink: Ink) -> f32 {
    let thickest = panel.strokes.iter().filter(|line| line.ink == ink);
    let upright = thickest.filter(|line| line.width > 2.0 && line.from[0] == line.to[0]);
    upright.map(|line| (line.to[1] - line.from[1]).abs()).sum()
}

#[test]
fn every_sample_stays_on_its_panels() {
    for text in SAMPLES {
        assert_on_panel(&drawing(&diagram(text)).expect("drawing"));
    }
}

#[test]
fn names_of_equal_forces_do_not_cover_each_other() {
    let mut equal = diagram(SAMPLES[0]);
    equal.required = equal.smallest.preload;
    equal.smallest.relieved = 0.0;
    let drawn = drawing(&equal).expect("drawing");
    assert_on_panel(&drawn);
    let names = drawn.panels[0]
        .words
        .iter()
        .filter(|word| word.at[0] > 50.0);
    let mut heights: Vec<f32> = names.map(|word| word.at[1]).collect();
    heights.sort_by(f32::total_cmp);
    assert_eq!(heights.len(), 3);
    for pair in heights.windows(2) {
        assert!(pair[1] - pair[0] > 0.99 * LINE, "{heights:?}");
    }
}

#[test]
fn the_bar_shows_both_shares_of_the_axial_load_to_scale() {
    let diagram = diagram(SAMPLES[2]);
    let drawn = drawing(&diagram).expect("drawing");
    let states = [&diagram.smallest, &diagram.largest];
    for (panel, state) in drawn.panels.iter().zip(states) {
        let shares = f64::from(bar(panel, Ink::Bolt) / bar(panel, Ink::Parts));
        let expected = state.additional / state.relieved;
        assert!((shares - expected).abs() < 0.02 * expected, "{shares}");
    }
}

#[test]
fn a_pressing_load_and_a_lifted_interface_stay_on_the_panel() {
    let mut pressed = diagram(SAMPLES[2]);
    pressed.smallest.relieved *= -1.0;
    pressed.smallest.additional *= -1.0;
    assert_on_panel(&drawing(&pressed).expect("drawing"));
    let mut lifted = diagram(SAMPLES[2]);
    lifted.smallest.relieved = 1.5 * lifted.smallest.preload;
    assert!(lifted.smallest.clamp() < 0.0);
    assert_on_panel(&drawing(&lifted).expect("drawing"));
}

/// Example B4 tightens beyond the yield point: its preload drops under the
/// first loading, which the straight lines do not show.
#[test]
fn a_bolt_beyond_the_yield_point_has_no_diagram() {
    let text = include_str!("../../../samples/vdi-2230-1-b4.bjc");
    let joint = Project::from_text(text).expect("sample").joint;
    assert!(diagrams(&joint).is_empty());
}

#[test]
fn nothing_is_drawn_without_a_preload() {
    let mut loose = diagram(SAMPLES[0]);
    loose.smallest.preload = 0.0;
    assert!(drawing(&loose).is_none());
}
