// BoltJointCheck - crates/bjc-app/tests/view_mesh.rs
// Tests of the triangles that the 3D view hands to the graphics card.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f32::consts::FRAC_PI_2;

use bjc_app::app::draw;
use bjc_app::session::Session;
use bjc_app::ui::camera::{Camera, Preset};
use eframe::egui::epaint::Primitive;
use eframe::egui::{self, Pos2, Rect};

/// A point inside the 3D view of the window.
const IN_VIEW: Pos2 = Pos2::new(1100.0, 250.0);
/// Largest distance in points by which a corner may leave its clip region.
const OVERSHOOT: f32 = 4.0;
/// Angles next to the views in which faces are seen edge-on.
const OFFSETS: [f32; 4] = [0.0, 1e-4, -3e-3, 2e-2];

fn input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1500.0, 950.0))),
        ..Default::default()
    }
}

/// Largest distance of a corner of the view from the region it is clipped to.
fn overshoot(camera: Camera) -> f32 {
    let context = egui::Context::default();
    let mut session = Session::default();
    session.camera = camera;
    // The first frame settles the layout, the second is measured.
    let mut settled = context.run_ui(input(), |ui| draw(ui, &mut session));
    settled.textures_delta.clear();
    let mut output = context.run_ui(input(), |ui| draw(ui, &mut session));
    output.textures_delta.clear();
    let primitives = context.tessellate(output.shapes, output.pixels_per_point);
    let mut worst: f32 = 0.0;
    for clipped in &primitives {
        let Primitive::Mesh(mesh) = &clipped.primitive else {
            continue;
        };
        if !clipped.clip_rect.contains(IN_VIEW) {
            continue;
        }
        for vertex in &mesh.vertices {
            worst = worst.max(clipped.clip_rect.distance_to_pos(vertex.pos));
        }
    }
    worst
}

#[test]
fn faces_seen_edge_on_paint_no_spikes() {
    for preset in [Preset::Side, Preset::Front, Preset::Top] {
        for yaw_offset in OFFSETS {
            for pitch_offset in OFFSETS {
                let mut camera = Camera::preset(preset);
                camera.yaw += yaw_offset;
                camera.pitch = (camera.pitch - pitch_offset).clamp(-FRAC_PI_2, FRAC_PI_2);
                let distance = overshoot(camera);
                assert!(
                    distance <= OVERSHOOT,
                    "{preset:?} with offsets {yaw_offset} and {pitch_offset}: {distance}"
                );
            }
        }
    }
}
