// BoltJointCheck - crates/bjc-fem/tests/weld.rs
// Tests for joining loops that run close to each other.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::outline::{circle, rectangle, Point};
use bjc_fem::weld::{weld, Class, Loop};
use bjc_fem::weld_near::foot;

const REACH: f64 = 0.4;
const HALF: f64 = 10.0;

fn square(half: f64) -> Vec<Point> {
    rectangle([0.0, 0.0], [half, half])
}

fn made(points: Vec<Point>, class: Class, family: Option<usize>) -> Loop {
    Loop {
        points,
        class,
        family,
        reach: REACH,
        solid: (class != Class::Outline).then_some(false),
        moved: 0.0,
    }
}

fn outline(points: Vec<Point>) -> Loop {
    made(points, Class::Outline, None)
}

/// Distance of the point from the edges of the polygon.
fn gap(point: Point, polygon: &[Point]) -> f64 {
    let count = polygon.len();
    let apart = |index: usize| foot(point, polygon[index], polygon[(index + 1) % count]).2;
    (0..count).map(apart).fold(f64::MAX, f64::min)
}

fn sorted(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|first, second| {
        first[0]
            .total_cmp(&second[0])
            .then(first[1].total_cmp(&second[1]))
    });
    points
}

#[test]
fn loops_far_apart_stay_as_they_are() {
    let given = [outline(square(HALF)), outline(circle([0.0, 0.0], 3.0, 16))];
    let mut loops = given.clone();
    weld(&mut loops).expect("joined loops");
    assert_eq!(loops, given);
}

#[test]
fn the_same_loop_twice_is_one_loop_and_unmoved() {
    let mut loops = [outline(square(HALF)), outline(square(HALF))];
    weld(&mut loops).expect("joined loops");
    assert_eq!(loops[0].points, square(HALF));
    assert_eq!(sorted(loops[1].points.clone()), sorted(square(HALF)));
    assert_eq!(loops[1].moved, 0.0);
}

#[test]
fn an_outline_just_inside_another_falls_onto_it() {
    let mut loops = [outline(square(HALF)), outline(square(HALF - 0.1))];
    weld(&mut loops).expect("joined loops");
    assert_eq!(loops[0].points, square(HALF));
    assert_eq!(sorted(loops[1].points.clone()), sorted(square(HALF)));
    let corner = 0.1 * 2.0_f64.sqrt();
    assert!((loops[1].moved - corner).abs() < 1e-9, "{}", loops[1].moved);
}

#[test]
fn a_circle_touching_an_edge_shares_points_with_it_or_keeps_its_distance() {
    let round = circle([0.0, HALF - 4.01], 4.0, 32);
    let mut loops = [outline(square(HALF)), outline(round)];
    weld(&mut loops).expect("joined loops");
    let [edge, round] = &loops;
    let mut shared = 0;
    for point in &round.points {
        let apart = gap(*point, &square(HALF));
        if apart < 1e-12 {
            assert!(edge.points.contains(point), "{point:?} is not shared");
            shared += 1;
        } else {
            assert!(apart > 0.99 * REACH, "{point:?} is {apart} from the edge");
        }
    }
    assert!(shared >= 2, "the circle runs along the edge");
    assert!(round.moved > 0.0 && round.moved < 2.0 * REACH);
    for corner in square(HALF) {
        assert!(edge.points.contains(&corner));
    }
}

#[test]
fn an_edge_along_another_takes_its_corners() {
    let below = rectangle([0.0, -HALF - 10.1], [2.0 * HALF, HALF]);
    let mut loops = [outline(square(HALF)), outline(below)];
    weld(&mut loops).expect("joined loops");
    let lower = &loops[1].points;
    assert!(lower.contains(&[-HALF, -HALF]));
    assert!(lower.contains(&[HALF, -HALF]));
    let stray =
        |point: &&Point| point[1] > -HALF - 0.2 && point[1] != -HALF && point[0].abs() < HALF;
    assert_eq!(lower.iter().filter(stray).count(), 0);
}

#[test]
fn the_circles_of_one_bolt_do_not_follow_each_other() {
    let hole = made(circle([0.0, 0.0], 5.0, 16), Class::Hole, Some(0));
    let ring = |family: usize| made(circle([0.0, 0.0], 5.05, 16), Class::Ring, Some(family));
    let mut own = [hole.clone(), ring(0)];
    weld(&mut own).expect("joined loops");
    assert_eq!(own[1], ring(0));
    let mut other = [hole.clone(), ring(1)];
    weld(&mut other).expect("joined loops");
    assert_eq!(sorted(other[1].points.clone()), sorted(hole.points.clone()));
    assert_eq!(other[0], hole, "a hole follows nothing");
}

#[test]
fn a_counterbore_keeps_its_reach_from_another_opening() {
    let sink = |x: f64, family: usize| made(circle([x, 0.0], 5.0, 16), Class::Sink, Some(family));
    let given = [sink(0.0, 0), sink(10.2, 1)];
    let mut loops = given.clone();
    weld(&mut loops).expect("joined loops");
    assert_eq!(loops[0], given[0], "the first counterbore stays");
    assert!(loops[1].moved > 0.0);
    let nearest = |points: &[Point]| {
        let apart = |point: &Point| gap(*point, &given[0].points);
        points.iter().map(apart).fold(f64::MAX, f64::min)
    };
    assert!(nearest(&given[1].points) < 0.5 * REACH);
    assert!(nearest(&loops[1].points) > 0.99 * REACH);
    for point in &loops[1].points {
        assert!(!loops[0].points.contains(point), "no point in common");
    }
}
