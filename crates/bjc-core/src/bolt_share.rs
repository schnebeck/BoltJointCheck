// BoltJointCheck - crates/bjc-core/src/bolt_share.rs
// Bolt patterns with a bolt of their own or the bolt of a pattern above.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The fastener types of the joint hold the bolts. The first pattern that
//! names a type owns it: its bolt is defined there. Every later pattern
//! that names the same type uses that bolt "as defined above". A pattern
//! therefore never uses the bolt of a pattern below it.

use crate::model::Joint;

/// The pattern that owns the type of the pattern `index`.
pub fn owner(joint: &Joint, index: usize) -> Option<usize> {
    let fastener = joint.patterns.get(index)?.fastener;
    joint
        .patterns
        .iter()
        .position(|pattern| pattern.fastener == fastener)
}

/// Whether the pattern `index` defines its bolt itself.
pub fn owns(joint: &Joint, index: usize) -> bool {
    owner(joint, index) == Some(index)
}

/// The patterns above `index` that define a bolt: the ones it can use.
pub fn sources(joint: &Joint, index: usize) -> Vec<usize> {
    let above = index.min(joint.patterns.len());
    (0..above).filter(|other| owns(joint, *other)).collect()
}

/// Gives the pattern `index` a bolt of its own, a copy of the bolt it uses.
/// Returns whether the joint changed.
pub fn own(joint: &mut Joint, index: usize) -> bool {
    if index >= joint.patterns.len() || owns(joint, index) {
        return false;
    }
    let current = joint.patterns[index].fastener;
    let Some(copy) = joint.copy_fastener(current) else {
        return false;
    };
    joint.patterns[index].fastener = copy;
    true
}

/// Lets the pattern `index` use the bolt of the pattern `source` above it.
/// A type that no pattern names any more is removed. Returns whether the
/// joint changed.
pub fn share(joint: &mut Joint, index: usize, source: usize) -> bool {
    if source >= index || index >= joint.patterns.len() {
        return false;
    }
    let wanted = joint.patterns[source].fastener;
    if joint.patterns[index].fastener == wanted {
        return false;
    }
    joint.patterns[index].fastener = wanted;
    prune(joint);
    true
}

/// Removes the types that no pattern names; the last type stays.
pub fn prune(joint: &mut Joint) {
    for index in (0..joint.fasteners.len()).rev() {
        let named = joint
            .patterns
            .iter()
            .any(|pattern| pattern.fastener == index);
        if !named {
            joint.remove_fastener(index);
        }
    }
}
