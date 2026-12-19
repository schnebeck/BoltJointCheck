// BoltJointCheck - crates/bjc-fem/examples/same_mesh/joint_deck.rs
// Decks and kernel record of one load step of the joint model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The deck holds a linear spring along the bolt axis for every pair that
//! is closed in the kernel's settled state. Its solution has to be the
//! kernel's, and the signs of its gaps show whether that state is the
//! one-sided one: every closed pair overlaps, every open pair is apart.
//! A free deck holds a `GAPUNI` element for every pair in place of these
//! springs, so CalculiX finds the state of the pairs with its own
//! iteration.
//!
//! In the plane a closed pair has the spring of the kernel's last round:
//! the contact stiffness while it sticks, the small stiffness of a sliding
//! pair otherwise, with the constant part of its shear stress as a pair
//! of forces.

use std::path::Path;

use bjc_fem::bolt_entries::split;
use bjc_fem::fem_bolts::FemBolt;
use bjc_fem::outcome::ends;
use fem_contact::beam::forces;
use fem_contact::kernel::{gap, Settled};
use fem_contact::{Dof, Model, Pair};

use crate::bolt_springs::decompose;
use crate::deck::{Deck, Gap, Place, Spring};
use crate::record::Record;

pub struct StepData<'a> {
    pub model: &'a Model,
    pub pairs: &'a [Pair],
    pub bolts: &'a [FemBolt],
    pub settled: &'a Settled,
    pub closed: &'a [bool],
    /// The settled first step when this is the second one.
    pub before: Option<&'a Settled>,
    pub loads: Vec<(Dof, f64)>,
    /// Stiffness per area of a sliding pair in the plane.
    pub sliding: Option<f64>,
    /// Contact stiffness per area along the bolt axis.
    pub normal: f64,
    /// Whether CalculiX decides the state of the pairs itself.
    pub free: bool,
    /// Coefficient of friction of the interface.
    pub friction: Option<f64>,
    /// Time of both steps in the kernel.
    pub seconds: f64,
}

fn end(index: usize, head: bool) -> Dof {
    Dof::Reference {
        coupling: 2 * index + usize::from(head),
        component: 1,
    }
}

/// Spring per area of a closed pair in the plane and the constant part of
/// its shear stress in x and z.
type Plane = Option<(f64, [f64; 2])>;

/// Springs and forces of the closed pairs in the plane.
fn in_plane(data: &StepData, deck: &mut Deck) -> Result<Vec<Plane>, String> {
    let mut planes = Vec::new();
    for (index, pair) in data.pairs.iter().enumerate() {
        if !data.closed[index] {
            planes.push(None);
            continue;
        }
        let per_area = if data.settled.slips[index] {
            data.sliding
                .ok_or("no sliding pair to read the stiffness from")?
        } else {
            pair.stiffness
        };
        let apart = gap(pair, &data.settled.run.moves);
        let stress = data.settled.stresses[index];
        let mut constants = [0.0; 2];
        for (place, axis) in [0, 2].into_iter().enumerate() {
            let constant = stress[1 + place] - per_area * apart[axis];
            constants[place] = constant;
            deck.springs.push(Spring {
                first: (pair.lower, axis),
                second: (pair.upper, axis),
                stiffness: per_area * pair.area,
            });
            deck.loads.push(((pair.upper, axis), -constant * pair.area));
            deck.loads.push(((pair.lower, axis), constant * pair.area));
        }
        planes.push(Some((per_area, constants)));
    }
    Ok(planes)
}

/// The bolts with their whole stiffness matrix in the second step and
/// without its axial part in the first.
fn bolt_springs(data: &StepData, deck: &mut Deck) -> Result<(), String> {
    for (index, bolt) in data.bolts.iter().enumerate() {
        let places = bolt_places(deck, index);
        let (bent, _) = split(&bolt.matrix);
        let matrix = if data.before.is_some() {
            bolt.matrix
        } else {
            bent
        };
        let (springs, grounds) = decompose(&matrix, &places)?;
        deck.springs.extend(springs);
        deck.grounds.extend(grounds);
    }
    Ok(())
}

/// The places of the motions of the foot and the head of a bolt.
fn bolt_places(deck: &Deck, index: usize) -> [Place; 12] {
    std::array::from_fn(|place| {
        deck.place(Dof::Reference {
            coupling: 2 * index + place / 6,
            component: place % 6,
        })
    })
}

