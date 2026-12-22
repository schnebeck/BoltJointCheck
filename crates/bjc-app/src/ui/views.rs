// BoltJointCheck - crates/bjc-app/src/ui/views.rs
// Drawing area of the window: the joint as a 3D view that turns and zooms.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The view shows the solids of the joint and, on top of them, the names of
//! the bolts, the held face, the loads, the loads of the bolts and the
//! axes. Switches hide the loads, the loads of the bolts and the bolts with
//! their nuts and washers, which frees the view on the holes and the
//! bearing faces; another shows the mesh of the finite element calculation
//! in place of the model (see `mesh_view`).

use bjc_core::model::Joint;
use bjc_fem::surface::Surface;
use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Stroke, Ui, Vec2, Visuals};

use super::camera::{Camera, Preset, Projection};
use super::mesh_view::{self, MeshShown};
use super::navigation::{self, Navigation};
use super::scene::{self, Scene};
use super::scene_bounds::Extent;
use super::{bolt_marks, canvas, hint, load_marks, mesh_paint, solid_paint, support_marks};
use crate::bolt_loads::BoltLoads;
use crate::i18n::tr;

const AXIS_LENGTH: f32 = 34.0;
const AXIS_CORNER: Vec2 = Vec2::new(52.0, -52.0);
/// Name, direction and colour of the axes of the cross.
const AXES: [(&str, [f64; 3], Color32); 3] = [
    ("x", [1.0, 0.0, 0.0], Color32::from_rgb(232, 96, 96)),
    ("y", [0.0, 1.0, 0.0], Color32::from_rgb(104, 200, 104)),
    ("z", [0.0, 0.0, 1.0], Color32::from_rgb(110, 160, 245)),
];

/// What the view draws on top of the model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    /// Forces and moments, and the held face of the finite element model.
    pub loads: bool,
    /// Loads of the bolts from the confirmed calculation.
    pub bolt_loads: bool,
    /// Bolts, nuts and washers, in the model and in the mesh.
    pub bolts: bool,
    pub mesh: MeshShown,
}

impl Default for Shown {
    fn default() -> Shown {
        Shown {
            loads: true,
            bolt_loads: true,
            bolts: true,
            mesh: MeshShown::default(),
        }
    }
}

/// What the view shows.
pub struct Model<'a> {
    pub joint: &'a Joint,
    /// Loads of the bolts, once a calculation has confirmed them.
    pub bolt_loads: Option<BoltLoads>,
    /// The finite element calculation is chosen; its held face is drawn.
    pub held: bool,
    /// Surface of the mesh of the finished finite element calculation.
    pub surface: Option<&'a Surface>,
}

/// Switches of the marks and of the mesh. The loads of the bolts can be
/// switched once a calculation has given them, the mesh once the finite
/// element calculation has.
fn switches(ui: &mut Ui, shown: &mut Shown, model: &Model) {
    let calculated = model.bolt_loads.is_some();
    ui.checkbox(&mut shown.loads, tr("view.show_loads"))
        .on_hover_text(tr("view.show_loads_hint"));
    ui.add_enabled_ui(calculated, |ui| {
        ui.checkbox(&mut shown.bolt_loads, tr("view.show_bolt_loads"))
            .on_hover_text(tr("view.show_bolt_loads_hint"))
            .on_disabled_hover_text(tr("view.show_bolt_loads_later"));
    });
    ui.checkbox(&mut shown.bolts, tr("view.show_bolts"))
        .on_hover_text(tr("view.show_bolts_hint"));
    mesh_view::switches(ui, &mut shown.mesh, model.surface.is_some());
}

fn toolbar(ui: &mut Ui, camera: &mut Camera, navigation: &mut Navigation) {
    ui.horizontal_wrapped(|ui| {
        for preset in Preset::ALL {
            let target = Camera::preset(preset);
            let chosen = *camera == target;
            if ui.selectable_label(chosen, tr(preset.key())).clicked() {
                *camera = target;
            }
        }
        ui.separator();
        let mut last = None;
        for scheme in Navigation::ALL {
            last = Some(ui.selectable_value(navigation, scheme, tr(scheme.key())));
        }
        if let Some(last) = last {
            hint::mark_after(ui, &last, navigation.hint_key());
        }
    });
    hint::text(ui, navigation.hint_key());
}

