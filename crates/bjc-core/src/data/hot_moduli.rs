// BoltJointCheck - crates/bjc-core/src/data/hot_moduli.rs
// Young's modulus at operating temperature after VDI 2230 Blatt 1, Table A10.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, Table A10, high-temperature materials
//! after DIN EN 10269: E at 20 degC and E_T at 200 to 700 degC in 10^3 MPa.
//! The four ferritic steels 1.5511 to 1.7711 share one row of moduli.
//!
//! Between the temperatures of the table E_T is linear; below 20 degC it
//! is E, above the last value of a row it is that value.

/// Temperatures of the table in degC.
const TEMPERATURES: [f64; 7] = [20.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0];

/// One row: numbers and short names of its materials and the moduli at
/// `TEMPERATURES` as far as the table gives them.
pub struct Row {
    pub names: &'static [(&'static str, &'static str)],
    pub moduli: &'static [f64],
}

/// The ferritic heat-resistant tempering steels.
pub const FERRITIC: Row = Row {
    names: &[
        ("1.5511", "35B2"),
        ("1.7218", "25CrMo4"),
        ("1.7709", "21CrMoV5-7"),
        ("1.7711", "40CrMoV4-7"),
    ],
    moduli: &[211.0, 196.0, 186.0, 177.0, 164.0, 127.0],
};

/// The austenitic stainless steel X5CrNi18-10.
pub const AUSTENITIC: Row = Row {
    names: &[("1.4301", "X5CrNi18-10")],
    moduli: &[200.0, 186.0, 179.0, 172.0, 165.0],
};

pub const ROWS: [Row; 5] = [
    FERRITIC,
    AUSTENITIC,
    Row {
        names: &[("1.4923", "X21CrMoNiV12-1")],
        moduli: &[216.0, 200.0, 190.0, 179.0, 167.0, 127.0],
    },
    Row {
        names: &[("1.4980", "X6NiCrTiMoVB25-15-2")],
        moduli: &[211.0, 200.0, 192.0, 183.0, 173.0, 162.0],
    },
    Row {
        names: &[("2.4952", "NiCr20TiAl")],
        moduli: &[216.0, 208.0, 202.0, 196.0, 189.0, 179.0, 161.0],
    },
];

fn normal(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The row whose material number or short name the name of a material
/// contains, spaces and case aside.
pub fn row_of(name: &str) -> Option<&'static Row> {
    let name = normal(name);
    ROWS.iter().find(|row| {
        let mut names = row.names.iter();
        names.any(|(number, short)| name.contains(number) || name.contains(&normal(short)))
    })
}

impl Row {
    /// E_T / E at `temperature` in degC.
    pub fn ratio(&self, temperature: f64) -> f64 {
        let moduli = self.moduli;
        let last = moduli.len() - 1;
        if temperature <= TEMPERATURES[0] {
            return 1.0;
        }
        if temperature >= TEMPERATURES[last] {
            return moduli[last] / moduli[0];
        }
        let upper = TEMPERATURES
            .iter()
            .position(|t| *t >= temperature)
            .unwrap_or(last);
        let [t0, t1] = [TEMPERATURES[upper - 1], TEMPERATURES[upper]];
        let [e0, e1] = [moduli[upper - 1], moduli[upper]];
        let modulus = e0 + (e1 - e0) * (temperature - t0) / (t1 - t0);
        modulus / moduli[0]
    }
}