fn record(data: &StepData, deck: &Deck, planes: &[Plane]) -> Record {
    let run = &data.settled.run;
    let mut record = Record::default();
    record.moves(&run.moves, &run.references);
    for (index, pair) in data.pairs.iter().enumerate() {
        let stiffness = data.normal * pair.area;
        let closed = u8::from(data.closed[index]);
        let (lower, upper) = (pair.lower + 1, pair.upper + 1);
        let mut line = format!("pair,{lower},{upper},{stiffness:e},{closed}");
        if let (Some((per_area, [x, z])), Some(_)) = (planes[index], data.friction) {
            let friction = pair.friction;
            let slips = u8::from(data.settled.slips[index]);
            let area = pair.area;
            line += &format!(",{area:e},{per_area:e},{x:e},{z:e},{friction:e},{slips}");
        }
        record.line(&line);
    }
    let stretch = |settled: &Settled, index: usize| {
        settled.run.references[2 * index + 1][1] - settled.run.references[2 * index][1]
    };
    for (index, bolt) in data.bolts.iter().enumerate() {
        let foot = deck.place(end(index, false)).0 + 1;
        let head = deck.place(end(index, true)).0 + 1;
        let (axial, start) = match data.before {
            Some(first) => (bolt.section.axial, stretch(first, index)),
            None => (0.0, 0.0),
        };
        let force = bolt.preload + axial * (stretch(data.settled, index) - start);
        let name = bolt.name.replace(',', " ");
        let preload = bolt.preload;
        record.line(&format!(
            "bolt,{name},{foot},{head},{preload:e},{axial:e},{start:e},{force:e}"
        ));
    }
    if let Some(first) = data.before {
        for (index, bolt) in data.bolts.iter().enumerate() {
            beam_lines(&mut record, deck, index, bolt, first, data.settled);
        }
    }
    record.line(&format!("seconds,{:e}", data.seconds));
    record
}

fn joined(values: impl Iterator<Item = String>) -> String {
    values.collect::<Vec<_>>().join(",")
}

/// Places, matrix, the forces that hold the first state and the kernel's
/// end forces of a bolt in the second step.
fn beam_lines(
    record: &mut Record,
    deck: &Deck,
    index: usize,
    bolt: &FemBolt,
    first: &Settled,
    now: &Settled,
) {
    let name = bolt.name.replace(',', " ");
    let places = bolt_places(deck, index);
    let (_, axial) = split(&bolt.matrix);
    let held = forces(&axial, &ends(&first.run, index));
    let total = forces(&bolt.matrix, &ends(&now.run, index));
    let places = joined(
        places
            .iter()
            .map(|(node, axis)| format!("{},{}", node + 1, axis + 1)),
    );
    let matrix = joined(
        bolt.matrix
            .iter()
            .flatten()
            .map(|value| format!("{value:e}")),
    );
    let held_text = joined(held.iter().map(|value| format!("{value:e}")));
    let own = joined((0..12).map(|place| format!("{:e}", total[place] - held[place])));
    record.line(&format!("places,{name},{places}"));
    record.line(&format!("matrix,{name},{matrix}"));
    record.line(&format!("held,{name},{held_text}"));
    record.line(&format!("ends,{name},{own}"));
}

/// Writes the deck of the step and the kernel's result.
pub fn write_step(data: &StepData, folder: &Path, name: &str) -> Result<(), String> {
    let mut deck = Deck::from_model(data.model)?;
    deck.nonlinear = data.free;
    for (dof, value) in &data.loads {
        let place = deck.place(*dof);
        deck.loads.push((place, *value));
    }
    bolt_springs(data, &mut deck)?;
    let planes = in_plane(data, &mut deck)?;
    for (index, pair) in data.pairs.iter().enumerate() {
        if data.free {
            deck.gaps.push(Gap {
                lower: pair.lower,
                upper: pair.upper,
                stiffness: data.normal * pair.area,
            });
        } else if data.closed[index] {
            deck.springs.push(Spring {
                first: (pair.lower, 1),
                second: (pair.upper, 1),
                stiffness: data.normal * pair.area,
            });
        }
    }
    let path = folder.join(format!("{name}.inp"));
    std::fs::write(&path, deck.text()?).map_err(|error| format!("{}: {error}", path.display()))?;
    record(data, &deck, &planes).save(&folder.join(format!("{name}.kernel")))
}
