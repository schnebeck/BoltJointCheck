// BoltJointCheck - crates/bjc-app/src/joint_diagram/marks.rs
// Lines and words that the joint diagram is made of.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

/// Height of a line of words.
pub(super) const LINE: f32 = 4.2;
const DASH: f32 = 1.4;
/// Most dashes of one line.
const MOST_DASHES: usize = 100;
/// The peak of the forces and the baseline.
pub(super) const TOP: f32 = 11.0;
pub(super) const BASE: f32 = 61.0;

/// What a line stands for; it decides the colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Bolt,
    Parts,
    Axis,
    /// Thin lines that lead to a name.
    Guide,
}

impl Ink {
    /// Red, green and blue of the two colours that carry a meaning; none
    /// takes the colour of the text.
    pub fn colour(self) -> Option<[u8; 3]> {
        match self {
            Ink::Bolt => Some([0x2a, 0x78, 0xd6]),
            Ink::Parts => Some([0xeb, 0x68, 0x34]),
            Ink::Axis | Ink::Guide => None,
        }
    }
}

pub struct Stroke {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub ink: Ink,
    /// Thickness in points.
    pub width: f32,
}

pub struct Word {
    pub text: String,
    /// Upper end of the line of words: its left end, or its right end where
    /// `flush_right` is set.
    pub at: [f32; 2],
    pub flush_right: bool,
}

/// A dashed line as single strokes.
pub(super) fn dashed(from: [f32; 2], to: [f32; 2], ink: Ink, width: f32) -> Vec<Stroke> {
    let way = [to[0] - from[0], to[1] - from[1]];
    let length = way[0].hypot(way[1]);
    let count = ((length / (2.0 * DASH)).ceil() as usize).clamp(1, MOST_DASHES);
    let point = |share: f32| {
        let share = share.min(1.0);
        [from[0] + share * way[0], from[1] + share * way[1]]
    };
    let step = 1.0 / count as f32;
    let dash = |index: usize| Stroke {
        from: point(index as f32 * step),
        to: point((index as f32 + 0.5) * step),
        ink,
        width,
    };
    (0..count).map(dash).collect()
}

/// Heights of the names of levels at `levels`: in their order from the top,
/// `LINE` apart at least and above the baseline.
pub(super) fn spread(levels: &[f32]) -> Vec<f32> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    order.sort_by(|a, b| levels[*a].total_cmp(&levels[*b]));
    let mut places = levels.to_vec();
    let mut lowest = BASE;
    for index in order.iter().rev() {
        places[*index] = places[*index].min(lowest);
        lowest = places[*index] - LINE;
    }
    let mut highest = TOP - LINE;
    for index in &order {
        places[*index] = places[*index].max(highest);
        highest = places[*index] + LINE;
    }
    places
}
