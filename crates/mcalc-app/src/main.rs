// MCalc - crates/mcalc-app/src/main.rs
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
    if let Some(switches) = mcalc_app::speed::child::requested(&arguments) {
        std::process::exit(mcalc_app::speed::child::run(switches));
    }
    if arguments
        .iter()
        .any(|word| word == mcalc_app::speed::headless::FLAG)
    {
        std::process::exit(mcalc_app::speed::headless::blocking());
    }
    // Messages before the window and the samples follow the system's language.
    mcalc_app::i18n::set(mcalc_app::i18n::choose(None));
    if mcalc_app::examples::requested(arguments) {
        std::process::exit(mcalc_app::examples::write_known());
    }
    mcalc_app::run()
}
