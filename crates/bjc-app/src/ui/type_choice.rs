// BoltJointCheck - crates/bjc-app/src/ui/type_choice.rs
// Name of the fastener type of a bolt pattern in the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The report names the fastener type of every pattern by its name and,
//! where the name differs, its thread.

use bjc_core::fastener::Fastener;

use crate::i18n::{fill, tr};
use crate::texts::thread_name;

/// Name of a fastener type in the list. A type that is not named after its
/// thread shows the thread behind its name.
pub fn entry(fasteners: &[Fastener], index: usize) -> String {
    let Some(kind) = fasteners.get(index) else {
        return tr("fastener.missing").to_string();
    };
    let thread = thread_name(kind.diameter, kind.pitch);
    if kind.name == thread {
        thread
    } else {
        fill("fastener.entry", &[&kind.name, &thread])
    }
}
