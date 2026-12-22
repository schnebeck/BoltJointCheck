// BoltJointCheck - crates/bjc-fem/src/lib.rs
// Finite element kernel of BoltJointCheck: mesher with mesh check, elements and solver.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The mesher turns a joint into ten-node tetrahedra: one triangulation of
//! the plan for the whole stack, piled into layers per body. Bodies share no
//! nodes; coincident node pairs at the interfaces, bearing rings and hole
//! walls come as node sets. Every mesh passes the mesh check before it is
//! handed out, and every refusal carries a named finding.
//!
//! The free tetrahedral mesher fills the surfaces of the joint with the
//! library `tet-mesher`. The finite element kernel, the library
//! `fem-contact`, assembles ten-node tetrahedra with couplings and
//! prescribed displacements, settles the contact of the interfaces in
//! rounds and solves with a sparse Cholesky factorisation; the modules here
//! add what belongs to bolted joints: bolts, O-rings, the end of the rounds
//! on steady results, supports and results.

#![allow(clippy::needless_range_loop)]

pub mod analysis;
pub mod balance;
pub mod beam_chain;
pub mod bolt_clamp;
pub mod bolt_entries;
pub mod bolt_sets;
pub mod ceiling;
pub mod chamfers;
pub mod check_measure;
pub mod check_rings;
pub mod check_topology;
pub mod cone;
pub mod cone_bearing;
pub mod contact;
pub mod extrude;
pub mod extrude_adjoining;
pub mod fem_bolts;
pub mod fem_setup;
pub mod finding;
pub mod frame;
pub mod frame_adjoining;
pub mod frame_room;
pub mod frame_weld;
pub mod free_hold;
pub mod free_parts;
pub mod imported;
pub mod imported_sets;
pub mod joint_model;
pub mod layers;
pub mod load_step;
pub mod mesh;
pub mod mesh_refine;
pub mod mesher;
pub mod msh;
pub mod options;
pub mod outcome;
pub mod outline;
pub mod pair_areas;
pub mod pair_count;
pub mod plan;
pub mod result;
pub mod run_parts;
pub mod seal;
pub mod seal_result;
pub mod seal_share;
pub mod sets;
pub mod sets_adjoining;
pub mod settings;
pub mod settle_gauge;
pub mod slip_mode;
pub mod slip_safety;
pub mod solid_bolts;
pub mod solid_cone;
pub mod solid_couple;
pub mod solid_cut;
mod solid_levels;
pub mod solid_mesh;
pub mod solid_section;
pub mod solid_shape;
pub mod solid_span;
pub mod solid_tie;
pub mod step_results;
pub mod steps;
pub mod support;
pub mod surface;
mod surface_contact;
mod surface_rods;
pub mod tet;
pub mod thread_span;
pub mod trace;
mod wall_loops;
mod washer_outline;
pub mod washers;
pub mod watch;
pub mod weld;
pub mod weld_near;
pub mod weld_path;
pub mod weld_side;
pub mod weld_spot;

pub use analysis::analyse;
pub use fem_bolts::BoltMode;
pub use fem_contact::{accel, beam, element, friction, kernel};
pub use fem_contact::{solve, Coupling, Dof, Limits, Model, Solution};
pub use finding::Finding;
pub use joint_model::joint_model;
pub use mesh::Mesh;
pub use mesher::mesh_joint;
pub use options::{Friction, Options};
pub use result::{Analysis, Sliding};
pub use settings::MeshSettings;
pub use watch::{Progress, Step, Stop};
