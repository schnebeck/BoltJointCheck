// BoltJointCheck - crates/bjc-app/src/session.rs
// Working state: the edited joint, the selected calculations and the confirmed results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use bjc_core::calc::bedded_fit::{row_fit, RowFit};
use bjc_core::calc::CalcKind;
use bjc_core::coverage::covered;
use bjc_core::document::Document;
use bjc_core::model::Joint;
use bjc_core::validate::{blocks_fem, has_errors, validate, Issue};

use crate::acceleration::Acceleration;
use crate::author::Author;
pub use crate::checked::{CalcRun, Checked, Notice, Selection};
use crate::evidence::Evidence;
use crate::fem_run::FemRun;
use crate::history::History;
use crate::queue::kept::Results;
use crate::queue::Queue;
use crate::samples;
use crate::speed::test::SpeedTest;
use crate::ui::camera::Camera;
use crate::ui::navigation::Navigation;
use crate::ui::queue_window::QueueView;
use crate::ui::views::Shown;
use crate::unsaved::Pending;
use crate::verified;

pub struct Session {
    pub joint: Joint,
    /// What names the joint on the report; no calculation reads it, so a
    /// change keeps the confirmation.
    pub document: Document,
    /// Who makes the calculation; belongs to the settings.
    pub author: Author,
    pub selections: Vec<Selection>,
    /// The finite element calculation, its switch and its result.
    pub fem: FemRun,
    /// Runs that back up the result of `fem`.
    pub evidence: Evidence,
    /// Orientation of the 3D view; it does not belong to the confirmed input.
    pub camera: Camera,
    /// Pointer scheme of the 3D view.
    pub navigation: Navigation,
    /// Marks that the 3D view draws on top of the model.
    pub shown: Shown,
    /// Project file that holds the input, once it is saved or opened.
    pub file: Option<PathBuf>,
    pub notice: Option<Notice>,
    /// What the FE solver may use besides the processor.
    pub acceleration: Acceleration,
    /// The projects that calculate one after the other.
    pub queue: Queue,
    pub queue_view: QueueView,
    /// The speed test of the solver settings.
    pub speed: SpeedTest,
    /// Code of the language the user chose; none follows the system.
    pub language: Option<String>,
    /// What waits for the answer on unsaved changes.
    pub pending: Option<Pending>,
    /// The window closes; no further question on unsaved changes.
    pub closing: bool,
    /// The input as the project file holds it or as it was loaded.
    pub(crate) kept: Joint,
    pub(crate) kept_document: Document,
    /// Steps of the joint and of what names it, so that both go back together.
    history: History<(Joint, Document)>,
    pub(crate) checked: Option<Checked>,
}

/// The joint that the program starts with: the first sample.
fn start_joint() -> Joint {
    let sample = samples::PATTERN.project();
    sample.map_or_else(|_| Joint::example(), |project| project.joint)
}

impl Default for Session {
    fn default() -> Session {
        let selections = CalcKind::ALL
            .iter()
            .map(|&kind| Selection {
                kind,
                enabled: kind != CalcKind::BeddedBeam,
            })
            .collect();
        let joint = start_joint();
        Session {
            history: History::new(&(joint.clone(), Document::default())),
            kept: joint.clone(),
            kept_document: Document::default(),
            pending: None,
            closing: false,
            joint,
            document: Document::default(),
            author: Author::default(),
            selections,
            fem: FemRun::default(),
            evidence: Evidence::default(),
            camera: Camera::default(),
            navigation: Navigation::default(),
            shown: Shown::default(),
            file: None,
            notice: None,
            acceleration: Acceleration::default(),
            queue: Queue::default(),
            queue_view: QueueView::default(),
            speed: SpeedTest::default(),
            language: None,
            checked: None,
        }
    }
}

impl Session {
    /// Takes the input of this moment as the start: no step leads back
    /// behind it and it counts as kept.
    pub fn begin(&mut self) {
        self.history = History::new(&self.input());
        self.keep();
    }

