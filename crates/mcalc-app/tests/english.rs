// MCalc - crates/mcalc-app/tests/english.rs
// Tests of the window, the samples and the report in English.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every test of this file makes English the current language; the other
//! test files keep the start language, so no test meets a switch.

use eframe::egui;
use mcalc_app::app::draw;
use mcalc_app::i18n::{self, tr};
use mcalc_app::report::{self, Meta};
use mcalc_app::samples;
use mcalc_app::session::Session;
use mcalc_app::texts::format_number;

fn english() {
    assert!(i18n::set("en"));
}

fn frame(context: &egui::Context, session: &mut Session) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1920.0, 1080.0),
        )),
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    output.textures_delta.clear();
}

#[test]
fn numbers_take_the_decimal_point() {
    english();
    assert_eq!(format_number(-1.25, 2), "\u{2212}1.25");
}

#[test]
fn samples_carry_english_names() {
    english();
    let joint = samples::PATTERN.project().expect("sample").joint;
    assert!(joint
        .bodies
        .iter()
        .all(|body| body.material.name == "Steel"));
    let row = samples::ROW.localized();
    assert_eq!(row, samples::ROW.text);
}

/// Folder that receives the reports for a look at them, if the variable is set.
const REPORT_FOLDER: &str = "MCALC_REPORT_DIR";

fn keep(file: &str, bytes: &[u8]) {
    let Some(folder) = std::env::var_os(REPORT_FOLDER) else {
        return;
    };
    let name = std::path::Path::new(file).with_extension("pdf");
    let name = name.file_name().expect("file name");
    std::fs::write(std::path::Path::new(&folder).join(name), bytes).expect("report written");
}

#[test]
fn every_sample_draws_and_reports_in_english() {
    english();
    let context = egui::Context::default();
    for sample in samples::ALL {
        let mut session = Session::default();
        session.show_sample(sample).expect("sample");
        frame(&context, &mut session);
        session.confirm();
        frame(&context, &mut session);
        let meta = Meta {
            file: Some(sample.file.to_string()),
            date: "2026-12-18 12:00".to_string(),
        };
        if session.is_confirmed() {
            let bytes = report::render(&session, &meta).expect("report");
            assert!(bytes.starts_with(b"%PDF-"), "{}", sample.file);
            keep(sample.file, &bytes);
        }
    }
    assert_eq!(tr("language.name"), "English");
}
