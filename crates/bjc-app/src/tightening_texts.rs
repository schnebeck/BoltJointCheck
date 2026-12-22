// BoltJointCheck - crates/bjc-app/src/tightening_texts.rs
// Names and remarks of the tightening methods.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fastener::Fastener;
use bjc_core::tightening_method::TighteningMethod;

use crate::i18n::{fill, tr};
use crate::texts::{plain_number, size_name};

pub fn method_text(method: Option<TighteningMethod>) -> &'static str {
    let Some(method) = method else {
        return tr("tightening.own");
    };
    match method {
        TighteningMethod::TorqueEstimated => tr("tightening.torque_estimated"),
        TighteningMethod::TorqueTested => tr("tightening.torque_tested"),
        TighteningMethod::HydraulicTorque => tr("tightening.hydraulic_torque"),
        TighteningMethod::AngleControlled => tr("tightening.angle_controlled"),
        TighteningMethod::YieldControlled => tr("tightening.yield_controlled"),
        TighteningMethod::ImpulseDriver => tr("tightening.impulse_driver"),
        TighteningMethod::HydraulicTension => tr("tightening.hydraulic_tension"),
        TighteningMethod::Elongation => tr("tightening.elongation"),
        TighteningMethod::Ultrasound => tr("tightening.ultrasound"),
        TighteningMethod::PressureScrews => tr("tightening.pressure_screws"),
        TighteningMethod::MultipartNut => tr("tightening.multipart_nut"),
        TighteningMethod::Impact => tr("tightening.impact"),
    }
}

/// What decides whether the lower or the upper guide value holds.
fn remark(method: TighteningMethod) -> &'static str {
    match method {
        TighteningMethod::TorqueEstimated => tr("tightening.torque_estimated_note"),
        TighteningMethod::TorqueTested => tr("tightening.torque_tested_note"),
        TighteningMethod::HydraulicTorque => tr("tightening.hydraulic_torque_note"),
        TighteningMethod::AngleControlled | TighteningMethod::YieldControlled => {
            tr("tightening.beyond_yield_note")
        }
        TighteningMethod::ImpulseDriver => tr("tightening.impulse_driver_note"),
        TighteningMethod::HydraulicTension => tr("tightening.hydraulic_tension_note"),
        TighteningMethod::Elongation => tr("tightening.elongation_note"),
        TighteningMethod::Ultrasound => tr("tightening.ultrasound_note"),
        TighteningMethod::PressureScrews => tr("tightening.pressure_screws_note"),
        TighteningMethod::MultipartNut => tr("tightening.multipart_nut_note"),
        TighteningMethod::Impact => tr("tightening.impact_note"),
    }
}

/// The guide values of the chosen method in words; none without a method.
pub fn method_note(fastener: &Fastener) -> Option<String> {
    let method = fastener.tightening_method?;
    let mut parts = Vec::new();
    if let Some([low, high]) = fastener.tightening_guide() {
        let range = [plain_number(low), plain_number(high)];
        parts.push(fill("tightening.guide", &[&range[0], &range[1]]));
    }
    parts.push(remark(method).to_string());
    if method.least_diameter() > 0.0 {
        let size = size_name(method.least_diameter());
        parts.push(fill("tightening.size", &[&size]));
    }
    Some(parts.join(" "))
}
