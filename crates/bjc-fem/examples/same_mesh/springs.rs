// BoltJointCheck - crates/bjc-fem/examples/same_mesh/springs.rs
// Spring, ground spring and gap elements of a deck.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Springs with the same axes and stiffness share one element set. A gap
//! becomes a `GAPUNI` element along the y axis: CalculiX models it as the
//! linear pressure-overclosure law of its contact, with the stiffness of
//! the pair and a tension that fades to `TENSION` far apart.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::deck::{number, Deck};

/// Force of an open gap far apart in N, the smallest CalculiX takes well.
const TENSION: f64 = 1e-6;

/// Writes the elements after `count` elements of the mesh.
pub fn write(deck: &Deck, count: usize, text: &mut String) {
    let mut element = count;
    let mut set = 0;
    let mut groups: BTreeMap<(usize, usize, String), Vec<(usize, usize)>> = BTreeMap::new();
    for spring in deck.springs.iter().filter(|spring| spring.stiffness != 0.0) {
        let key = (spring.first.1, spring.second.1, number(spring.stiffness));
        groups
            .entry(key)
            .or_default()
            .push((spring.first.0, spring.second.0));
    }
    for ((first, second, stiffness), ends) in &groups {
        set += 1;
        let _ = writeln!(text, "*ELEMENT, TYPE=SPRING2, ELSET=S{set}");
        for (near, far) in ends {
            element += 1;
            let _ = writeln!(text, "{element}, {}, {}", near + 1, far + 1);
        }
        let _ = writeln!(text, "*SPRING, ELSET=S{set}");
        let _ = writeln!(text, "{}, {}", first + 1, second + 1);
        let _ = writeln!(text, "{stiffness}");
    }
    let mut grounds: BTreeMap<(usize, String), Vec<usize>> = BTreeMap::new();
    for ((node, axis), stiffness) in deck.grounds.iter().filter(|ground| ground.1 != 0.0) {
        grounds
            .entry((*axis, number(*stiffness)))
            .or_default()
            .push(*node);
    }
    for ((axis, stiffness), nodes) in &grounds {
        set += 1;
        let _ = writeln!(text, "*ELEMENT, TYPE=SPRING1, ELSET=S{set}");
        for node in nodes {
            element += 1;
            let _ = writeln!(text, "{element}, {}", node + 1);
        }
        let _ = writeln!(text, "*SPRING, ELSET=S{set}\n{}\n{stiffness}", axis + 1);
    }
    let mut gaps: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for gap in &deck.gaps {
        gaps.entry(number(gap.stiffness))
            .or_default()
            .push((gap.lower, gap.upper));
    }
    for (stiffness, ends) in &gaps {
        set += 1;
        let _ = writeln!(text, "*ELEMENT, TYPE=GAPUNI, ELSET=S{set}");
        for (lower, upper) in ends {
            element += 1;
            let _ = writeln!(text, "{element}, {}, {}", lower + 1, upper + 1);
        }
        let tension = number(TENSION);
        let _ = writeln!(
            text,
            "*GAP, ELSET=S{set}\n0., 0., 1., 0., , {stiffness}, {tension}"
        );
    }
}
