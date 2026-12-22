// BoltJointCheck - crates/bjc-app/src/ui/scene_bounds.rs
// Sphere and cylinder about the points of the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sphere about the box that holds all points: its centre is the
//! middle of the box, its radius half the diagonal. The upright cylinder
//! about the same middle lies closer around flat joints; the view fits it
//! to the surface.

/// Upright cylinder about everything that the view draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
    pub center: [f64; 3],
    /// Radius about the vertical through the centre.
    pub across: f64,
    /// Half the height.
    pub upright: f64,
}

impl Extent {
    /// The cylinder about `center` that holds all `points`.
    pub fn about(center: [f64; 3], points: impl Iterator<Item = [f64; 3]>) -> Extent {
        let mut extent = Extent {
            center,
            across: 0.0,
            upright: 0.0,
        };
        for point in points {
            let level = (point[0] - center[0]).hypot(point[2] - center[2]);
            extent.across = extent.across.max(level);
            extent.upright = extent.upright.max((point[1] - center[1]).abs());
        }
        extent
    }
}

/// Centre and radius of the sphere about `points`; none without a point.
pub fn enclosing(points: impl Iterator<Item = [f64; 3]>) -> Option<([f64; 3], f64)> {
    let mut span: Option<([f64; 3], [f64; 3])> = None;
    for point in points {
        let (mut low, mut high) = span.unwrap_or((point, point));
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
        span = Some((low, high));
    }
    let (low, high) = span?;
    let center = [
        (low[0] + high[0]) / 2.0,
        (low[1] + high[1]) / 2.0,
        (low[2] + high[2]) / 2.0,
    ];
    let diagonal = (0..3)
        .map(|axis| (high[axis] - low[axis]).powi(2))
        .sum::<f64>();
    Some((center, diagonal.sqrt() / 2.0))
}
