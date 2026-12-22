// BoltJointCheck - crates/bjc-app/src/ui/camera.rs
// Camera of the 3D view: orientation, zoom and the projection onto the surface.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The projection is orthographic. The eye starts in the side view, where z
//! runs to the right and y upwards, turns about the bolt axis y by `yaw` and
//! rises above the interface plane by `pitch`. A pitch of 90 degrees is the
//! top view of VDI 2230 Blatt 2: z to the right, x upwards.

use std::f32::consts::FRAC_PI_2;

use eframe::egui::{Pos2, Rect, Vec2};

use super::scene_bounds::Extent;

/// Radians of rotation per point of pointer travel.
const TURN_RATE: f32 = 0.008;
const ZOOM_RANGE: [f32; 2] = [0.2, 20.0];
/// Free space in points between the fitted model and the edge of the surface,
/// and its largest share of a small surface.
const MARGIN: f32 = 30.0;
const MARGIN_SHARE: f32 = 0.1;
/// Direction of the light in right, up and towards-the-eye components.
const LIGHT: [f64; 3] = [0.35, 0.55, 0.76];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Top,
    Side,
    Front,
    Oblique,
}

impl Preset {
    pub const ALL: [Preset; 4] = [Preset::Oblique, Preset::Top, Preset::Side, Preset::Front];

    /// Name of the view in the localization file.
    pub fn key(self) -> &'static str {
        match self {
            Preset::Top => "view.top",
            Preset::Side => "view.side",
            Preset::Front => "view.front",
            Preset::Oblique => "view.oblique",
        }
    }

    /// Yaw and pitch in radians.
    fn angles(self) -> [f32; 2] {
        match self {
            Preset::Top => [0.0, FRAC_PI_2],
            Preset::Side => [0.0, 0.0],
            Preset::Front => [-FRAC_PI_2, 0.0],
            Preset::Oblique => [0.6, 0.5],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Turn about the bolt axis y in radians.
    pub yaw: f32,
    /// Elevation of the eye above the interface plane in radians.
    pub pitch: f32,
    /// Enlargement against the size that fits the model into the surface.
    pub zoom: f32,
    /// Shift of the drawing on the surface in points.
    pub pan: Vec2,
}

impl Default for Camera {
    fn default() -> Camera {
        Camera::preset(Preset::Oblique)
    }
}

impl Camera {
    pub fn preset(preset: Preset) -> Camera {
        let [yaw, pitch] = preset.angles();
        Camera {
            yaw,
            pitch,
            zoom: 1.0,
            pan: Vec2::ZERO,
        }
    }

    /// Pointer travel to the right turns the near side to the right, travel
    /// downwards raises the eye. The eye stays between bottom and top view.
    pub fn turn(&mut self, travel: Vec2) {
        self.yaw += travel.x * TURN_RATE;
        self.pitch = (self.pitch + travel.y * TURN_RATE).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    pub fn shift(&mut self, travel: Vec2) {
        self.pan += travel;
    }

    /// Restores the size and position that show the whole model.
    pub fn fit(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    /// Enlarges by `factor` and keeps the model point under `anchor` in place.
    /// The anchor is given in points from the centre of the surface.
    pub fn zoom_about(&mut self, factor: f32, anchor: Vec2) {
        let zoom = (self.zoom * factor).clamp(ZOOM_RANGE[0], ZOOM_RANGE[1]);
        let applied = zoom / self.zoom;
        self.pan = anchor - (anchor - self.pan) * applied;
        self.zoom = zoom;
    }

    /// Projection that shows the cylinder `extent` completely at zoom 1. A
    /// turn about the bolt axis leaves its outline and so the scale as is.
    pub fn projection(&self, extent: &Extent, surface: Rect) -> Projection {
        let (sin_yaw, cos_yaw) = f64::from(self.yaw).sin_cos();
        let (sin_pitch, cos_pitch) = f64::from(self.pitch).sin_cos();
        let level = [-cos_yaw, 0.0, -sin_yaw];
        let rise = extent.across * sin_pitch.abs() + extent.upright * cos_pitch;
        let share = |length: f32, half: f64| {
            let usable = f64::from((length - 2.0 * MARGIN.min(MARGIN_SHARE * length)).max(1.0));
            usable / (2.0 * half.max(1.0))
        };
        let fitted = share(surface.width(), extent.across).min(share(surface.height(), rise));
        Projection {
            right: [-sin_yaw, 0.0, cos_yaw],
            up: [-sin_pitch * level[0], cos_pitch, -sin_pitch * level[2]],
            out: [cos_pitch * level[0], sin_pitch, cos_pitch * level[2]],
            scale: fitted * f64::from(self.zoom),
            center: extent.center,
            origin: surface.center() + self.pan,
        }
    }
}

/// Maps model coordinates in millimetres to points on the surface.
pub struct Projection {
    right: [f64; 3],
    up: [f64; 3],
    /// Unit vector from the model towards the eye.
    out: [f64; 3],
    scale: f64,
    center: [f64; 3],
    origin: Pos2,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Projection {
    fn offset(&self, point: [f64; 3]) -> [f64; 3] {
        [
            point[0] - self.center[0],
            point[1] - self.center[1],
            point[2] - self.center[2],
        ]
    }

    pub fn point(&self, point: [f64; 3]) -> Pos2 {
        let offset = self.offset(point);
        let across = (dot(offset, self.right) * self.scale) as f32;
        let rise = (dot(offset, self.up) * self.scale) as f32;
        Pos2::new(self.origin.x + across, self.origin.y - rise)
    }

    /// Distance towards the eye; larger values lie in front.
    pub fn depth(&self, point: [f64; 3]) -> f64 {
        dot(self.offset(point), self.out)
    }

    /// True for a face whose outward `normal` is turned to the eye.
    pub fn faces_eye(&self, normal: [f64; 3]) -> bool {
        dot(normal, self.out) >= 0.0
    }

    /// Model vector as seen on the surface, in the length unit of the vector.
    /// A vector that points at the eye shrinks to nothing.
    pub fn direction(&self, vector: [f64; 3]) -> Vec2 {
        Vec2::new(dot(vector, self.right) as f32, -dot(vector, self.up) as f32)
    }

    /// Share of light between 0 and 1 that a face with the unit `normal`
    /// receives. Both sides of a face are lit alike.
    pub fn light(&self, normal: [f64; 3]) -> f32 {
        let seen = [
            dot(normal, self.right),
            dot(normal, self.up),
            dot(normal, self.out),
        ];
        dot(seen, LIGHT).abs().min(1.0) as f32
    }
}
