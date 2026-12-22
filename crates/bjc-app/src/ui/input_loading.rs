// BoltJointCheck - crates/bjc-app/src/ui/input_loading.rs
// Form for the required clamp load and the load introduction.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{Assembly, JointKind};
use bjc_core::introduction::{Introduction, LoadCase};
use eframe::egui::{self, Ui};

use super::cells;
use super::input_assembly::{choice, coarse, fine};
use crate::i18n::{fill, tr};
use crate::texts::{format_number, introduction_text, plain_number, IntroductionMode};

const UNIT_LENGTH: &str = "mm";
/// Factor n that a change to a given factor starts with.
const FULL_FACTOR: f64 = 1.0;
const FACTOR_DECIMALS: usize = 3;

/// The introduction of `mode` that keeps as much of `current` as fits.
fn switched(current: Introduction, mode: IntroductionMode, height: f64) -> Introduction {
    match mode {
        IntroductionMode::Rigid => Introduction::RigidModel,
        IntroductionMode::Given => Introduction::Given {
            factor: current.factor(height).unwrap_or(FULL_FACTOR),
        },
        IntroductionMode::Table => Introduction::Table {
            case: LoadCase::Sv1,
            offset: 0.0,
            lever: 0.0,
        },
    }
}

/// Fields of the chosen kind of load introduction. `height` is the height h
/// of the basic solid, the clamp length.
fn details(ui: &mut Ui, introduction: &mut Introduction, kind: JointKind, height: f64) {
    let factor = introduction.factor(height);
    match introduction {
        Introduction::RigidModel => {}
        Introduction::Given { factor } => {
            fine(ui, "assembly.introduction_factor", factor);
        }
        Introduction::Table {
            case,
            offset,
            lever,
        } => {
            choice(
                ui,
                "assembly.load_case",
                case,
                LoadCase::of(kind),
                LoadCase::designation,
            );
            coarse(ui, "assembly.introduction_offset", UNIT_LENGTH, offset);
            coarse(ui, "assembly.introduction_lever", UNIT_LENGTH, lever);
            let values = [
                format_number(factor.unwrap_or(FULL_FACTOR), FACTOR_DECIMALS),
                plain_number(height),
            ];
            cells::formula(ui, tr("assembly.introduction_factor"));
            cells::formula(
                ui,
                &fill("assembly.introduction_result", &[&values[0], &values[1]]),
            );
            ui.end_row();
        }
    }
}

pub fn show(ui: &mut Ui, assembly: &mut Assembly, height: f64) {
    egui::Grid::new("loading").striped(true).show(ui, |ui| {
        coarse(ui, "assembly.clamp_load", "N", &mut assembly.clamp_load);
        let mut mode = IntroductionMode::of(&assembly.introduction);
        let before = mode;
        choice(
            ui,
            "assembly.introduction",
            &mut mode,
            &IntroductionMode::ALL,
            introduction_text,
        );
        if mode != before {
            assembly.introduction = switched(assembly.introduction, mode, height);
        }
        details(ui, &mut assembly.introduction, assembly.joint_kind, height);
    });
}
