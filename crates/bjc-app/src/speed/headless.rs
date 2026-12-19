// BoltJointCheck - crates/bjc-app/src/speed/headless.rs
// The whole speed test from the command line, without the window.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::report::label;
use super::runner::{start, Event};

/// Command line flag that runs the whole test without the window and
/// prints the place of the report.
pub const FLAG: &str = "--speed-test";

/// Runs the whole test in this thread; the exit status is zero with a
/// written report.
pub fn blocking() -> i32 {
    let receiver = start(Arc::new(AtomicBool::new(false)));
    for event in receiver {
        match event {
            Event::Started {
                index,
                count,
                setup,
            } => println!("run {} of {count}: {}", index + 1, label(setup)),
            Event::Done { report, best } => {
                if let Some(best) = best {
                    println!("best: {}", label(best));
                }
                return match report {
                    Ok(path) => {
                        println!("report: {}", path.display());
                        0
                    }
                    Err(why) => {
                        println!("no report: {why}");
                        1
                    }
                };
            }
        }
    }
    1
}
