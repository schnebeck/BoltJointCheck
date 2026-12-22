// BoltJointCheck - crates/bjc-app/src/fem_messages.rs
// Words for the notes of the finite element calculation and its mesh level.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::coverage::limits;
use bjc_core::fem::{BoltModel, CrossSection, MeshLevel};
use bjc_core::model::Joint;
use bjc_fem::mesh::CutRing;
use bjc_fem::mesh_refine::FEWEST_PAIRS;
use bjc_fem::result::{Analysis, BoltResult, PreloadSource, Sizes};
use bjc_fem::Sliding;

pub use crate::fem_findings::{failure_text, finding_text};
use crate::i18n::{fill, tr};
use crate::texts::{format_number, plain_number};
use crate::ui::method_choice::limit_text;

const PERCENT: f64 = 100.0;
/// Smallest shift of an outline in mm that the notes name.
const WELD_NOTICE: f64 = 0.005;
/// Shift in mm from which the note is a warning.
const WELD_WARNING: f64 = 0.5;

pub fn mesh_text(level: MeshLevel) -> &'static str {
    match level {
        MeshLevel::Coarse => tr("fem.mesh_coarse"),
        MeshLevel::Fine => tr("fem.mesh_fine"),
    }
}

/// A sentence that belongs to the result.
pub struct Note {
    pub text: String,
    /// The reader has to weigh the result with it.
    pub warning: bool,
}

fn plain(text: String) -> Note {
    Note {
        text,
        warning: false,
    }
}

fn warning(text: String) -> Note {
    Note {
        text,
        warning: true,
    }
}

/// Name of the bolt of the ring and the meshed share of its area.
fn ring_share(analysis: &Analysis, ring: &CutRing) -> Option<String> {
    let bolt = analysis.bolts.get(ring.bolt)?;
    let share = format_number(PERCENT * ring.share, 0);
    Some(format!("{} ({share}\u{202f}%)", bolt.name))
}

/// True when a body or a bolt of the joint has an operating temperature
/// other than room temperature.
fn away_from_room(joint: &Joint) -> bool {
    let room = bjc_core::model::ROOM_TEMPERATURE;
    let bodies = joint.bodies.iter().map(|body| body.temperature);
    let kinds = joint.used_fasteners();
    let bolts = kinds.iter().map(|kind| joint.fasteners[*kind].temperature);
    bodies.chain(bolts).any(|temperature| temperature != room)
}

/// The note on the interface pairs around the bolts: the coarse level
/// refined, or a bolt with fewer pairs than the coarse level aims at. A
/// single bolt owns all pairs, so the count matters only with more bolts.
fn pair_note(sizes: &Sizes, bolts: usize) -> Option<Note> {
    let (fewest, wanted) = (sizes.pairs_per_bolt, FEWEST_PAIRS);
    let numbers = [wanted.to_string(), fewest.to_string()];
    if bolts > 1 && fewest > 0 && fewest < wanted {
        return Some(warning(fill(
            "fem.note_few_pairs",
            &[&numbers[1], &numbers[0]],
        )));
    }
    sizes
        .refined
        .then(|| plain(fill("fem.note_refined", &[&numbers[0], &numbers[1]])))
}

/// What the reader has to know to judge the tables: the preload, the
/// assumptions of the model and where they do not hold.
pub fn notes(joint: &Joint, analysis: &Analysis) -> Vec<Note> {
    let mut notes = Vec::new();
    for limit in limits(joint) {
        notes.push(plain(fill("coverage.note_fem", &[&limit_text(&limit)])));
    }
    let given = |kind: &bjc_fem::result::TypeResult| kind.source == PreloadSource::Given;
    match analysis.types.iter().find(|kind| given(kind)) {
        Some(kind) => {
            let preload = format_number(kind.preload, 0);
            notes.push(plain(fill("fem.note_preload_given", &[&preload])));
        }
        None => notes.push(plain(tr("fem.note_preload_smallest").to_string())),
    }
    let model = match joint.fem.bolt {
        BoltModel::Solid => "fem.note_model_solid",
        BoltModel::Guideline | BoltModel::Cylinder => "fem.note_model",
    };
    notes.push(plain(tr(model).to_string()));
    if away_from_room(joint) {
        notes.push(plain(tr("fem.note_thermal").to_string()));
    }
    if analysis.seals.iter().any(|seal| seal.follows) {
        notes.push(plain(tr("fem.note_seal").to_string()));
    }
    notes.extend(crate::messages::span_state_note(analysis).map(plain));
    notes.extend(
        crate::fem_introduction::notes(joint, analysis)
            .into_iter()
            .map(plain),
    );
    if joint.fem.cross_section == CrossSection::Free {
        notes.push(plain(tr("fem.note_cross_free").to_string()));
    }
    match analysis.sliding {
        Sliding::Followed => {
            let friction = plain_number(analysis.friction);
            notes.push(plain(fill("fem.note_slide", &[&friction])));
        }
        Sliding::Sticking => notes.push(plain(tr("fem.note_stick").to_string())),
        Sliding::Unsettled => notes.push(warning(tr("fem.note_unsettled").to_string())),
    }
    let sizes = &analysis.sizes;
    let level = mesh_text(joint.fem.mesh);
    notes.push(plain(fill("fem.note_run", &[level])));
    let undecided = sizes.undecided.into_iter().max().unwrap_or(0);
    if undecided > 0 {
        let count = undecided.to_string();
        notes.push(plain(fill("fem.note_undecided", &[&count])));
    }
    if sizes.steady.contains(&true) {
        let percent = format_number(100.0 * sizes.steady_tolerance, 2);
        notes.push(plain(fill("fem.note_steady", &[&percent])));
    }
    if sizes.coarsened {
        notes.push(warning(tr("fem.note_coarsened").to_string()));
    }
    if sizes.plain_rings {
        notes.push(warning(tr("fem.note_plain_rings").to_string()));
    }
    notes.extend(pair_note(sizes, analysis.bolts.len()));
    if let Some(ceiling) = sizes.above {
        let nodes = sizes.nodes.to_string();
        let ceiling = ceiling.to_string();
        notes.push(warning(fill("fem.note_above", &[&nodes, &ceiling])));
    }
    for (nut, key) in [(false, "fem.note_cut_head"), (true, "fem.note_cut_nut")] {
        let rings = analysis.rings.iter().filter(|ring| ring.nut == nut);
        let listed: Vec<String> = rings
            .filter_map(|ring| ring_share(analysis, ring))
            .collect();
        if !listed.is_empty() {
            notes.push(warning(fill(key, &[&listed.join(", ")])));
        }
    }
    if sizes.welded >= WELD_NOTICE {
        let moved = format_number(sizes.welded, 2);
        let text = fill("fem.note_welded", &[&moved]);
        let far = sizes.welded >= WELD_WARNING;
        notes.push(if far { warning(text) } else { plain(text) });
    }
    if let Some(bolt) = least_slip(analysis).filter(|_| analysis.sliding != Sliding::Followed) {
        let safety = format_number(bolt.slip.safety, 2);
        notes.push(warning(fill("fem.note_sliding", &[&bolt.name, &safety])));
    }
    notes
}

/// The bolt with the smallest safety against slipping, where that safety
/// is one or less.
fn least_slip(analysis: &Analysis) -> Option<&BoltResult> {
    let bolts = analysis.bolts.iter().filter(|bolt| bolt.slip.safety <= 1.0);
    bolts.min_by(|one, other| one.slip.safety.total_cmp(&other.slip.safety))
}
