// BoltJointCheck - crates/bjc-fem/examples/same_mesh/body.rs
// Linear models of one meshed body: nodal loads and a rigid coupling.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The first body of the mesh stands alone with its bottom face held. In
//! the first model every node of the top face carries its own force in all
//! three directions. In the second model the top face follows a reference
//! point beside the axis, which carries a force and a moment.

use std::path::Path;

use bjc_fem::element::Elastic;
use bjc_fem::{solve, Mesh};
use bjc_fem::{Dof, Limits, Model};

use crate::deck::Deck;
use crate::record::Record;

/// One body with its own node numbers.
pub struct Part {
    nodes: Vec<[f64; 3]>,
    elements: Vec<[usize; 10]>,
    bottom: Vec<usize>,
    top: Vec<usize>,
}

pub fn part(mesh: &Mesh, body: usize) -> Result<Part, String> {
    let piece = mesh.bodies.get(body).ok_or("no body in the mesh")?;
    let faces = mesh.faces.get(body).ok_or("no faces of the body")?;
    let range = piece.nodes.clone();
    let own = |node: &usize| {
        if range.contains(node) {
            Ok(node - range.start)
        } else {
            Err("an element of the body uses a node of another body".to_string())
        }
    };
    let mut elements = Vec::new();
    for element in &mesh.elements[piece.elements.clone()] {
        let mut nodes = [0; 10];
        for place in 0..10 {
            nodes[place] = own(&element[place])?;
        }
        elements.push(nodes);
    }
    Ok(Part {
        nodes: mesh.nodes[range.clone()].to_vec(),
        elements,
        bottom: faces.bottom.iter().map(own).collect::<Result<_, _>>()?,
        top: faces.top.iter().map(own).collect::<Result<_, _>>()?,
    })
}

fn held(part: &Part, material: Elastic) -> Model {
    let mut model = Model::uniform(part.nodes.clone(), part.elements.clone(), material);
    for axis in 0..3 {
        model.hold(&part.bottom, axis, 0.0);
    }
    model
}

/// A force of its own for every node of the top face.
fn loaded(part: &Part, material: Elastic) -> Model {
    let mut model = held(part, material);
    for (count, node) in part.top.iter().enumerate() {
        let turn = count as f64;
        let force = [
            10.0 * (1.3 * turn).sin(),
            -20.0 + 5.0 * (0.7 * turn).cos(),
            10.0 * (2.1 * turn + 1.0).sin(),
        ];
        for axis in 0..3 {
            let dof = Dof::Node { node: *node, axis };
            model.loads.push((dof, force[axis]));
        }
    }
    model
}

/// The top face coupled to a point beside the axis and above the face.
fn coupled(part: &Part, material: Elastic) -> Model {
    let mut model = held(part, material);
    let count = part.top.len().max(1) as f64;
    let mean = |axis: usize| {
        part.top
            .iter()
            .map(|node| part.nodes[*node][axis])
            .sum::<f64>()
            / count
    };
    let point = [mean(0) + 3.0, mean(1) + 7.0, mean(2) - 2.0];
    let coupling = model.couple(point, &part.top);
    let load = [300.0, -2000.0, 150.0, 4000.0, 1500.0, -2500.0];
    for component in 0..6 {
        let dof = Dof::Reference {
            coupling,
            component,
        };
        model.loads.push((dof, load[component]));
    }
    model
}

fn write(model: &Model, folder: &Path, name: &str) -> Result<(), String> {
    let solution = solve(model, &Limits::default()).map_err(|finding| format!("{finding:?}"))?;
    let deck = Deck::from_model(model)?;
    let mut record = Record::default();
    record.moves(&solution.moves, &solution.references);
    for (support, reaction) in model.supports.iter().zip(&solution.reactions) {
        let (node, axis) = deck.place(support.0);
        record.line(&format!("reaction,{},{},{reaction:e}", node + 1, axis + 1));
    }
    let stats = solution.stats;
    let seconds = stats.assemble_seconds + stats.factor_seconds + stats.solve_seconds;
    record.line(&format!("seconds,{seconds:e}"));
    let input = folder.join(format!("{name}.inp"));
    std::fs::write(&input, deck.text()?)
        .map_err(|error| format!("{}: {error}", input.display()))?;
    record.save(&folder.join(format!("{name}.kernel")))?;
    println!(
        "{name}: {} nodes, {} elements, {} unknowns",
        model.nodes.len(),
        model.elements.len(),
        stats.unknowns
    );
    Ok(())
}

/// Writes both models of the body with their kernel results.
pub fn write_both(mesh: &Mesh, material: Elastic, folder: &Path) -> Result<(), String> {
    let part = part(mesh, 0)?;
    write(&loaded(&part, material), folder, "1-body")?;
    write(&coupled(&part, material), folder, "2-coupled")
}
