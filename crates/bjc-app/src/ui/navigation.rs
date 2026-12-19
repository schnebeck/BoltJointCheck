// BoltJointCheck - crates/bjc-app/src/ui/navigation.rs
// Pointer control of the 3D view for a mouse and for a touchpad.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse, as in CAD programs: the left button turns the model, the middle and
//! the right button move it, the middle button with Shift turns it, the wheel
//! enlarges about the pointer.
//!
//! Touchpad, which has neither wheel nor middle button: two fingers turn the
//! model and move it while Shift is held, a pinch or two fingers with Ctrl
//! enlarge about the pointer. A drag turns, moves with Shift and enlarges
//! with Ctrl.
//!
//! In both schemes a double click restores the fitted view. Wheel events are
//! read as they arrive, because the scroll handling of the toolkit folds both
//! axes into one while Shift is held.

use eframe::egui::{Event, Modifiers, MouseWheelUnit, PointerButton, Response, Ui, Vec2};

use super::camera::Camera;

/// Points of travel that one line of a wheel stands for.
const LINE_POINTS: f32 = 40.0;
/// Enlargement per point of wheel travel, as exponent.
const WHEEL_ZOOM_RATE: f32 = 0.003;
/// Enlargement per point of upward pointer travel, as exponent.
const DRAG_ZOOM_RATE: f32 = 0.006;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Navigation {
    #[default]
    Mouse,
    Touchpad,
}

impl Navigation {
    pub const ALL: [Navigation; 2] = [Navigation::Mouse, Navigation::Touchpad];

    /// Name of the scheme in the localization file.
    pub fn key(self) -> &'static str {
        match self {
            Navigation::Mouse => "view.mouse",
            Navigation::Touchpad => "view.touchpad",
        }
    }

    /// Text in the localization file that lists the gestures of the scheme.
    pub fn hint_key(self) -> &'static str {
        match self {
            Navigation::Mouse => "view.hint_mouse",
            Navigation::Touchpad => "view.hint_touchpad",
        }
    }

    fn drag_action(self, response: &Response, modifiers: Modifiers) -> Option<Action> {
        let left = response.dragged_by(PointerButton::Primary);
        let middle = response.dragged_by(PointerButton::Middle);
        let right = response.dragged_by(PointerButton::Secondary);
        let zooms = modifiers.ctrl || modifiers.command;
        match self {
            Navigation::Mouse if left || (middle && modifiers.shift) => Some(Action::Turn),
            Navigation::Mouse if middle || right => Some(Action::Move),
            Navigation::Touchpad if left && modifiers.shift => Some(Action::Move),
            Navigation::Touchpad if left && zooms => Some(Action::Zoom),
            Navigation::Touchpad if left => Some(Action::Turn),
            Navigation::Touchpad if right => Some(Action::Move),
            _ => None,
        }
    }
}

enum Action {
    Turn,
    Move,
    Zoom,
}

/// Wheel or two-finger travel of this frame in points. Travel with Ctrl is
/// left out; the toolkit reports it as a zoom factor.
fn wheel_travel(ui: &Ui, page: f32) -> Vec2 {
    ui.input(|input| {
        let mut travel = Vec2::ZERO;
        for event in &input.events {
            let Event::MouseWheel {
                unit,
                delta,
                modifiers,
                ..
            } = event
            else {
                continue;
            };
            if modifiers.ctrl || modifiers.command {
                continue;
            }
            travel += match unit {
                MouseWheelUnit::Point => *delta,
                MouseWheelUnit::Line => *delta * LINE_POINTS,
                MouseWheelUnit::Page => *delta * page,
            };
        }
        travel
    })
}

pub fn steer(ui: &Ui, response: &Response, camera: &mut Camera, navigation: Navigation) {
    let modifiers = ui.input(|input| input.modifiers);
    let center = response.rect.center();
    let travel = response.drag_delta();
    match navigation.drag_action(response, modifiers) {
        Some(Action::Turn) => camera.turn(travel),
        Some(Action::Move) => camera.shift(travel),
        Some(Action::Zoom) => {
            let anchor = response.interact_pointer_pos().unwrap_or(center) - center;
            camera.zoom_about((-travel.y * DRAG_ZOOM_RATE).exp(), anchor);
        }
        None => {}
    }
    if response.double_clicked() || response.double_clicked_by(PointerButton::Middle) {
        camera.fit();
    }
    let Some(pointer) = response.hover_pos() else {
        return;
    };
    let wheel = wheel_travel(ui, response.rect.height());
    let mut factor = ui.input(|input| input.zoom_delta());
    match navigation {
        Navigation::Mouse => factor *= (wheel.y * WHEEL_ZOOM_RATE).exp(),
        Navigation::Touchpad if modifiers.shift => camera.shift(wheel),
        Navigation::Touchpad => camera.turn(wheel),
    }
    if factor != 1.0 {
        camera.zoom_about(factor, pointer - center);
    }
}
