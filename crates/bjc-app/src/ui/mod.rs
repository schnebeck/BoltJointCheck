// BoltJointCheck - crates/bjc-app/src/ui/mod.rs
// Parts of the user interface: input tables, joint views, result tables.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod bedded_choice;
mod bolt_choice;
mod bolt_line;
pub mod bolt_marks;
pub mod bolt_places;
pub mod camera;
mod canvas;
mod cells;
pub mod dialogs;
mod eccentric_sketch;
pub mod file_drop;
pub mod files;
pub mod hint;
pub mod input_adjoining;
mod input_assembly;
mod input_bodies;
mod input_counterbore;
mod input_countersink;
mod input_eccentric;
mod input_endurance;
mod input_fastener;
mod input_fasteners;
pub mod input_fem;
pub mod input_fem_solid;
mod input_fittings;
mod input_groove;
mod input_group;
mod input_hot_bodies;
pub mod input_issues;
mod input_loading;
mod input_loads;
pub mod input_materials;
mod input_oring;
mod input_outer;
pub mod input_patterns;
mod input_shank;
mod input_shearing;
mod input_steps;
pub mod input_tightening;
mod input_yielding;
pub mod inputs;
pub mod language_choice;
pub mod list_choice;
pub mod load_marks;
pub mod marks;
pub mod mesh_colors;
pub(crate) mod mesh_legend;
pub mod mesh_paint;
mod mesh_rods;
pub mod mesh_view;
pub mod method_choice;
pub mod moment_marks;
pub mod navigation;
pub mod norm_marks;
pub mod number_field;
mod pattern_columns;
mod pattern_form;
mod pattern_preview;
pub mod pattern_wizard;
mod report_fields;
mod result_checks;
mod result_diagram;
mod result_fem;
mod result_verdict;
pub mod results;
pub mod scene;
pub mod scene_adjoining;
pub mod scene_bores;
pub mod scene_bounds;
mod scene_fittings;
mod scene_groove;
mod scene_head;
mod scene_oring;
pub mod seat_choice;
mod sizing_comparison;
mod sizing_notes;
mod sizing_tables;
pub mod sizing_window;
pub mod solid;
mod solid_paint;
pub mod speed_panel;
pub mod status;
pub mod support_marks;
pub mod tag_places;
pub mod type_choice;
pub mod unsaved_dialog;
pub mod views;
mod wizard_bolt;
