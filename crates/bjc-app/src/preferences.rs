// BoltJointCheck - crates/bjc-app/src/preferences.rs
// Settings of the program that outlast a session.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The program keeps its settings in one file of eframe, `app.ron` in the
//! data folder of the program (on Linux `~/.local/share/boltjointcheck`, on Windows
//! `%APPDATA%\boltjointcheck\data`). eframe itself stores there the size and place
//! of the window, and with them the monitor it opens on, and the memory of
//! egui with the open and closed list entries and the scroll positions.
//! This module adds what belongs to the program: the chosen calculation
//! methods, the shown loads, the parametrization of the solver, the
//! language the user chose and who makes the calculation.

use bjc_core::fem::FemSetup;
use serde::{Deserialize, Serialize};

use crate::author::Author;
use crate::predecessor::MCALC_KEY;
use crate::queue::plan::Plan;
use crate::queue::Queue;
use crate::session::Session;
use crate::ui::mesh_view::ScaleBasis;

/// Key of the settings of the program in the storage of eframe.
const KEY: &str = "bjc_preferences";

/// Settings that the next start takes over.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Whether each calculation method is chosen, in the order of
    /// `CalcKind::ALL`.
    pub methods: Vec<bool>,
    /// Loads shown in the view.
    pub loads: bool,
    /// Bolt loads shown in the view.
    pub bolt_loads: bool,
    /// Parametrization of the solver: mesh, bolt model, coupling of the
    /// heads and the settings of solid bolts. Faces and preload belong to
    /// the project and are not taken over.
    pub solver: Option<FemSetup>,
    /// A graphics card may help the FE solver; none means yes.
    pub card: Option<bool>,
    /// The processor computes large blocks in single precision; none means no.
    pub processor_single: Option<bool>,
    /// Threads of the solver; none takes one per physical core.
    pub threads: Option<usize>,
    /// Code of the chosen language; none follows the system.
    pub language: Option<String>,
    /// Parts that set the colour scale of the FE mesh.
    pub scale: ScaleBasis,
    /// Who makes the calculation, for the report.
    pub author: Author,
    /// The projects of the queue and how they run.
    pub queue: Plan,
}

impl Preferences {
    /// The settings of the running session.
    pub fn of(session: &Session) -> Preferences {
        Preferences {
            methods: session.selections.iter().map(|s| s.enabled).collect(),
            loads: session.shown.loads,
            bolt_loads: session.shown.bolt_loads,
            solver: Some(session.joint.fem),
            card: Some(session.acceleration.card),
            processor_single: Some(session.acceleration.single),
            threads: session.acceleration.threads,
            language: session.language.clone(),
            scale: session.shown.mesh.basis,
            author: session.author.clone(),
            queue: session.queue.plan().clone(),
        }
    }

    /// Takes the settings over into `session`. The solver settings go into
    /// the joint only when `solver` is true, so an opened project keeps its
    /// own.
    pub fn apply(&self, session: &mut Session, solver: bool) {
        for (selection, &enabled) in session.selections.iter_mut().zip(&self.methods) {
            selection.enabled = enabled;
        }
        session.shown.loads = self.loads;
        session.shown.bolt_loads = self.bolt_loads;
        session.acceleration.card = self.card.unwrap_or(true);
        session.acceleration.single = self.processor_single.unwrap_or(false);
        session.acceleration.threads = self.threads.filter(|&count| count > 0);
        session.language = self.language.clone();
        session.shown.mesh.basis = self.scale;
        session.author = self.author.clone();
        session.queue = Queue::new(self.queue.clone());
        if let (true, Some(kept)) = (solver, self.solver) {
            let fem = &mut session.joint.fem;
            fem.mesh = kept.mesh;
            fem.cross_section = kept.cross_section;
            fem.bolt = kept.bolt;
            fem.coupling = kept.coupling;
            fem.solid = kept.solid;
        }
    }

    /// The stored settings, if there are any: the own ones before those that
    /// came with a settings file of MCalc.
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Option<Preferences> {
        let storage = storage?;
        eframe::get_value(storage, KEY).or_else(|| eframe::get_value(storage, MCALC_KEY))
    }

    /// Writes the settings into the storage.
    pub fn store(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, KEY, self);
    }
}
