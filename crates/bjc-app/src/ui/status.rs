// BoltJointCheck - crates/bjc-app/src/ui/status.rs
// Status line below the view and the results, and the button that calculates.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::validate::Severity;
use bjc_fem::accel;
use eframe::egui::{Button, RichText, Ui, Vec2};

use crate::fem_progress::step_line;
use crate::fem_run::State;
use crate::i18n::{fill, tr};
use crate::session::{Notice, Session};
use crate::ui::{files, series_window, speed_panel};

/// Size of the button below the view, in points.
const ACTION_SIZE: Vec2 = Vec2::new(320.0, 32.0);
/// Least width of the button that calculates.
const LEAST_ACTION: f32 = 160.0;
const SERIES_SIZE: Vec2 = Vec2::new(150.0, 32.0);

fn series(ui: &mut Ui, session: &Session, running: bool) {
    let bolts = !session.joint.used_fasteners().is_empty();
    let button = Button::new(tr("series.title")).min_size(SERIES_SIZE);
    let button = ui.add_enabled(bolts && !running, button);
    if button.on_hover_text(tr("series.open_hint")).clicked() {
        series_window::open(ui.ctx(), session);
    }
}

/// Buttons below the view: the one that checks the input and runs the
/// calculations, and the one for a series of variants.
pub fn action(ui: &mut Ui, session: &mut Session) {
    ui.add_space(6.0);
    let running = session.computes();
    let (text, hint) = match running {
        true => ("action.cancel", "action.cancel_hint"),
        false => ("action.run", "action.run_hint"),
    };
    ui.horizontal(|ui| {
        // Both buttons stand in the middle of the panel; in a narrow one
        // the wider button gives way.
        let beside = SERIES_SIZE.x + ui.spacing().item_spacing.x;
        let room = ui.available_width();
        let width = ACTION_SIZE.x.min(room - beside).max(LEAST_ACTION);
        ui.add_space(((room - beside - width) / 2.0).max(0.0));
        let label = RichText::new(tr(text)).strong();
        let pressed = ui
            .add_sized([width, ACTION_SIZE.y], Button::new(label).truncate())
            .on_hover_text(tr(hint));
        series(ui, session, running);
        if !pressed.clicked() {
            return;
        }
        if running {
            session.cancel();
            let text = tr("action.cancelled").to_string();
            session.notice = Some(Notice {
                text,
                failed: false,
            });
        } else {
            session.confirm();
        }
    });
}

/// State of the input and of the calculations in words.
fn state(session: &Session) -> String {
    match session.fem.state() {
        State::Running { seconds, progress } => {
            let mut text = fill("status.running", &[&format!("{seconds:.0}")]);
            if let Some(progress) = progress {
                text = format!("{text}: {}", step_line(&progress));
            }
            text
        }
        State::Done(Err(_)) if session.is_confirmed() => tr("status.fem_failed").to_string(),
        _ if session.evidence.waits() => tr("status.evidence").to_string(),
        _ if session.is_confirmed() => tr("app.confirmed").to_string(),
        _ => tr("app.unconfirmed").to_string(),
    }
}

/// Number of errors and warnings of the last check, once there is one.
fn findings(session: &Session) -> Option<String> {
    let checked = session.checked()?;
    let errors = checked
        .issues
        .iter()
        .filter(|issue| issue.kind.severity() == Severity::Error)
        .count();
    let warnings = checked.issues.len() - errors;
    if checked.issues.is_empty() {
        return Some(tr("status.no_issues").to_string());
    }
    let counts = [errors.to_string(), warnings.to_string()];
    Some(fill("status.issues", &[&counts[0], &counts[1]]))
}

/// The card that helps the solver, short.
fn card(session: &Session) -> String {
    match accel::known() {
        None => tr("status.searching").to_string(),
        Some(Some(name)) if session.acceleration.card => fill("status.card", &[&name]),
        _ => tr("status.processor").to_string(),
    }
}

/// The project file, marked while the input differs from what it holds.
fn file(session: &Session) -> String {
    let Some(path) = session.file.as_ref() else {
        return tr("status.unsaved").to_string();
    };
    let name = path.display().to_string();
    match session.modified() {
        true => fill("status.modified", &[&name]),
        false => name,
    }
}

/// The line: project file, state, findings, card and the last message.
pub fn line(ui: &mut Ui, session: &Session) {
    ui.horizontal(|ui| {
        ui.label(file(session));
        ui.separator();
        let busy = session.computes();
        if busy {
            ui.spinner();
        }
        ui.label(state(session));
        if let Some(findings) = findings(session) {
            ui.separator();
            ui.label(findings);
        }
        ui.separator();
        ui.weak(card(session));
        if let Some(progress) = speed_panel::progress(&session.speed.stage) {
            ui.separator();
            ui.spinner();
            ui.label(progress);
        }
        if let Some((done, total)) = session.queue.progress() {
            ui.separator();
            ui.spinner();
            let counts = [done.to_string(), total.to_string()];
            ui.label(fill("queue.progress", &[&counts[0], &counts[1]]));
        }
        if session.notice.is_some() {
            ui.separator();
        }
        files::notice(ui, session);
    });
}
