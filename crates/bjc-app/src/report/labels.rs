// BoltJointCheck - crates/bjc-app/src/report/labels.rs
// Places the names in a sketch where they touch no line and no other name.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every name belongs to a round mark. It starts beside the mark in the
//! direction that leads away from the middle of the marks, moves outwards
//! and turns around the mark until it stands free. A name without a free
//! place takes the one with the fewest contacts. Lengths are millimetres on
//! the page, with y downwards.

/// Directions tried around a mark, as turns from the first direction in
/// steps of `TURN`.
const TURNS: [f32; 12] = [
    0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0, 5.0, -5.0, 6.0,
];
const TURN: f32 = std::f32::consts::PI / 6.0;
/// Distances tried in every direction and the step between them.
const STEPS: usize = 16;
const STEP: f32 = 0.6;
/// Way in mm that one step of turning counts as.
const TURN_COST: f32 = 2.5;
/// Free room around a name.
const GAP: f32 = 0.9;

#[derive(Debug, Clone, Copy)]
pub struct Label {
    /// Middle and radius of the mark.
    pub center: [f32; 2],
    pub radius: f32,
    /// First direction; any length.
    pub away: [f32; 2],
    /// Width and height of the name.
    pub size: [f32; 2],
}

/// Upper left and lower right corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Frame {
    pub fn overlaps(&self, other: &Frame) -> bool {
        (0..2).all(|axis| self.min[axis] < other.max[axis] && other.min[axis] < self.max[axis])
    }

    fn wider(&self, room: f32) -> Frame {
        Frame {
            min: self.min.map(|value| value - room),
            max: self.max.map(|value| value + room),
        }
    }

    /// Whether the line from `start` to `end` passes through the frame.
    pub fn meets(&self, start: [f32; 2], end: [f32; 2]) -> bool {
        let [mut enter, mut leave] = [0.0_f32, 1.0_f32];
        for axis in 0..2 {
            let way = end[axis] - start[axis];
            let [low, high] = [self.min[axis] - start[axis], self.max[axis] - start[axis]];
            if way == 0.0 {
                if low > 0.0 || high < 0.0 {
                    return false;
                }
                continue;
            }
            let [first, second] = [low / way, high / way];
            enter = enter.max(first.min(second));
            leave = leave.min(first.max(second));
        }
        enter <= leave
    }
}

/// The frames around a mark, the preferred ones first.
fn candidates(label: &Label) -> Vec<Frame> {
    let length = label.away[0].hypot(label.away[1]);
    let first = if length > 0.0 {
        label.away[1].atan2(label.away[0])
    } else {
        // Without a direction the name stands at the upper right.
        -TURN
    };
    let half = label.size.map(|value| value / 2.0);
    let mut found = Vec::with_capacity(TURNS.len() * STEPS);
    for turn in TURNS {
        let (sine, cosine) = (first + turn * TURN).sin_cos();
        let touching = label.radius + GAP + cosine.abs() * half[0] + sine.abs() * half[1];
        for step in 0..STEPS {
            let way = step as f32 * STEP;
            let reach = touching + way;
            let middle = [
                label.center[0] + cosine * reach,
                label.center[1] + sine * reach,
            ];
            let frame = Frame {
                min: [middle[0] - half[0], middle[1] - half[1]],
                max: [middle[0] + half[0], middle[1] + half[1]],
            };
            found.push((way + turn.abs() * TURN_COST, frame));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, frame)| frame).collect()
}

fn inside(frame: &Frame, page: &Frame) -> bool {
    (0..2).all(|axis| frame.min[axis] >= page.min[axis] && frame.max[axis] <= page.max[axis])
}

/// One frame for every label, in their order, within `page`.
pub fn place(labels: &[Label], outlines: &[Vec<[f32; 2]>], page: &Frame) -> Vec<Frame> {
    let mut placed: Vec<Frame> = Vec::with_capacity(labels.len());
    let sides = |outline: &Vec<[f32; 2]>| {
        let next = outline.iter().cycle().skip(1);
        let pairs = outline.iter().zip(next);
        pairs.map(|(a, b)| [*a, *b]).collect::<Vec<_>>()
    };
    let lines: Vec<[[f32; 2]; 2]> = outlines.iter().flat_map(sides).collect();
    for label in labels {
        let tried: Vec<Frame> = candidates(label)
            .into_iter()
            .filter(|frame| inside(frame, page))
            .collect();
        let contacts = |frame: &Frame| {
            let room = frame.wider(GAP);
            let names = placed.iter().filter(|other| room.overlaps(other)).count();
            let crossed = lines.iter().filter(|[a, b]| room.meets(*a, *b)).count();
            names + crossed
        };
        let free = tried.iter().find(|frame| contacts(frame) == 0);
        let best = free.or_else(|| tried.iter().min_by_key(|frame| contacts(frame)));
        let fallback = Frame {
            min: label.center,
            max: [
                label.center[0] + label.size[0],
                label.center[1] + label.size[1],
            ],
        };
        placed.push(best.copied().unwrap_or(fallback));
    }
    placed
}
