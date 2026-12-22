// BoltJointCheck - crates/bjc-app/src/ui/series_chart.rs
// Chart of a series: the reserve of the checks over the changed value.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The main checks have a colour and their name beside the end of their
//! line; the others run thinly behind them. A cross on the lower
//! edge marks a variant without result. A click chooses the next variant.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Stroke, Ui};

use super::cells;
use super::series_axes::{axes, present, LEFT, TOP};
use super::series_scale::Scale;
use super::sizing_tables::reserve_text;
use crate::i18n::{fill, tr};
use crate::series::curve::{Curve, Line, Point, Verdict, MOST_LINES};
use crate::series::words;

const HEIGHT: f32 = 330.0;
/// Room beside the plot for the numbers and the names, in points.
const BOTTOM: f32 = 44.0;
const NAMES: f32 = 200.0;
const NAME_GAP: f32 = 24.0;
const LINE_WIDTH: f32 = 2.0;
const DOT: f32 = 4.0;
const CROSS: f32 = 4.0;
/// Colours of the lines that stand out, in light and in dark windows.
const LIGHT: [Color32; MOST_LINES] = [
    Color32::from_rgb(0x25, 0x7d, 0xe0),
    Color32::from_rgb(0xf4, 0x72, 0x30),
    Color32::from_rgb(0x00, 0xb8, 0x94),
    Color32::from_rgb(0xf2, 0xa6, 0x00),
];
const DARK: [Color32; MOST_LINES] = [
    Color32::from_rgb(0x33, 0x8c, 0xed),
    Color32::from_rgb(0xe7, 0x66, 0x24),
    Color32::from_rgb(0x00, 0xa8, 0x88),
    Color32::from_rgb(0xd2, 0x8e, 0x05),
];

fn colours(ui: &Ui) -> [Color32; MOST_LINES] {
    match ui.visuals().dark_mode {
        true => DARK,
        false => LIGHT,
    }
}

/// Draws one check; a variant without this check parts the line.
fn line(ui: &Ui, curve: &Curve, own: &Line, scale: &Scale, stroke: Stroke) {
    let painter = ui.painter().with_clip_rect(scale.plot.expand(DOT + 1.0));
    let place = |index: usize| -> Option<Pos2> {
        let reserve = own.reserves[index]?;
        Some(pos2(scale.x(curve.points[index].value), scale.y(reserve)))
    };
    let places: Vec<Option<Pos2>> = (0..curve.points.len()).map(place).collect();
    for pair in places.windows(2) {
        if let [Some(from), Some(to)] = pair {
            painter.line_segment([*from, *to], stroke);
        }
    }
    if own.main {
        let ring = Stroke::new(1.5, ui.visuals().window_fill);
        for at in places.into_iter().flatten() {
            painter.circle(at, DOT, stroke.color, ring);
        }
    }
}

