// MCalc - crates/mcalc-fem/examples/refusal_probe/shells.rs
// Surface diagnostics of the probe: angles, open shells and curve kinds.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use mcalc_fem::tet::curves::Curve;
use mcalc_fem::tet::{Face, Shell};

fn angle(points: &[[f64; 3]], triangle: &[usize; 3]) -> f64 {
    let mut least = 180.0f64;
    for at in 0..3 {
        let o = points[triangle[at]];
        let a = points[triangle[(at + 1) % 3]];
        let b = points[triangle[(at + 2) % 3]];
        let u = [0, 1, 2].map(|axis| a[axis] - o[axis]);
        let v = [0, 1, 2].map(|axis| b[axis] - o[axis]);
        let dot: f64 = (0..3).map(|axis| u[axis] * v[axis]).sum();
        let lu: f64 = u.iter().map(|value| value * value).sum::<f64>().sqrt();
        let lv: f64 = v.iter().map(|value| value * value).sum::<f64>().sqrt();
        let cosine = (dot / (lu * lv).max(1e-300)).clamp(-1.0, 1.0);
        least = least.min(cosine.acos().to_degrees());
    }
    least
}

fn least_angle(points: &[[f64; 3]], shell: &Shell) -> f64 {
    let angles = shell.triangles.iter().map(|t| angle(points, t));
    angles.fold(180.0, f64::min)
}

/// Triangles below one degree per face kind, with the worst one.
fn flat(points: &[[f64; 3]], shell: &Shell) -> String {
    let mut out = String::new();
    for kind in [Face::Bottom, Face::Top, Face::Wall] {
        let mut count = 0;
        let mut worst: Option<[usize; 3]> = None;
        for (triangle, face) in shell.triangles.iter().zip(&shell.faces) {
            if *face == kind && angle(points, triangle) < 1.0 {
                count += 1;
                worst = Some(*triangle);
            }
        }
        if let Some(triangle) = worst {
            let corners = triangle.map(|at| points[at]);
            out += &format!(" {kind:?} {count} e.g. {corners:.4?};");
        }
    }
    out
}

/// Where the plan point lies on the curves of the joint: corner or edge.
fn locate(surface: &mcalc_fem::tet::Surface, point: [f64; 2]) -> String {
    let mut out = String::new();
    let mut note = |name: String, curve: &Curve| match curve {
        Curve::Polygon(points) => {
            for (at, corner) in points.iter().enumerate() {
                let next = points[(at + 1) % points.len()];
                let gap = segment(point, *corner, next);
                if gap < 1e-6 {
                    out += &format!(" {name} edge {at}/{} gap {gap:.1e};", points.len());
                }
            }
        }
        Curve::Circle { center, radius, .. } => {
            let gap = ((point[0] - center[0]).hypot(point[1] - center[1]) - radius).abs();
            if gap < 0.05 * radius {
                out += &format!(" {name} circle gap {gap:.1e};");
            }
        }
    };
    for (index, body) in surface.shapes.bodies.iter().enumerate() {
        note(format!("body {index} outer"), &body.outer);
        if let Some(bore) = &body.bore {
            note(format!("body {index} bore"), bore);
        }
    }
    for (index, bolt) in surface.shapes.bolts.iter().enumerate() {
        note(format!("bolt {index} head"), &bolt.head);
        note(format!("bolt {index} nut"), &bolt.nut);
    }
    out
}

