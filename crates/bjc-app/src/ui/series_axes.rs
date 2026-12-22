// BoltJointCheck - crates/bjc-app/src/ui/series_axes.rs
// Axes of the chart of a series.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, pos2, vec2, Align2, Shape, Stroke, Ui};

use super::cells;
use super::series_scale::{Scale, PERCENT};
use crate::i18n::tr;
use crate::series::curve::Curve;
use crate::texts::{format_number, plain_number};

/// Room beside the plot for the numbers and the names, in points.
pub(super) const LEFT: f32 = 56.0;
pub(super) const TOP: f32 = 24.0;
/// Least room for the number of a variant below the axis, in points.
const NUMBER_ROOM: f32 = 44.0;
const DASH: f32 = 4.0;

/// Grid, numbers and names of both axes.
pub(super) fn axes(ui: &Ui, curve: &Curve, scale: &Scale) {
    let painter = ui.painter();
    let visuals = ui.visuals();
    let faint = visuals.widgets.noninteractive.bg_stroke;
    let font = egui::TextStyle::Body.resolve(ui.style());
    let plot = scale.plot;
    for level in scale.levels() {
        let y = scale.y(level);
        let stroke = match level == 0.0 {
            true => Stroke::new(1.5, visuals.text_color()),
            false => faint,
        };
        painter.hline(plot.x_range(), y, stroke);
        let sign = if level > 0.0 { "+" } else { "" };
        let text = format!("{sign}{}", format_number(level * PERCENT, 0));
        let place = pos2(plot.left() - 8.0, y);
        painter.text(
            place,
            Align2::RIGHT_CENTER,
            text,
            font.clone(),
            visuals.text_color(),
        );
    }
    let column = plot.width() / curve.points.len().max(1) as f32;
    let every = (NUMBER_ROOM / column).ceil().max(1.0) as usize;
    for point in curve.points.iter().step_by(every) {
        let place = pos2(scale.x(point.value), plot.bottom() + 4.0);
        let text = plain_number(point.value);
        painter.text(
            place,
            Align2::CENTER_TOP,
            text,
            font.clone(),
            visuals.text_color(),
        );
    }
    let weak = visuals.weak_text_color();
    let place = pos2(plot.left() - LEFT, plot.top() - TOP);
    painter.text(
        place,
        Align2::LEFT_TOP,
        tr("series.axis"),
        font.clone(),
        weak,
    );
    let title = match curve.unit.as_str() {
        "" => curve.title.clone(),
        unit => cells::with_unit(&curve.title, unit),
    };
    let place = pos2(plot.center().x, plot.bottom() + 22.0);
    painter.text(place, Align2::CENTER_TOP, title, font, weak);
}

/// The value that the joint has, while the axis covers it.
pub(super) fn present(ui: &Ui, curve: &Curve, scale: &Scale) {
    if !scale.holds(curve.present) {
        return;
    }
    let x = scale.x(curve.present);
    let color = ui.visuals().weak_text_color();
    let ends = [pos2(x, scale.plot.top()), pos2(x, scale.plot.bottom())];
    let dashes = Shape::dashed_line(&ends, Stroke::new(1.0, color), DASH, DASH);
    ui.painter().extend(dashes);
    let font = egui::TextStyle::Small.resolve(ui.style());
    let text = tr("series.present_short");
    let place = ends[0] - vec2(0.0, 2.0);
    ui.painter()
        .text(place, Align2::CENTER_BOTTOM, text, font, color);
}