    /// What undo and redo put back.
    fn input(&self) -> (Joint, Document) {
        (self.joint.clone(), self.document.clone())
    }

    fn put_back(&mut self, (joint, document): (Joint, Document)) {
        self.joint = joint;
        self.document = document;
    }

    /// Notes the input for undo. `busy` holds the step back while the user
    /// drags a value or types.
    pub fn settle(&mut self, busy: bool) {
        self.history.note(&self.input(), busy);
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo(&self.input())
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo(&self.input())
    }

    /// Takes the last change of the input back.
    pub fn undo(&mut self) -> bool {
        let mut input = self.input();
        let moved = self.history.undo(&mut input);
        self.put_back(input);
        moved
    }

    /// Repeats the change that was taken back last.
    pub fn redo(&mut self) -> bool {
        let mut input = self.input();
        let moved = self.history.redo(&mut input);
        self.put_back(input);
        moved
    }

    /// Whether the calculation runs with the confirmation. The method of
    /// the load distribution is either the model calculation or the finite
    /// element calculation; with the latter the single-bolt verification
    /// waits for the loads of the model. The bolt row model runs only while
    /// the bolts form a row of equal pitch.
    fn runs(&self, selection: &Selection) -> bool {
        match selection.kind {
            CalcKind::RigidBody => !self.fem.enabled,
            CalcKind::SingleBolt => selection.enabled && !self.fem.enabled,
            CalcKind::BeddedBeam => selection.enabled && row_fit(&self.joint) == RowFit::Row,
        }
    }

    /// Checks the geometry and, if it has no errors, runs the selected calculations.
    pub fn confirm(&mut self) {
        self.follow_coverage();
        let issues = validate(&self.joint);
        self.evidence.clear();
        if self.fem.enabled {
            self.fem.request(&self.joint, blocks_fem(&issues));
        }
        self.check(issues);
    }

    /// Confirms the input with kept finite element results in place of a
    /// calculation.
    pub fn restore(&mut self, results: Results) {
        self.follow_coverage();
        self.fem.hold(&self.joint, results.main);
        self.evidence.hold(&self.joint, results.backing);
        self.check(validate(&self.joint));
    }

    /// Runs the calculations beside the finite element model and keeps all
    /// with the input they belong to.
    fn check(&mut self, issues: Vec<Issue>) {
        let runs = if has_errors(&issues) {
            Vec::new()
        } else {
            self.selections
                .iter()
                .filter(|selection| self.runs(selection))
                .map(|selection| CalcRun::of(selection.kind, &self.joint))
                .collect()
        };
        let controlled = self.fem.enabled && self.verifies() && !has_errors(&issues);
        let control = controlled.then(|| verified::control_tables(&self.joint));
        self.checked = Some(Checked {
            joint: self.joint.clone(),
            selections: self.selections.clone(),
            fem: self.fem.enabled,
            issues,
            runs,
            control: control.flatten(),
        });
    }

    /// Outside the coverage of the model calculation only the FE
    /// calculation distributes the loads.
    fn follow_coverage(&mut self) {
        if !covered(&self.joint) {
            self.fem.enabled = true;
        }
    }

    /// Drops the confirmation as soon as the input differs from the confirmed one.
    /// Returns true when a confirmation was dropped.
    pub fn sync(&mut self) -> bool {
        self.follow_coverage();
        self.fem.sync(&self.joint);
        let Some(checked) = &self.checked else {
            return false;
        };
        let same_choice = checked.selections == self.selections && checked.fem == self.fem.enabled;
        let is_current = checked.joint == self.joint && same_choice;
        if !is_current {
            self.checked = None;
        }
        !is_current
    }

    pub fn checked(&self) -> Option<&Checked> {
        self.checked.as_ref()
    }

    pub fn is_confirmed(&self) -> bool {
        self.checked.as_ref().is_some_and(Checked::is_confirmed)
    }
}
