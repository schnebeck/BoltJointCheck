// BoltJointCheck - crates/bjc-app/src/acceleration.rs
// Switches of the solver acceleration that the settings offer.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::{accel, kernel};
use serde::{Deserialize, Serialize};

/// What the FE solver may use besides the processor's own factorisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acceleration {
    /// A graphics card helps with the factorisation of large systems.
    pub card: bool,
    /// The processor computes large supernodes in single precision.
    pub single: bool,
    /// Threads of the solver; none takes one per physical core.
    pub threads: Option<usize>,
}

impl Default for Acceleration {
    fn default() -> Acceleration {
        Acceleration {
            card: true,
            single: false,
            threads: None,
        }
    }
}

impl Acceleration {
    /// Hands the switches to the solver. The thread count counts only
    /// before the first calculation of the process.
    pub fn apply(self) {
        accel::set_card(self.card);
        accel::set_processor_single(self.single);
        if let Some(count) = self.threads {
            kernel::set_threads(count);
        }
    }

    /// Searches for a card in the background, so the window never waits
    /// for the libraries of a graphics card.
    pub fn search() {
        std::thread::spawn(accel::found);
    }
}
