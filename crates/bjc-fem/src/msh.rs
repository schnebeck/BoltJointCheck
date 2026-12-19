// BoltJointCheck - crates/bjc-fem/src/msh.rs
// Reads the ten-node tetrahedra of a Gmsh file in format 4.1 (ASCII).
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

/// Element type of the ten-node tetrahedron in Gmsh.
const TET10: usize = 11;

/// Nodes and tetrahedra of a file. Every tetrahedron carries the first
/// physical tag of its volume; the corners come first, then the six
/// mid-side nodes in the order of the file.
#[derive(Debug, Clone, Default)]
pub struct MshMesh {
    pub nodes: HashMap<usize, [f64; 3]>,
    pub tetrahedra: Vec<(usize, [usize; 10])>,
}

/// Tokens of the section between `$name` and `$Endname`.
fn section<'a>(text: &'a str, name: &str) -> Option<Vec<&'a str>> {
    let start = text.find(&format!("${name}\n"))? + name.len() + 2;
    let end = text[start..].find(&format!("$End{name}"))? + start;
    Some(text[start..end].split_whitespace().collect())
}

struct Cursor<'a> {
    tokens: Vec<&'a str>,
    at: usize,
}

impl Cursor<'_> {
    fn word(&mut self) -> Result<&str, String> {
        let token = self.tokens.get(self.at).ok_or("file ends early")?;
        self.at += 1;
        Ok(token)
    }

    fn count(&mut self) -> Result<usize, String> {
        let word = self.word()?;
        word.parse().map_err(|_| format!("not a count: {word}"))
    }

    fn number(&mut self) -> Result<f64, String> {
        let word = self.word()?;
        word.parse().map_err(|_| format!("not a number: {word}"))
    }

    fn skip(&mut self, count: usize) -> Result<(), String> {
        for _ in 0..count {
            self.word()?;
        }
        Ok(())
    }
}

/// First physical tag of every volume entity.
fn volume_tags(text: &str) -> Result<HashMap<usize, usize>, String> {
    let tokens = section(text, "Entities").ok_or("no entities")?;
    let mut cursor = Cursor { tokens, at: 0 };
    let counts = [
        cursor.count()?,
        cursor.count()?,
        cursor.count()?,
        cursor.count()?,
    ];
    for _ in 0..counts[0] {
        cursor.skip(4)?;
        let physical = cursor.count()?;
        cursor.skip(physical)?;
    }
    let mut tags = HashMap::new();
    for dimension in 1..4 {
        for _ in 0..counts[dimension] {
            let tag = cursor.count()?;
            cursor.skip(6)?;
            let physical = cursor.count()?;
            if physical > 0 && dimension == 3 {
                tags.insert(tag, cursor.count()?);
                cursor.skip(physical - 1)?;
            } else {
                cursor.skip(physical)?;
            }
            let bounding = cursor.count()?;
            cursor.skip(bounding)?;
        }
    }
    Ok(tags)
}

fn read_nodes(text: &str, mesh: &mut MshMesh) -> Result<(), String> {
    let tokens = section(text, "Nodes").ok_or("no nodes")?;
    let mut cursor = Cursor { tokens, at: 0 };
    let blocks = cursor.count()?;
    cursor.skip(3)?;
    for _ in 0..blocks {
        cursor.skip(2)?;
        let parametric = cursor.count()?;
        let count = cursor.count()?;
        let mut tags = Vec::with_capacity(count);
        for _ in 0..count {
            tags.push(cursor.count()?);
        }
        for tag in tags {
            let place = [cursor.number()?, cursor.number()?, cursor.number()?];
            mesh.nodes.insert(tag, place);
            if parametric != 0 {
                return Err("parametric nodes are not read".into());
            }
        }
    }
    Ok(())
}

fn read_elements(
    text: &str,
    tags: &HashMap<usize, usize>,
    mesh: &mut MshMesh,
) -> Result<(), String> {
    let tokens = section(text, "Elements").ok_or("no elements")?;
    let mut cursor = Cursor { tokens, at: 0 };
    let blocks = cursor.count()?;
    cursor.skip(3)?;
    for _ in 0..blocks {
        let dimension = cursor.count()?;
        let entity = cursor.count()?;
        let kind = cursor.count()?;
        let count = cursor.count()?;
        let width = match kind {
            TET10 => 10,
            _ => nodes_of(kind)?,
        };
        let physical = tags.get(&entity).copied();
        for _ in 0..count {
            cursor.skip(1)?;
            let mut nodes = [0usize; 10];
            for slot in 0..width {
                let node = cursor.count()?;
                if kind == TET10 {
                    nodes[slot] = node;
                }
            }
            if let (TET10, 3, Some(tag)) = (kind, dimension, physical) {
                mesh.tetrahedra.push((tag, nodes));
            }
        }
    }
    Ok(())
}

/// Number of nodes of the element types a second order mesh writes.
fn nodes_of(kind: usize) -> Result<usize, String> {
    match kind {
        15 => Ok(1),
        8 => Ok(3),
        9 => Ok(6),
        1 => Ok(2),
        2 => Ok(3),
        4 => Ok(4),
        _ => Err(format!("element type {kind} is not read")),
    }
}

pub fn read(text: &str) -> Result<MshMesh, String> {
    let format = section(text, "MeshFormat").ok_or("no mesh format")?;
    if format.first() != Some(&"4.1") || format.get(1) != Some(&"0") {
        return Err("only format 4.1 ASCII is read".into());
    }
    let tags = volume_tags(text)?;
    let mut mesh = MshMesh::default();
    read_nodes(text, &mut mesh)?;
    read_elements(text, &tags, &mut mesh)?;
    Ok(mesh)
}