/// The names of the lines that stand out, each at the end of its line and
/// clear of the others.
fn names(ui: &Ui, curve: &Curve, lines: &[(&Line, Color32)], scale: &Scale) {
    let plot = scale.plot;
    let mut found = Vec::new();
    for (own, color) in lines {
        let last = own.reserves.iter().rev().flatten().next();
        let mut job = cells::formula_job(ui, &own.check, ui.visuals().text_color());
        job.wrap.max_width = NAMES - NAME_GAP;
        let galley = ui.painter().layout_job(job);
        let end = last.map_or(plot.center().y, |reserve| scale.y(*reserve));
        let y = end.clamp(plot.top(), plot.bottom());
        found.push((y, galley, *color));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let whole: f32 = found
        .iter()
        .map(|(_, galley, _)| galley.size().y + 4.0)
        .sum();
    let mut free = plot.top() - TOP / 2.0;
    let mut rest = whole;
    for (y, galley, color) in found {
        let height = galley.size().y + 4.0;
        // The names below still need their room.
        let lowest = (plot.bottom() + BOTTOM / 2.0 - rest).max(free);
        let top = (y - height / 2.0).clamp(free, lowest);
        let key = pos2(plot.right() + 6.0, top + height / 2.0);
        let stroke = Stroke::new(LINE_WIDTH + 1.0, color);
        ui.painter()
            .line_segment([key, key + vec2(12.0, 0.0)], stroke);
        let place = pos2(plot.right() + NAME_GAP, top);
        ui.painter()
            .galley(place, galley, ui.visuals().text_color());
        free = top + height;
        rest -= height;
    }
    if curve.lines().iter().any(|own| !own.main) {
        let font = egui::TextStyle::Small.resolve(ui.style());
        let place = pos2(plot.right() + NAME_GAP, plot.bottom() + 22.0);
        let color = ui.visuals().weak_text_color();
        ui.painter()
            .text(place, Align2::LEFT_TOP, tr("series.others"), font, color);
    }
}

fn crosses(ui: &Ui, curve: &Curve, scale: &Scale) {
    let missing = |point: &&Point| point.verdict == Verdict::Missing;
    let stroke = Stroke::new(1.5, ui.visuals().warn_fg_color);
    for point in curve.points.iter().filter(missing) {
        let at = pos2(scale.x(point.value), scale.plot.bottom() - 2.0 * CROSS);
        for way in [vec2(CROSS, CROSS), vec2(CROSS, -CROSS)] {
            ui.painter().line_segment([at - way, at + way], stroke);
        }
    }
}

/// Value, verdict and the reserves of the checks of one variant.
fn tip(ui: &mut Ui, curve: &Curve, point: &Point) {
    let value = words::value(point.value, &curve.unit);
    ui.strong(fill("verdict.line", &[&value, &point.note]));
    for share in &point.shares {
        let reserve = reserve_text(share.reserve);
        cells::formula(ui, &fill("verdict.line", &[&share.check, &reserve]));
    }
}

/// Draws the chart in the given width and takes the choice of a variant.
pub(super) fn show(ui: &mut Ui, width: f32, curve: &Curve, chosen: &mut Option<usize>) {
    let (whole, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::click());
    let plot = Rect::from_min_max(whole.min + vec2(LEFT, TOP), whole.max - vec2(NAMES, BOTTOM));
    let scale = Scale::new(curve, plot);
    let mark = |place: usize, color: Color32| {
        let x = scale.x(curve.points[place].value);
        let band = Rect::from_center_size(pos2(x, plot.center().y), vec2(12.0, plot.height()));
        ui.painter().rect_filled(band, 2.0, color);
    };
    let selection = ui.visuals().selection.bg_fill;
    if let Some(place) = chosen.filter(|place| *place < curve.points.len()) {
        mark(place, selection.gamma_multiply(0.45));
    }
    let pointer = response.hover_pos();
    let pointer = pointer.filter(|at| plot.x_range().expand(DOT).contains(at.x));
    let near = pointer.and_then(|at| scale.nearest(curve, at.x));
    if let Some(place) = near {
        mark(place, selection.gamma_multiply(0.25));
    }
    axes(ui, curve, &scale);
    present(ui, curve, &scale);
    let lines = curve.lines();
    let faint = Stroke::new(1.0, ui.visuals().weak_text_color().gamma_multiply(0.5));
    for own in lines.iter().filter(|own| !own.main) {
        line(ui, curve, own, &scale, faint);
    }
    let main = lines.iter().filter(|own| own.main);
    let main: Vec<(&Line, Color32)> = main.zip(colours(ui)).collect();
    for (own, color) in &main {
        line(ui, curve, own, &scale, Stroke::new(LINE_WIDTH, *color));
    }
    names(ui, curve, &main, &scale);
    crosses(ui, curve, &scale);
    if let Some(place) = near {
        if response.clicked() {
            *chosen = Some(place);
        }
        response.on_hover_ui_at_pointer(|ui| tip(ui, curve, &curve.points[place]));
    }
}
