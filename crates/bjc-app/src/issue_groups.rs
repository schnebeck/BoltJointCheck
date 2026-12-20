// BoltJointCheck - crates/bjc-app/src/issue_groups.rs
// Findings of the input check that differ in their element alone.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Eleven thin bodies give eleven findings with the same sizes. They are
//! told once, with the names of the other elements behind the first one.

use bjc_core::validate::Issue;

use crate::i18n::fill;
use crate::messages::issue_text;

/// A finding and the further elements it holds for in the same words.
pub struct Group<'a> {
    pub issue: &'a Issue,
    pub others: Vec<&'a str>,
}

impl Group<'_> {
    pub fn text(&self) -> String {
        let first = issue_text(self.issue);
        if self.others.is_empty() {
            return first;
        }
        let names = self.others.join(", ");
        fill("check.same_for", &[&first, &names])
    }
}

/// Whether the second finding says the same as the first one about another
/// element.
fn alike(first: &Issue, second: &Issue) -> bool {
    first.kind == second.kind && first.other == second.other && first.values == second.values
}

/// The findings in their order, each kind of words once.
pub fn grouped(issues: &[Issue]) -> Vec<Group<'_>> {
    let mut groups: Vec<Group> = Vec::new();
    for issue in issues {
        match groups.iter_mut().find(|group| alike(group.issue, issue)) {
            Some(group) => group.others.push(&issue.subject),
            None => groups.push(Group {
                issue,
                others: Vec::new(),
            }),
        }
    }
    groups
}
