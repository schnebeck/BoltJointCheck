// BoltJointCheck - crates/bjc-app/src/history.rs
// Steps of the input for undo and redo.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The history holds whole inputs. A step is the input as it stood before a
//! change; a change made while the user still drags or types joins the step
//! that follows when the edit ends.

use std::mem::replace;

use bjc_core::model::Joint;

/// Largest number of steps that are kept; the oldest step is dropped first.
pub const LIMIT: usize = 200;

pub struct History {
    /// The input as it stood after the last step.
    settled: Joint,
    past: Vec<Joint>,
    future: Vec<Joint>,
}

impl History {
    pub fn new(joint: &Joint) -> History {
        History {
            settled: joint.clone(),
            past: Vec::new(),
            future: Vec::new(),
        }
    }

    /// Turns a change against the last step into a step of its own.
    fn commit(&mut self, joint: &Joint) {
        if *joint == self.settled {
            return;
        }
        self.past.push(replace(&mut self.settled, joint.clone()));
        if self.past.len() > LIMIT {
            self.past.remove(0);
        }
        self.future.clear();
    }

    /// Notes the input of this moment. While `busy`, an edit is under way
    /// and the change waits for its end.
    pub fn note(&mut self, joint: &Joint, busy: bool) {
        if !busy {
            self.commit(joint);
        }
    }

    pub fn can_undo(&self, joint: &Joint) -> bool {
        !self.past.is_empty() || *joint != self.settled
    }

    pub fn can_redo(&self, joint: &Joint) -> bool {
        !self.future.is_empty() && *joint == self.settled
    }

    /// Puts the input back by one step. Returns false without a step.
    pub fn undo(&mut self, joint: &mut Joint) -> bool {
        self.commit(joint);
        let Some(previous) = self.past.pop() else {
            return false;
        };
        self.future.push(replace(&mut self.settled, previous));
        joint.clone_from(&self.settled);
        true
    }

    /// Repeats the step that was undone last. Returns false without one.
    pub fn redo(&mut self, joint: &mut Joint) -> bool {
        self.commit(joint);
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past.push(replace(&mut self.settled, next));
        joint.clone_from(&self.settled);
        true
    }
}
