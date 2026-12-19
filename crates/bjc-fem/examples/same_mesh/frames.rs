// BoltJointCheck - crates/bjc-fem/examples/same_mesh/frames.rs
// Nodes with an own frame as local systems of a deck.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The kernel gives a node an own frame for its supports only. CalculiX
//! takes a `*TRANSFORM` per node, with the first axis of the frame as the
//! point on its local x axis and the second as the point in its local x-y
//! plane. A transformed node reads every degree of freedom in its local
//! system, so such a node may carry nothing but supports: no equation, no
//! spring and no load.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::deck::{number, Deck};

/// Fails when a node with a frame takes part in more than its supports.
pub fn check(deck: &Deck) -> Result<(), String> {
    let framed: HashSet<usize> = deck.frames.iter().map(|frame| frame.0).collect();
    if framed.is_empty() {
        return Ok(());
    }
    let mut used: Vec<usize> = Vec::new();
    used.extend(deck.equations().iter().flatten().map(|term| term.0 .0));
    for spring in &deck.springs {
        used.push(spring.first.0);
        used.push(spring.second.0);
    }
    used.extend(deck.grounds.iter().map(|ground| ground.0 .0));
    for gap in &deck.gaps {
        used.push(gap.lower);
        used.push(gap.upper);
    }
    used.extend(deck.loads.iter().map(|load| load.0 .0));
    match used.iter().find(|node| framed.contains(node)) {
        Some(node) => Err(format!(
            "node {} has a frame and more than supports",
            node + 1
        )),
        None => Ok(()),
    }
}

/// One node set and one transformation per node with a frame.
pub fn write(deck: &Deck, text: &mut String) {
    for (node, axes) in &deck.frames {
        let name = format!("NF{}", node + 1);
        let _ = writeln!(text, "*NSET, NSET={name}\n{}", node + 1);
        let words: Vec<String> = axes[..2]
            .iter()
            .flatten()
            .map(|value| number(*value))
            .collect();
        let _ = writeln!(
            text,
            "*TRANSFORM, NSET={name}, TYPE=R\n{}",
            words.join(", ")
        );
    }
}
