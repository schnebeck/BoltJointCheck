// MCalc - crates/mcalc-app/src/report/fasteners.rs
// Report tables of the fastener types.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A table has one column for every fastener type. A line that no type of
//! the table has a value for is left out. More types than fit the width of
//! the page go into further tables.

use mcalc_core::assembly::JointKind;
use mcalc_core::countersunk::Countersunk;
use mcalc_core::fastener::Fastener;
use mcalc_core::fittings::Washer;
use mcalc_core::model::Joint;
use mcalc_core::shank::MAX_SECTIONS;

use super::content::TextTable;
use crate::i18n::{fill, tr};
use crate::texts::{head_kind_text, plain_number as number, thread_name, turned_text};

/// Largest number of types in one table.
const TYPES_PER_TABLE: usize = 3;
/// The amount of embedding is stored in mm and reported in micrometres.
const MM_PER_MICROMETRE: f64 = 0.001;
const UNIT_LENGTH: &str = "mm";
const UNIT_STRESS: &str = "MPa";

/// Name and value of one size of a countersunk head.
type CountersinkField = (&'static str, fn(&Countersunk) -> f64);
/// Name, unit and value of one size of a washer.
type WasherField = (&'static str, &'static str, fn(&Washer) -> f64);

/// The lines of one table and the types of its columns.
struct Lines<'a> {
    kinds: &'a [Fastener],
    rows: Vec<Vec<String>>,
}

impl Lines<'_> {
    fn text(&mut self, name: &str, unit: &str, cell: impl Fn(&Fastener) -> Option<String>) {
        let cells: Vec<Option<String>> = self.kinds.iter().map(cell).collect();
        if cells.iter().all(Option::is_none) {
            return;
        }
        let mut row = vec![name.to_string()];
        row.extend(cells.into_iter().map(Option::unwrap_or_default));
        row.push(unit.to_string());
        self.rows.push(row);
    }

    fn value(&mut self, key: &'static str, unit: &str, cell: impl Fn(&Fastener) -> Option<f64>) {
        self.text(tr(key), unit, |kind| cell(kind).map(number));
    }

    fn label(&mut self, key: &'static str, cell: impl Fn(&Fastener) -> &'static str) {
        self.text(tr(key), "", |kind| Some(cell(kind).to_string()));
    }

    /// Lines of the washer that `pick` finds at a type; every name carries
    /// the place of the washer.
    fn washer(&mut self, place: &'static str, pick: impl Fn(&Fastener) -> Option<&Washer>) {
        let fields: [WasherField; 5] = [
            ("assembly.washer_inner", UNIT_LENGTH, |washer| washer.inner),
            ("assembly.washer_outer", UNIT_LENGTH, |washer| washer.outer),
            ("assembly.washer_thickness", UNIT_LENGTH, |washer| {
                washer.thickness
            }),
            ("assembly.washer_limit", UNIT_STRESS, |washer| {
                washer.limit_pressure
            }),
            ("assembly.washer_modulus", UNIT_STRESS, |washer| {
                washer.modulus
            }),
        ];
        for (key, unit, field) in fields {
            let name = fill("report.washer_value", &[tr(place), tr(key)]);
            self.text(&name, unit, |kind| pick(kind).map(field).map(number));
        }
    }
}

fn bolt_lines(lines: &mut Lines) {
    let length = UNIT_LENGTH;
    lines.text(tr("input.thread"), "", |kind| {
        Some(thread_name(kind.diameter, kind.pitch))
    });
    lines.label("assembly.head_kind", |kind| head_kind_text(kind.head_kind));
    lines.label("assembly.strength", |kind| kind.strength.designation());
    lines.value("assembly.head_diameter", length, |kind| {
        Some(kind.bearing_diameter())
    });
    lines.value("assembly.hole_diameter", length, |kind| {
        Some(kind.hole_diameter)
    });
    lines.value("assembly.shank_length", length, |kind| {
        Some(kind.shank_length)
    });
    lines.value("assembly.fitted_diameter", length, |kind| {
        kind.fitted.then_some(kind.hole_diameter)
    });
    lines.value("assembly.bolt_temperature", tr("unit.celsius"), |kind| {
        Some(kind.temperature)
    });
    lines.value("assembly.bolt_expansion", tr("unit.expansion"), |kind| {
        Some(kind.expansion)
    });
    lines.value("assembly.bolt_length", length, |kind| {
        Some(kind.bolt_length)
    });
    lines.value("assembly.outer_diameter", length, |kind| {
        Some(kind.outer_diameter)
    });
    lines.value("assembly.base_diameter", length, |kind| {
        Some(kind.base_diameter)
    });
    lines.value("assembly.modulus_bolt", UNIT_STRESS, |kind| {
        Some(kind.modulus_bolt)
    });
    lines.value("assembly.friction_thread", "", |kind| {
        Some(kind.friction_thread)
    });
    lines.value("assembly.friction_head", "", |kind| {
        Some(kind.friction_head)
    });
    lines.value("assembly.tightening_factor", "", |kind| {
        Some(kind.tightening_factor)
    });
    lines.value("assembly.utilization", "", |kind| Some(kind.utilization));
    lines.value("assembly.embedding", tr("unit.micrometre"), |kind| {
        Some(kind.embedding / MM_PER_MICROMETRE)
    });
    lines.value("assembly.counterbore_depth", length, |kind| {
        kind.counterbore.map(|bore| bore.depth)
    });
    lines.value("assembly.counterbore_diameter", length, |kind| {
        kind.counterbore.map(|bore| bore.diameter)
    });
    countersink_lines(lines);
    shank_lines(lines);
}

