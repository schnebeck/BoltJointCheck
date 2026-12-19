// BoltJointCheck - crates/bjc-core/src/body_order.rs
// Changes of the stack of bodies: exchange two bodies, remove one.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The order of the bodies is the order of the stack: the first body lies
//! below the interface plane and carries the internal thread of a tapped
//! joint, the head bears on the last one. A body takes its shape, its sizes
//! and its material along. The finite element settings name bodies by their
//! place; a face that is named there follows its body, and a face that is
//! left to the rule stays with the first and the last body of the stack.

use crate::fem::BodyFace;
use crate::model::Joint;

impl Joint {
    /// Exchanges the bodies `first` and `second`. The result tells whether
    /// the stack changed.
    pub fn swap_bodies(&mut self, first: usize, second: usize) -> bool {
        let count = self.bodies.len();
        if first >= count || second >= count || first == second {
            return false;
        }
        self.bodies.swap(first, second);
        let moved = |body: usize| match body {
            place if place == first => second,
            place if place == second => first,
            other => other,
        };
        let named = [&mut self.fem.support, &mut self.fem.load];
        for face in named.into_iter().flatten() {
            face.body = moved(face.body);
        }
        true
    }

    /// Removes the body `index`. A named face of this body goes back to the
    /// rule, the faces of the bodies behind it follow their body. The result
    /// tells whether a body was removed.
    pub fn remove_body(&mut self, index: usize) -> bool {
        if index >= self.bodies.len() {
            return false;
        }
        self.bodies.remove(index);
        for stored in [&mut self.fem.support, &mut self.fem.load] {
            *stored = match *stored {
                Some(face) if face.body == index => None,
                Some(face) if face.body > index => Some(BodyFace {
                    body: face.body - 1,
                    ..face
                }),
                kept => kept,
            };
        }
        true
    }
}
