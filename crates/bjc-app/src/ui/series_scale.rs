// BoltJointCheck - crates/bjc-app/src/ui/series_scale.rs
// Scale of the chart of a series.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The vertical axis covers zero and the lines that stand out, up to a
//! reserve that is ample; what lies above runs out of the plot.

use eframe::egui::Rect;

use crate::series::curve::Curve;

pub(super) const PERCENT: f64 = 100.0;
/// Bounds of the vertical axis as shares.
const LOWEST: f64 = -1.0;
const AMPLE: f64 = 1.5;
/// Least part of the axis on each side of zero.
const LEAST: f64 = 0.1;
/// Steps between the lines of the grid, as shares.
const STEPS: [f64; 5] = [0.05, 0.1, 0.2, 0.25, 0.5];
const MOST_LEVELS: f64 = 7.0;
/// Room between the edge of the plot and the outer variants, in points.
const SIDE: f32 = 16.0;

pub(super) struct Scale {
    pub plot: Rect,
    values: [f64; 2],
    levels: [f64; 2],
    step: f64,
}

impl Scale {
    pub fn new(curve: &Curve, plot: Rect) -> Scale {
        let lines = curve.lines();
        let main = lines.iter().filter(|line| line.main);
        let reserves = main.flat_map(|line| line.reserves.iter().flatten().copied());
        let (mut low, mut high) = (-LEAST, LEAST);
        for reserve in reserves {
            low = low.min(reserve.max(LOWEST));
            high = high.max(reserve.min(AMPLE));
        }
        let fits = |step: &f64| (high - low) / step <= MOST_LEVELS;
        let step = STEPS.into_iter().find(fits).unwrap_or(STEPS[4]);
        let value = |place: Option<&crate::series::curve::Point>| place.map(|own| own.value);
        let first = value(curve.points.first()).unwrap_or(0.0);
        let last = value(curve.points.last()).unwrap_or(1.0);
        Scale {
            plot,
            values: [first, last],
            levels: [(low / step).floor() * step, (high / step).ceil() * step],
            step,
        }
    }

    pub fn x(&self, value: f64) -> f32 {
        let [first, last] = self.values;
        let room = self.plot.x_range().shrink(SIDE);
        if last <= first {
            return room.center();
        }
        room.min + room.span() * ((value - first) / (last - first)) as f32
    }

    pub fn y(&self, share: f64) -> f32 {
        let [low, high] = self.levels;
        self.plot.bottom() - self.plot.height() * ((share - low) / (high - low)) as f32
    }

    /// Whether the horizontal axis covers the value.
    pub fn holds(&self, value: f64) -> bool {
        (self.values[0]..=self.values[1]).contains(&value)
    }

    /// The levels of the grid; zero is exactly zero.
    pub fn levels(&self) -> Vec<f64> {
        let first = (self.levels[0] / self.step).round() as i32;
        let last = (self.levels[1] / self.step).round() as i32;
        (first..=last)
            .map(|own| f64::from(own) * self.step)
            .collect()
    }

    /// The variant next to a place on the screen.
    pub fn nearest(&self, curve: &Curve, x: f32) -> Option<usize> {
        let way = |place: &usize| (self.x(curve.points[*place].value) - x).abs();
        (0..curve.points.len()).min_by(|a, b| way(a).total_cmp(&way(b)))
    }
}
