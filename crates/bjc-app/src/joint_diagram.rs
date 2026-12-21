// BoltJointCheck - crates/bjc-app/src/joint_diagram.rs
// The joint diagram as lines and words, for the results and the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two panels share one scale: the smallest and the largest preload in
//! service. The force runs upwards, the change in length sideways. From the
//! preload F_V the line of the bolt falls to the left, the one of the
//! clamped parts to the right. The bar beside the peak is the axial load: its
//! upper part adds to the bolt load, its lower part leaves the interface.
//!
//! Places are millimetres on the page, counted from the upper left corner
//! of a panel; y runs downwards.

mod marks;

use bjc_core::calc::single::diagram::{JointDiagram, State};

use self::marks::{dashed, spread, BASE, LINE, TOP};
pub use self::marks::{Ink, Stroke, Word};
use crate::i18n::{fill, tr};
use crate::markup;
use crate::texts::format_number;

/// Width and height of a panel with its title and its notes.
pub const PANEL: [f32; 2] = [83.0, 85.0];
/// Height of a letter of the words, as a size in points.
pub const WORD_SIZE: f32 = 8.0;
const N_PER_KN: f64 = 1000.0;
const MICROMETRES_PER_MM: f64 = 1000.0;
const LEFT: f32 = 1.0;
/// Width of the triangle of the larger preload.
const SPREAD: f64 = 44.0;
/// Where the names of the levels start.
const NAMES: f32 = 54.0;

pub struct Panel {
    pub strokes: Vec<Stroke>,
    pub words: Vec<Word>,
}

pub struct Drawing {
    pub caption: String,
    pub panels: [Panel; 2],
}

/// Millimetres on the page per newton and per millimetre of elongation.
struct Scale {
    force: f64,
    length: f64,
    /// Place of the peak along the page.
    peak: f32,
}

impl Scale {
    fn of(diagram: &JointDiagram) -> Scale {
        let states = [&diagram.smallest, &diagram.largest];
        let highest = states
            .iter()
            .flat_map(|state| [state.bolt_load(), state.preload, state.clamp()])
            .fold(diagram.required, f64::max);
        let preload = states[0].preload.max(states[1].preload);
        let length = SPREAD / (preload * (diagram.bolt + diagram.parts));
        Scale {
            force: f64::from(BASE - TOP) / highest,
            length,
            peak: LEFT + (preload * diagram.bolt * length) as f32,
        }
    }

    /// Height of a force; a force below zero stays on the baseline.
    fn y(&self, force: f64) -> f32 {
        BASE - (force.max(0.0) * self.force) as f32
    }
}

fn kilonewtons(force: f64) -> String {
    format_number(force / N_PER_KN, 1)
}

