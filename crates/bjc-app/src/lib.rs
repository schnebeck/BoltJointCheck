// BoltJointCheck - crates/bjc-app/src/lib.rs
// Desktop application: window setup and the modules of the user interface.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod acceleration;
pub mod app;
pub mod author;
pub mod basis;
pub mod batch;
pub mod bedded_note;
pub mod bolt_loads;
pub mod build_info;
pub mod checked;
pub mod checksum;
pub mod evidence;
pub mod examples;
pub mod expression;
pub mod fem_basis;
pub mod fem_compare;
pub mod fem_doubts;
pub mod fem_findings;
pub mod fem_introduction;
pub mod fem_messages;
pub mod fem_progress;
pub mod fem_run;
pub mod fem_seal_table;
pub mod fem_shares;
pub mod fem_tables;
pub mod fem_verify;
mod fem_worker;
pub mod file_messages;
pub mod glossary;
mod glossary_keys;
pub mod history;
pub mod i18n;
pub mod issue_groups;
pub mod joint_diagram;
pub mod markup;
pub mod mesh_change;
pub mod messages;
pub mod opening;
pub mod predecessor;
pub mod preferences;
pub mod proofs;
pub mod queue;
pub mod report;
pub mod samples;
pub mod series;
pub mod session;
mod session_fem;
mod session_files;
pub mod sizing;
pub mod speed;
pub mod standing;
pub mod texts;
pub mod tightening_texts;
pub mod ui;
pub mod unsaved;
pub mod verdict;
pub mod verified;

use eframe::egui;

const WINDOW_SIZE: [f32; 2] = [1500.0, 950.0];
const WINDOW_MIN_SIZE: [f32; 2] = [900.0, 600.0];
/// Name under which the desktop finds the program's entry and icon.
pub const APP_ID: &str = "boltjointcheck";
const ICON_SIDE: u32 = 128;
/// Window icon as raw RGBA pixels, drawn from assets/boltjointcheck.png.
const ICON_PIXELS: &[u8] = include_bytes!("../assets/boltjointcheck-128.rgba");

fn icon() -> egui::IconData {
    egui::IconData {
        rgba: ICON_PIXELS.to_vec(),
        width: ICON_SIDE,
        height: ICON_SIDE,
    }
}

pub fn run() -> eframe::Result {
    predecessor::take_over();
    let title = i18n::tr("app.title");
    let viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(WINDOW_SIZE)
        .with_min_inner_size(WINDOW_MIN_SIZE)
        .with_drag_and_drop(true)
        .with_app_id(APP_ID)
        .with_icon(icon());
    let start = opening::start_path(std::env::args_os());
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        title,
        options,
        Box::new(move |creation| {
            let kept = preferences::Preferences::load(creation.storage);
            let language = kept.as_ref().and_then(|kept| kept.language.as_deref());
            ui::language_choice::apply(&creation.egui_ctx, language);
            Ok(Box::new(app::BjcApp::new(start.as_deref(), kept)))
        }),
    )
}
