// BoltJointCheck - crates/bjc-app/tests/report_pictures.rs
// The pictures of the report show the nearest triangle and the scale of the result.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::report::pictures::pictures;
use bjc_app::report::raster::{render, Raster};
use bjc_app::ui::camera::{Camera, Preset, Projection};
use bjc_app::ui::mesh_paint::Drawn;
use bjc_app::ui::scene_bounds::Extent;
use bjc_core::model::Joint;
use bjc_fem::surface::{Contact, Part, Surface};
use eframe::egui::{Color32, Pos2, Rect, Vec2};

const SIZE: [usize; 2] = [40, 40];

fn top_view() -> Projection {
    let room = Rect::from_min_size(Pos2::ZERO, Vec2::splat(500.0));
    let extent = Extent {
        center: [0.0; 3],
        across: 10.0,
        upright: 10.0,
    };
    Camera::preset(Preset::Top).projection(&extent, room)
}

/// Two triangles that make a square of the side `side` at the height `y`.
fn square(side: f64, y: f64, color: Color32) -> Vec<Drawn> {
    let half = side / 2.0;
    let corners = [
        [-half, y, -half],
        [half, y, -half],
        [half, y, half],
        [-half, y, half],
    ];
    let triangle = |places: [usize; 3]| Drawn {
        corners: places.map(|place| corners[place]),
        colors: [color; 3],
        facing: [0.0, 1.0, 0.0],
        edged: false,
    };
    vec![triangle([0, 1, 2]), triangle([0, 2, 3])]
}

fn pixel(image: &Raster, x: usize, y: usize) -> [u8; 3] {
    let start = 3 * (y * image.width + x);
    [0, 1, 2].map(|channel| image.bytes[start + channel])
}

#[test]
fn the_nearest_triangle_covers_the_others_in_any_order() {
    let red = Color32::from_rgb(200, 0, 0);
    let blue = Color32::from_rgb(0, 0, 200);
    let mut drawn = square(10.0, 0.0, red);
    drawn.extend(square(4.0, 2.0, blue));
    for _ in 0..2 {
        let image = render(&drawn, &top_view(), SIZE).expect("picture");
        assert_eq!([image.width, image.height], SIZE);
        let middle = pixel(&image, 20, 20);
        let corner = pixel(&image, 2, 2);
        assert!(middle[2] > 100 && middle[0] == 0, "{middle:?}");
        assert!(corner[0] > 100 && corner[2] == 0, "{corner:?}");
        drawn.reverse();
    }
}

#[test]
fn nothing_in_view_gives_no_picture() {
    assert!(render(&[], &top_view(), SIZE).is_none());
    assert!(pictures(&Joint::example(), &Surface::default()).is_empty());
}

#[test]
fn both_pictures_carry_their_scale() {
    let points = vec![[-9.0, 0.0, -9.0], [9.0, 0.0, -9.0], [9.0, 0.0, 9.0]];
    let count = points.len();
    let surface = Surface {
        points,
        moves: [vec![[0.0; 3]; count], vec![[0.0; 3]; count]],
        stresses: [vec![0.0; count], vec![120.0; count]],
        triangles: vec![[0, 2, 1]],
        parts: vec![Part::Body(0)],
        contacts: [
            vec![Contact::Sticking(40.0); count],
            vec![Contact::Sticking(30.0); count],
        ],
        rods: Vec::new(),
    };
    let found = pictures(&Joint::example(), &surface);
    let ends: Vec<&str> = found
        .iter()
        .map(|picture| picture.ends[1].as_str())
        .collect();
    assert_eq!(found.len(), 2);
    assert!(ends[0].starts_with("120"), "{ends:?}");
    assert!(ends[1].starts_with("30"), "{ends:?}");
}
