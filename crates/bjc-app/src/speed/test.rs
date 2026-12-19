// BoltJointCheck - crates/bjc-app/src/speed/test.rs
// State of the speed test as the window shows it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Instant;

use super::runner::{self, Event};
use super::Setup;

/// Where the test stands.
#[derive(Debug, Clone, Default)]
pub enum Stage {
    #[default]
    Idle,
    /// The machine and the card are being looked at.
    Preparing,
    Running {
        index: usize,
        count: usize,
        setup: Setup,
        since: Instant,
    },
    Done {
        report: Result<PathBuf, String>,
        best: Option<Setup>,
    },
}

#[derive(Default)]
pub struct SpeedTest {
    pub stage: Stage,
    receiver: Option<Receiver<Event>>,
    stop: Arc<AtomicBool>,
}

impl SpeedTest {
    pub fn running(&self) -> bool {
        self.receiver.is_some()
    }

    pub fn start(&mut self) {
        if self.running() {
            return;
        }
        self.stop = Arc::new(AtomicBool::new(false));
        self.receiver = Some(runner::start(self.stop.clone()));
        self.stage = Stage::Preparing;
    }

    /// Ends the running process; the report keeps the finished runs.
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Takes the news of the test; true while it runs.
    pub fn poll(&mut self) -> bool {
        let Some(receiver) = &self.receiver else {
            return false;
        };
        loop {
            match receiver.try_recv() {
                Ok(Event::Started {
                    index,
                    count,
                    setup,
                }) => {
                    let since = Instant::now();
                    self.stage = Stage::Running {
                        index,
                        count,
                        setup,
                        since,
                    };
                }
                Ok(Event::Done { report, best }) => {
                    self.stage = Stage::Done { report, best };
                    self.receiver = None;
                    return false;
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {
                    let report = Err("speed test ended without a report".into());
                    self.stage = Stage::Done { report, best: None };
                    self.receiver = None;
                    return false;
                }
            }
        }
    }
}
