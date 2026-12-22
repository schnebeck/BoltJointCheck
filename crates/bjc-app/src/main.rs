// BoltJointCheck - crates/bjc-app/src/main.rs
// Entry point of the desktop application.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

// A release build on Windows opens no console window next to the application.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if let Some(switches) = bjc_app::speed::child::requested(&arguments) {
        std::process::exit(bjc_app::speed::child::run(switches));
    }
    if arguments
        .iter()
        .any(|word| word == bjc_app::speed::headless::FLAG)
    {
        std::process::exit(bjc_app::speed::headless::blocking());
    }
    if bjc_app::queue::job::requested(&arguments) {
        std::process::exit(bjc_app::queue::job::from_input());
    }
    // Messages before the window and the samples follow the system's language.
    bjc_app::i18n::set(bjc_app::i18n::choose(None));
    if bjc_app::examples::requested(arguments.clone()) {
        std::process::exit(bjc_app::examples::write_known());
    }
    if bjc_app::queue::command::requested(&arguments) {
        std::process::exit(bjc_app::queue::command::from_arguments(&arguments));
    }
    if bjc_app::batch::requested(&arguments) {
        std::process::exit(bjc_app::batch::from_arguments(&arguments));
    }
    bjc_app::run()
}