/// Sections of the shank, bore, rolling and load cycles, own friction
/// radius and the values of a tightening beyond the yield point.
fn shank_lines(lines: &mut Lines) {
    for index in 0..MAX_SECTIONS {
        let name = fill("shank.report_row", &[&(index + 1).to_string()]);
        lines.text(&name, UNIT_LENGTH, |kind| {
            let section = kind.shank_sections.get(index)?;
            Some(format!(
                "{} / {}",
                number(section.length),
                number(section.diameter)
            ))
        });
    }
    lines.value("shank.bore", UNIT_LENGTH, |kind| kind.bore);
    lines.text("endurance.rolled_after", "", |kind| {
        kind.endurance.rolled_after.then(|| "SG".to_string())
    });
    lines.value("endurance.cycles", "", |kind| kind.endurance.cycles);
    lines.value("assembly.bolt_modulus_hot", "MPa", |kind| kind.modulus_hot);
    lines.value("shank.friction_radius", UNIT_LENGTH, |kind| {
        kind.friction_radius
    });
    lines.value("yielding.friction_max", "", |kind| {
        kind.beyond_yield.map(|values| values.friction_thread_max)
    });
    lines.value("yielding.hardening", "", |kind| {
        kind.beyond_yield.map(|values| values.hardening)
    });
}

/// Head and countersink of the countersunk types.
fn countersink_lines(lines: &mut Lines) {
    let fields: [CountersinkField; 7] = [
        ("assembly.countersink_theoretical", |head| {
            head.head_theoretical
        }),
        ("assembly.countersink_head_max", |head| head.head_max),
        ("assembly.countersink_head_min", |head| head.head_min),
        ("assembly.countersink_height", |head| head.head_height),
        ("assembly.countersink_transition", |head| head.transition),
        ("assembly.countersink_diameter", |head| head.sink_diameter),
        ("assembly.countersink_depth", |head| head.sink_depth),
    ];
    let sized = |kind: &Fastener| kind.cone().and(kind.countersunk);
    for (key, field) in fields {
        lines.value(key, UNIT_LENGTH, |kind| {
            sized(kind).map(|head| field(&head))
        });
    }
    lines.value("assembly.countersink_angle", tr("unit.degree"), |kind| {
        sized(kind).map(|head| head.angle)
    });
}

/// Nut of a through-bolt joint or the bearing surface in the interface of
/// a tapped thread joint, and the washers.
fn fitting_lines(lines: &mut Lines, joint_kind: JointKind) {
    if joint_kind.has_nut() {
        lines.label("assembly.nut_class", |kind| kind.nut.class.designation());
        lines.value("assembly.nut_diameter", UNIT_LENGTH, |kind| {
            Some(kind.nut.bearing_diameter)
        });
        lines.label("assembly.turned", |kind| {
            turned_text(kind.turned_part(joint_kind))
        });
    } else {
        lines.value("assembly.interface_bearing", UNIT_LENGTH, |kind| {
            kind.interface_bearing
        });
    }
    lines.washer("assembly.washer_head", |kind| kind.washer_head.as_ref());
    lines.washer("assembly.washer_nut", |kind| kind.nut_washer(joint_kind));
}

/// `first` is the index of the first type of `kinds` in the joint.
fn table(joint: &Joint, first: usize, kinds: &[Fastener]) -> TextTable {
    let mut lines = Lines {
        kinds,
        rows: Vec::new(),
    };
    let bolts = joint.bolts();
    let count = |index: usize| bolts.iter().filter(|bolt| bolt.fastener == index).count();
    let mut counts = vec![tr("fastener.bolts").to_string()];
    counts.extend((0..kinds.len()).map(|offset| count(first + offset).to_string()));
    counts.push(String::new());
    lines.rows.push(counts);
    bolt_lines(&mut lines);
    fitting_lines(&mut lines, joint.assembly.joint_kind);
    let mut head = vec![tr("col.quantity").to_string()];
    head.extend(kinds.iter().map(|kind| kind.name.clone()));
    head.push(tr("col.unit").to_string());
    let last = head.len() - 1;
    TextTable {
        caption: tr("input.fasteners").to_string(),
        numeric: (0..head.len())
            .map(|index| index > 0 && index < last)
            .collect(),
        head,
        rows: lines.rows,
    }
}

pub fn tables(joint: &Joint) -> Vec<TextTable> {
    let chunks = joint.fasteners.chunks(TYPES_PER_TABLE).enumerate();
    chunks
        .map(|(number, kinds)| table(joint, number * TYPES_PER_TABLE, kinds))
        .collect()
}