/// Name of a level, its force and whether its line is dashed.
type Level = (&'static str, f64, bool);

fn panel(
    title: &'static str,
    diagram: &JointDiagram,
    state: &State,
    scale: &Scale,
    levels: &[Level],
) -> Panel {
    let line = |from, to, ink, width| Stroke {
        from,
        to,
        ink,
        width,
    };
    let peak = [scale.peak, scale.y(state.preload)];
    let elongations = [state.preload * diagram.bolt, state.preload * diagram.parts];
    let [stretch, squeeze] = elongations.map(|value| (value * scale.length) as f32);
    let bar = scale.peak + (state.additional * diagram.bolt * scale.length) as f32;
    let top = [bar, scale.y(state.bolt_load())];
    let middle = [bar, peak[1]];
    let bottom = [bar, scale.y(state.clamp())];
    let mut strokes = vec![
        line([LEFT, BASE], [NAMES - 4.0, BASE], Ink::Axis, 0.8),
        line([peak[0] - stretch, BASE], peak, Ink::Bolt, 1.6),
        line([peak[0] + squeeze, BASE], peak, Ink::Parts, 1.6),
    ];
    strokes.extend(dashed(peak, [peak[0], BASE], Ink::Guide, 0.4));
    strokes.extend(dashed(peak, top, Ink::Bolt, 1.0));
    strokes.push(line(middle, top, Ink::Bolt, 3.0));
    strokes.push(line(middle, bottom, Ink::Parts, 3.0));

    let word = |text: String, at: [f32; 2], flush_right: bool| Word {
        text,
        at,
        flush_right,
    };
    let heights: Vec<f32> = levels.iter().map(|level| scale.y(level.1)).collect();
    let mut words = vec![word(tr(title).to_string(), [LEFT, 0.0], false)];
    for ((key, force, is_dashed), (height, place)) in
        levels.iter().zip(heights.iter().zip(spread(&heights)))
    {
        let bend = [NAMES - 4.0, *height];
        match is_dashed {
            true => strokes.extend(dashed([LEFT, *height], bend, Ink::Guide, 0.8)),
            false => strokes.push(line([bar.min(peak[0]), *height], bend, Ink::Guide, 0.4)),
        }
        strokes.push(line(bend, [NAMES - 0.8, place], Ink::Guide, 0.4));
        let text = fill(key, &[&kilonewtons(*force)]);
        words.push(word(text, [NAMES, place - LINE / 2.0], false));
    }
    let below = BASE + 1.0;
    let micrometres = elongations.map(|value| format_number(value * MICROMETRES_PER_MM, 0));
    let stretched = fill("diagram.stretch", &[&micrometres[0]]);
    let squeezed = fill("diagram.squeeze", &[&micrometres[1]]);
    words.push(word(stretched, [peak[0] - 1.0, below], true));
    words.push(word(squeezed, [peak[0] + 1.0, below], false));

    let bolt = markup::literal(&state.bolt);
    let notes = [
        (
            fill("diagram.axial", &[&bolt, &kilonewtons(state.axial())]),
            None,
        ),
        (
            fill("diagram.additional", &[&kilonewtons(state.additional)]),
            Some(Ink::Bolt),
        ),
        (
            fill("diagram.relieved", &[&kilonewtons(state.relieved)]),
            Some(Ink::Parts),
        ),
    ];
    for (index, (text, ink)) in notes.into_iter().enumerate() {
        let height = below + (index as f32 + 1.6) * LINE;
        if let Some(ink) = ink {
            let level = height + LINE / 2.0;
            strokes.push(line([LEFT, level], [LEFT + 3.0, level], ink, 3.0));
        }
        let indent = if ink.is_some() { 5.0 } else { 0.0 };
        words.push(word(text, [LEFT + indent, height], false));
    }
    Panel { strokes, words }
}

/// The drawing of `diagram`; none without forces to draw.
pub fn drawing(diagram: &JointDiagram) -> Option<Drawing> {
    let [smallest, largest] = [&diagram.smallest, &diagram.largest];
    let resilient = diagram.bolt > 0.0 && diagram.parts > 0.0;
    if !resilient || smallest.preload <= 0.0 || largest.preload <= 0.0 {
        return None;
    }
    let scale = Scale::of(diagram);
    let mut lower = vec![
        ("diagram.preload_min", smallest.preload, false),
        ("diagram.clamp", smallest.clamp(), false),
    ];
    if diagram.required > 0.0 {
        lower.push(("diagram.required", diagram.required, true));
    }
    let warm = largest.preload > diagram.permitted * (1.0 + 1e-9);
    let preload = match warm {
        true => "diagram.preload_warm",
        false => "diagram.preload_max",
    };
    let upper = [
        ("diagram.bolt_load", largest.bolt_load(), false),
        (preload, largest.preload, false),
    ];
    Some(Drawing {
        caption: fill("diagram.caption", &[&markup::literal(&diagram.fastener)]),
        panels: [
            panel("diagram.smallest", diagram, smallest, &scale, &lower),
            panel("diagram.largest", diagram, largest, &scale, &upper),
        ],
    })
}
