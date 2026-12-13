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
    if mcalc_app::examples::requested(std::env::args_os()) {
        std::process::exit(mcalc_app::examples::write_known());
    }
    mcalc_app::run()
}