fn segment(point: [f64; 2], from: [f64; 2], to: [f64; 2]) -> f64 {
    let axis = [to[0] - from[0], to[1] - from[1]];
    let length = axis[0] * axis[0] + axis[1] * axis[1];
    let offset = [point[0] - from[0], point[1] - from[1]];
    let share = if length > 0.0 {
        ((offset[0] * axis[0] + offset[1] * axis[1]) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let foot = [from[0] + share * axis[0], from[1] + share * axis[1]];
    (point[0] - foot[0]).hypot(point[1] - foot[1])
}

pub fn parts(surface: &mcalc_fem::tet::Surface) {
    let kind = |curve: &Curve| match curve {
        Curve::Polygon(points) => format!("polygon {}", points.len()),
        Curve::Circle { .. } => "circle".to_string(),
    };
    for (index, body) in surface.shapes.bodies.iter().enumerate() {
        println!("  body {index}: outer {}", kind(&body.outer));
        if let Some(bore) = &body.bore {
            println!("  body {index}: bore {}", kind(bore));
        }
        if let Some((outer, inner)) = &body.adjoining {
            let inner = inner.as_ref().map(kind);
            println!("  body {index}: adjoining {} {inner:?}", kind(outer));
        }
    }
    for (index, bolt) in surface.shapes.bolts.iter().enumerate() {
        let sink = bolt.sink.as_ref().map(|(curve, _)| kind(curve));
        println!(
            "  bolt {index}: hole {}, head {}, nut {}, sink {sink:?}",
            kind(&bolt.hole),
            kind(&bolt.head),
            kind(&bolt.nut)
        );
    }
    for shell in &surface.shells {
        let bad = shell
            .triangles
            .iter()
            .find(|t| angle(&surface.points, t) < 0.01);
        if let Some(triangle) = bad {
            for corner in triangle {
                let [x, _, z] = surface.points[*corner];
                println!(
                    "    flat corner ({x:.6}, {z:.6}):{}",
                    locate(surface, [x, z])
                );
            }
        }
    }
    for shell in &surface.shells {
        let mut own: Vec<usize> = shell.triangles.iter().flatten().copied().collect();
        own.sort_unstable();
        own.dedup();
        let ys = own.iter().map(|at| surface.points[*at][1]);
        let tall = ys.clone().fold(f64::MIN, f64::max) - ys.fold(f64::MAX, f64::min);
        let mut sizes: Vec<f64> = own
            .iter()
            .map(|at| surface.field.size_at(surface.points[*at]))
            .collect();
        sizes.sort_by(f64::total_cmp);
        let median = sizes[sizes.len() / 2];
        println!(
            "  part {:?}: height {tall:.3}, size {median:.3}, height/size {:.2}, {} triangles, least angle {:.2}",
            shell.part,
            tall / median,
            shell.triangles.len(),
            least_angle(&surface.points, shell)
        );
        let mut rims = String::new();
        for kind in [Face::Bottom, Face::Top] {
            let mut sides: HashMap<[usize; 2], usize> = HashMap::new();
            for (triangle, face) in shell.triangles.iter().zip(&shell.faces) {
                if *face != kind {
                    continue;
                }
                for at in 0..3 {
                    let [a, b] = [triangle[at], triangle[(at + 1) % 3]];
                    *sides.entry([a.min(b), a.max(b)]).or_insert(0) += 1;
                }
            }
            let open = sides.values().filter(|count| **count == 1).count();
            let heights: Vec<f64> = {
                let mut found: Vec<f64> = shell
                    .triangles
                    .iter()
                    .zip(&shell.faces)
                    .filter(|(_, face)| **face == kind)
                    .map(|(t, _)| surface.points[t[0]][1])
                    .collect();
                found.sort_by(f64::total_cmp);
                found.dedup();
                found
            };
            rims += &format!(" {kind:?} rim edges {open} at heights {heights:.3?};");
        }
        println!("    {rims}");
        let mut edges: HashMap<[usize; 2], usize> = HashMap::new();
        for triangle in &shell.triangles {
            for at in 0..3 {
                let [a, b] = [triangle[at], triangle[(at + 1) % 3]];
                *edges.entry([a.min(b), a.max(b)]).or_insert(0) += 1;
            }
        }
        let odd: Vec<(&[usize; 2], &usize)> =
            edges.iter().filter(|(_, uses)| **uses != 2).collect();
        if let Some((edge, uses)) = odd.first() {
            println!(
                "    open shell: {} edges not used twice, e.g. {:?} {:?} used {uses}",
                odd.len(),
                surface.points[edge[0]],
                surface.points[edge[1]]
            );
        }
        let below = flat(&surface.points, shell);
        if !below.is_empty() {
            println!("    below one degree:{below}");
        }
    }
}
