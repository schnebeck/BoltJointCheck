// BoltJointCheck - crates/bjc-app/src/ui/file_drop.rs
// Project files dragged onto the window: hint while they hover, opening on drop.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use eframe::egui::{Align2, Color32, Context, FontId, Id, LayerId, Order, StrokeKind};

use crate::i18n::tr;
use crate::opening::{self, Choice};
use crate::session::{Notice, Session};
use crate::ui::{files, unsaved_dialog};
use crate::unsaved::Pending;

const SHADE: Color32 = Color32::from_black_alpha(170);
const FRAME: Color32 = Color32::from_rgb(90, 160, 230);
const FRAME_WIDTH: f32 = 3.0;
const FRAME_INSET: f32 = 12.0;
const HINT_SIZE: f32 = 28.0;

/// Shades the window and names the action while files hover over it.
fn hint(context: &Context) {
    let hovering = context.input(|input| !input.raw.hovered_files.is_empty());
    if !hovering {
        return;
    }
    let layer = LayerId::new(Order::Foreground, Id::unique("file_drop_hint"));
    let painter = context.layer_painter(layer);
    let area = context.content_rect();
    painter.rect_filled(area, 0.0, SHADE);
    let frame = area.shrink(FRAME_INSET);
    painter.rect_stroke(frame, 8.0, (FRAME_WIDTH, FRAME), StrokeKind::Inside);
    painter.text(
        area.center(),
        Align2::CENTER_CENTER,
        tr("file.drop_hint"),
        FontId::proportional(HINT_SIZE),
        Color32::WHITE,
    );
}

/// Paths of the files dropped in this frame.
fn dropped(context: &Context) -> Vec<PathBuf> {
    context.input(|input| {
        let files = input.raw.dropped_files.iter();
        files.map(|file| file.path().to_path_buf()).collect()
    })
}

/// Adds the note on the files that stayed closed to the outcome of opening.
fn add_skipped(session: &mut Session, skipped: &[PathBuf]) {
    let Some(extra) = opening::skipped_note(skipped) else {
        return;
    };
    if let Some(notice) = session.notice.as_mut() {
        notice.text = format!("{} {extra}", notice.text);
    }
}

/// Opens the dropped project file and names the files that stayed closed.
pub(super) fn open(session: &mut Session, path: &Path, skipped: &[PathBuf]) {
    files::open_path(session, path);
    add_skipped(session, skipped);
}

/// Shows the hint and opens the first project file dropped on the window
/// the way the open dialog does.
pub fn handle(context: &Context, session: &mut Session) {
    hint(context);
    match opening::choose(&dropped(context)) {
        Choice::Nothing => {}
        Choice::Open { path, skipped } => {
            let pending = Pending::Dropped { path, skipped };
            unsaved_dialog::request(context, session, pending);
        }
        Choice::Refused(paths) => {
            let text = opening::refused_note(&paths);
            session.notice = Some(Notice { text, failed: true });
        }
    }
}