/// Names of the bolts beside their heads.
fn names(painter: &Painter, visuals: &Visuals, projection: &Projection, scene: &Scene) {
    for mark in &scene.marks {
        let position = projection.point(mark.top) + Vec2::new(5.0, -5.0);
        canvas::label(
            painter,
            position,
            Align2::LEFT_BOTTOM,
            &mark.name,
            visuals.text_color(),
        );
    }
}

/// The marks on top of the model, as far as they are switched on.
fn marks(
    painter: &Painter,
    visuals: &Visuals,
    projection: &Projection,
    (model, scene): (&Model, &Scene),
    shown: Shown,
) {
    let unit = scene.mark_unit;
    let bolt_loads = model.bolt_loads.as_ref().filter(|_| shown.bolt_loads);
    let scale_area = bolt_loads.map(|_| bolt_marks::scale_area(painter.clip_rect()));
    let mut taken: Vec<Rect> = scale_area.into_iter().collect();
    if shown.loads {
        if model.held {
            support_marks::paint(painter, projection, model.joint, unit);
        }
        let scale = load_marks::Scale::of(model.joint, unit);
        let heads: Vec<Pos2> = scene
            .marks
            .iter()
            .map(|mark| projection.point(mark.top))
            .collect();
        let what = (model.joint, heads.as_slice());
        taken = load_marks::paint(painter, visuals, projection, what, &scale, taken);
    }
    if let Some(loads) = bolt_loads {
        let heads = &scene.marks;
        bolt_marks::paint(painter, visuals, projection, heads, (loads, unit), taken);
    }
}

/// Axis cross in the lower left corner; it turns with the model. Every
/// axis has its colour and its name; an axis that points at the eye shows
/// its name at the origin.
fn axes(painter: &Painter, projection: &Projection) {
    let origin = painter.clip_rect().left_bottom() + AXIS_CORNER;
    for (name, axis, color) in AXES {
        let tip = projection.direction(axis) * AXIS_LENGTH;
        painter.arrow(origin, tip, Stroke::new(1.8, color));
        let outwards = if tip.length() > 1.0 {
            tip.normalized()
        } else {
            Vec2::new(-1.0, 1.0)
        };
        let offset = tip + outwards * 9.0;
        canvas::label(painter, origin + offset, Align2::CENTER_CENTER, name, color);
    }
}

pub fn show(
    ui: &mut Ui,
    model: &Model,
    camera: &mut Camera,
    navigation: &mut Navigation,
    shown: &mut Shown,
) {
    toolbar(ui, camera, navigation);
    ui.horizontal_wrapped(|ui| switches(ui, shown, model));
    let joint = model.joint;
    let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    navigation::steer(ui, &response, camera, *navigation);
    let painter = painter.with_clip_rect(response.rect);
    let visuals = ui.visuals();
    painter.rect_filled(response.rect, 4.0, visuals.extreme_bg_color);
    let scene = scene::build(joint);
    let nothing = Extent::about([0.0; 3], std::iter::empty());
    let extent = scene.as_ref().map_or(nothing, |scene| scene.extent);
    let projection = camera.projection(&extent, response.rect);
    if let Some(scene) = &scene {
        match model.surface.filter(|_| shown.mesh.on) {
            Some(surface) => {
                let what = (surface, shown.mesh, shown.bolts);
                mesh_paint::paint(&painter, visuals, &projection, what, scene);
            }
            None => {
                solid_paint::solids(&painter, visuals, &projection, &scene.bodies, true);
                if shown.bolts {
                    solid_paint::solids(&painter, visuals, &projection, &scene.bolts, false);
                }
            }
        }
        // A tag with the load carries the name of its bolt.
        let tags = model.bolt_loads.as_ref().filter(|_| shown.bolt_loads);
        if !tags.is_some_and(bolt_marks::tags_all) {
            names(&painter, visuals, &projection, scene);
        }
        marks(&painter, visuals, &projection, (model, scene), *shown);
    }
    axes(&painter, &projection);
}
