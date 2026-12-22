// BoltJointCheck - crates/bjc-app/tests/tag_places.rs
// The tags of neighbouring bolts keep clear of each other.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::ui::tag_places::{free, leader};
use eframe::egui::{Pos2, Rect, Vec2};

const SURFACE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(600.0, 300.0));
const SIZE: Vec2 = Vec2::new(60.0, 14.0);

#[test]
fn neighbours_find_places_of_their_own() {
    let mut taken: Vec<Rect> = Vec::new();
    for index in 0..8 {
        let at = Pos2::new(250.0 + 12.0 * index as f32, 150.0);
        let found = free(at, SIZE, &taken, SURFACE);
        assert!(SURFACE.contains_rect(found));
        for other in &taken {
            assert!(!other.intersect(found).is_positive(), "{index}");
        }
        taken.push(found);
    }
}

#[test]
fn a_lone_tag_stands_beside_its_mark_and_inside_the_surface() {
    let at = Pos2::new(300.0, 150.0);
    let found = free(at, SIZE, &[], SURFACE);
    assert!(found.left() > at.x && found.top() > at.y);
    assert!(leader(at, found).is_none());
    let corner = SURFACE.right_bottom() - Vec2::splat(2.0);
    assert!(SURFACE.contains_rect(free(corner, SIZE, &[], SURFACE)));
    let far = Rect::from_min_size(at + Vec2::splat(40.0), SIZE);
    assert_eq!(leader(at, far), Some(far.min));
}
