// BoltJointCheck - crates/bjc-app/tests/sketch_labels.rs
// The names in the top view of the report stand free.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f32::consts::TAU;

use bjc_app::report::labels::{place, Frame, Label};

const PAGE: Frame = Frame {
    min: [0.0, 0.0],
    max: [170.0, 62.0],
};
const SIZE: [f32; 2] = [6.3, 3.0];

fn circle(center: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    let corner = |index: usize| {
        let (sine, cosine) = (TAU * index as f32 / 72.0).sin_cos();
        [center[0] + radius * cosine, center[1] + radius * sine]
    };
    (0..72).map(corner).collect()
}

/// A ring with `count` holes: outlines and labels.
fn ring(count: usize) -> (Vec<Vec<[f32; 2]>>, Vec<Label>) {
    let middle = [40.0, 31.0];
    let mut outlines = vec![circle(middle, 24.0), circle(middle, 16.5)];
    let mut labels = Vec::new();
    for index in 0..count {
        let (sine, cosine) = (TAU * index as f32 / count as f32).sin_cos();
        let center = [middle[0] + 20.0 * cosine, middle[1] + 20.0 * sine];
        outlines.push(circle(center, 2.5));
        labels.push(Label {
            center,
            radius: 2.5,
            away: [cosine, sine],
            size: SIZE,
        });
    }
    (outlines, labels)
}

#[test]
fn the_names_of_a_bolt_circle_touch_nothing() {
    let (outlines, labels) = ring(15);
    let frames = place(&labels, &outlines, &PAGE);
    let frames: Vec<Frame> = frames.into_iter().flatten().collect();
    assert_eq!(frames.len(), labels.len());
    for (index, frame) in frames.iter().enumerate() {
        for other in &frames[index + 1..] {
            assert!(!frame.overlaps(other), "{frame:?} {other:?}");
        }
        for outline in &outlines {
            for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                assert!(!frame.meets(*a, *b), "name {index} on a line");
            }
        }
    }
}

#[test]
fn a_crowded_sketch_leaves_out_names_without_room() {
    let (outlines, labels) = ring(60);
    let frames = place(&labels, &outlines, &PAGE);
    assert_eq!(frames.len(), 60);
    for (frame, label) in frames.iter().zip(&labels) {
        let Some(frame) = frame else { continue };
        let own = frame.way_to(label);
        let foreign = labels.iter().any(|other| frame.way_to(other) < own);
        assert!(!foreign, "{frame:?} stands at a foreign mark");
    }
    let shown: Vec<Frame> = frames.into_iter().flatten().collect();
    assert!((15..60).contains(&shown.len()), "{} names", shown.len());
    for (index, frame) in shown.iter().enumerate() {
        let mut others = shown[index + 1..].iter();
        assert!(!others.any(|other| frame.overlaps(other)), "{frame:?}");
    }
}

#[test]
fn a_load_on_a_bolt_keeps_its_name() {
    let mark = |radius: f32| Label {
        center: [50.0, 30.0],
        radius,
        away: [1.0, -1.0],
        size: [4.0, 2.5],
    };
    let outlines = [circle([50.0, 30.0], 8.0), circle([50.0, 30.0], 2.0)];
    let frames = place(&[mark(8.0), mark(2.0)], &outlines, &PAGE);
    assert!(frames.iter().all(Option::is_some), "{frames:?}");
}

#[test]
fn a_line_through_a_frame_meets_it() {
    let frame = Frame {
        min: [0.0, 0.0],
        max: [2.0, 1.0],
    };
    assert!(frame.meets([-1.0, 0.5], [3.0, 0.5]));
    assert!(frame.meets([0.5, 0.5], [0.6, 0.5]));
    assert!(!frame.meets([-1.0, 2.0], [3.0, 2.0]));
    assert!(!frame.meets([3.0, 0.0], [3.0, 1.0]));
}
