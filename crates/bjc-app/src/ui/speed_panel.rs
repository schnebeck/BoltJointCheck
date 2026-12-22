// BoltJointCheck - crates/bjc-app/src/ui/speed_panel.rs
// Part of the settings window that starts the speed test and shows its end.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::Ui;

use super::hint;
use crate::acceleration::Acceleration;
use crate::i18n::{fill, tr};
use crate::session::Session;
use crate::speed::report::label;
use crate::speed::test::Stage;
use crate::speed::Setup;

/// Where a running test stands, for the status line; none otherwise.
pub fn progress(stage: &Stage) -> Option<String> {
    match stage {
        Stage::Preparing => Some(tr("speed.preparing").to_string()),
        Stage::Running {
            index,
            count,
            setup,
            since,
        } => {
            let seconds = since.elapsed().as_secs();
            let clock = format!("{}:{:02} min", seconds / 60, seconds % 60);
            let values = [
                (index + 1).to_string(),
                count.to_string(),
                label(*setup),
                clock,
            ];
            Some(fill(
                "speed.running",
                &[&values[0], &values[1], &values[2], &values[3]],
            ))
        }
        Stage::Idle | Stage::Done { .. } => None,
    }
}

/// The switches that make `best` the setting of the program.
fn switches(best: Setup) -> Acceleration {
    let all = num_cpus::get_physical().max(1);
    Acceleration {
        card: best.card,
        single: best.single,
        threads: (best.threads != all).then_some(best.threads),
    }
}

/// Heading, explanation, the start or cancel button and the outcome.
pub fn show(ui: &mut Ui, session: &mut Session) {
    ui.strong(tr("speed.title"));
    let words = fill("speed.hint", &[tr("sample.flange")]);
    hint::words(ui, "speed.hint", &words);
    let test = &mut session.speed;
    if test.running() {
        if ui.button(tr("speed.cancel")).clicked() {
            test.cancel();
        }
        if let Some(text) = progress(&test.stage) {
            ui.label(text);
        }
        return;
    }
    if ui.button(tr("speed.start")).clicked() {
        test.start();
        return;
    }
    let Stage::Done { report, best } = &test.stage else {
        return;
    };
    match report {
        Ok(path) => ui.label(fill("speed.saved", &[&path.display().to_string()])),
        Err(why) => ui.label(fill("speed.not_saved", &[why])),
    };
    let Some(best) = *best else {
        return;
    };
    ui.label(fill("speed.best", &[&label(best)]));
    let wanted = switches(best);
    if session.acceleration == wanted {
        ui.weak(tr("speed.taken"));
    } else if ui.button(tr("speed.take")).clicked() {
        session.acceleration = wanted;
        session.acceleration.apply();
    }
}
