// BoltJointCheck - crates/bjc-core/src/data/materials.rs
// Guide values of materials for bolted components.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, Table A9, page 122: steels, sintered
//! metal, nickel-base alloys, cast iron and wrought aluminium alloys. The
//! values are short-term values at room temperature and guide values. For
//! grey cast iron GJL and nodular cast iron GJS the proof stress is the
//! 0.1 % proof stress of note b) of the table.

use crate::material::Material;

/// Material symbol and material number.
const NAMES: [[&str; 2]; 30] = [
    ["S235 JRG1", "1.0036"],
    ["E295", "1.0050"],
    ["S355 JO", "1.0553"],
    ["S315MC", "1.0972"],
    ["S420MC", "1.0980"],
    ["Cq 45", "1.1192"],
    ["38 MnSiVS 5-BY", "1.5231"],
    ["34 CrNiMo 6", "1.6582"],
    ["37 Cr4", "1.7034"],
    ["16 MnCr 5", "1.7131"],
    ["42 CrMo 4", "1.7225"],
    ["34 CrMo 4", "1.7220"],
    ["SINT-D30", ""],
    ["X5 CrNi 18-10", "1.4301"],
    ["X4 CrNi 18-12", "1.4303"],
    ["X 2 CrNi 18-9", "1.4307"],
    ["X5 CrNiMo 17-12-2", "1.4401"],
    ["X6 NiCrTiMoVB 25-15-2", "1.4980"],
    ["NiCr20TiAl", "2.4952"],
    ["MP35N", ""],
    ["GJL-250", "0.6025"],
    ["GJS-400", "0.7040"],
    ["GJS-500", "0.7050"],
    ["GJS-600", "0.7060"],
    ["GJV-300", "5.2100"],
    ["GJV-500", "5.2301"],
    ["AlMgSi 1 F28", "3.2315.61"],
    ["AlMgSi 1 F31", "3.2315.62"],
    ["AlMg4,5Mn F27", "3.3547.08"],
    ["AlZnMgCu 1,5", "3.4365.71"],
];

/// In the order of `NAMES`: tensile strength R_m,min, shear strength
/// tau_B,min, limiting surface pressure p_G, Young's modulus E, 0.2 %
/// proof stress R_p0,2min and coefficient of thermal expansion alpha_T in
/// 10^-6 / K for 20 degC to 100 degC; a vertical line in the table repeats
/// the value above and below it.
const VALUES: [[f64; 6]; 30] = [
    [340.0, 290.0, 490.0, 205_000.0, 230.0, 11.1],
    [470.0, 380.0, 710.0, 205_000.0, 270.0, 12.5],
    [490.0, 390.0, 760.0, 205_000.0, 325.0, 12.6],
    [390.0, 420.0, 540.0, 205_000.0, 315.0, 12.6],
    [480.0, 370.0, 670.0, 205_000.0, 420.0, 12.5],
    [700.0, 460.0, 770.0, 205_000.0, 430.0, 11.1],
    [900.0, 580.0, 990.0, 205_000.0, 600.0, 11.5],
    [1100.0, 720.0, 1430.0, 205_000.0, 900.0, 11.5],
    [850.0, 720.0, 1105.0, 205_000.0, 630.0, 11.5],
    [1000.0, 850.0, 1300.0, 205_000.0, 850.0, 11.5],
    [1000.0, 660.0, 1300.0, 205_000.0, 750.0, 11.5],
    [900.0, 590.0, 1170.0, 205_000.0, 650.0, 11.5],
    [510.0, 300.0, 450.0, 130_000.0, 370.0, 12.0],
    [520.0, 410.0, 630.0, 200_000.0, 210.0, 16.0],
    [500.0, 400.0, 630.0, 200_000.0, 220.0, 16.0],
    [520.0, 410.0, 630.0, 200_000.0, 200.0, 16.0],
    [530.0, 410.0, 630.0, 200_000.0, 220.0, 16.0],
    [960.0, 670.0, 1200.0, 211_000.0, 660.0, 17.0],
    [1000.0, 650.0, 1000.0, 222_000.0, 600.0, 13.0],
    [1580.0, 970.0, 1500.0, 235_000.0, 1480.0, 11.2],
    [250.0, 290.0, 850.0, 110_000.0, 165.0, 11.7],
    [400.0, 360.0, 600.0, 169_000.0, 280.0, 10.0],
    [500.0, 450.0, 750.0, 169_000.0, 350.0, 12.5],
    [600.0, 540.0, 900.0, 174_000.0, 420.0, 12.5],
    [300.0, 270.0, 480.0, 137_000.0, 210.0, 11.0],
    [500.0, 450.0, 950.0, 152_000.0, 350.0, 11.0],
    [260.0, 150.0, 325.0, 75_000.0, 200.0, 23.4],
    [290.0, 170.0, 360.0, 75_000.0, 250.0, 23.4],
    [260.0, 150.0, 325.0, 75_000.0, 110.0, 23.7],
    [540.0, 330.0, 540.0, 75_000.0, 470.0, 23.7],
];

/// Poisson's ratio nu in the order of `NAMES`. Table A9 gives none. Steels,
/// sintered steel and nickel-base alloys take 0.30 of steel, VDI 2230
/// Blatt 2:2014-12, 6.4.4 at Eq. (47). Grey cast iron 0.26 after
/// DIN EN 1561, nodular cast iron 0.275 after DIN EN 1563, vermicular cast
/// iron 0.26 after DIN EN 16079, wrought aluminium alloys 0.30 after
/// DIN EN 1999-1-1, 3.2.5.
const POISSON: [f64; 30] = [
    0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, // steels
    0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, // to MP35N
    0.26, 0.275, 0.275, 0.275, 0.26, 0.26, 0.30, 0.30, 0.30, 0.30,
];

pub fn count() -> usize {
    NAMES.len()
}

/// Material symbol and material number of entry `index`.
pub fn designation(index: usize) -> Option<[&'static str; 2]> {
    NAMES.get(index).copied()
}

/// The material of entry `index`, named by its symbol.
pub fn material(index: usize) -> Option<Material> {
    let [tensile_strength, shear_strength, limit_pressure, modulus, proof_stress, expansion] =
        *VALUES.get(index)?;
    Some(Material {
        name: NAMES[index][0].to_string(),
        modulus,
        limit_pressure,
        tensile_strength,
        shear_strength,
        proof_stress,
        expansion,
        poisson: POISSON[index],
    })
}

/// Symbol or material number without spaces and in lower case.
fn plain(name: &str) -> String {
    let kept = name.chars().filter(|c| !c.is_whitespace());
    kept.flat_map(char::to_lowercase).collect()
}

/// The entry whose symbol or material number is `name`, ignoring spaces
/// and case.
fn index_of(name: &str) -> Option<usize> {
    let wanted = plain(name);
    let known = |names: &[&str; 2]| names.iter().any(|n| !n.is_empty() && plain(n) == wanted);
    NAMES.iter().position(known)
}

/// The material whose symbol or material number is `name`.
pub fn by_name(name: &str) -> Option<Material> {
    material(index_of(name)?)
}

/// Material number of the material `name`.
pub fn number_of(name: &str) -> Option<&'static str> {
    index_of(name).map(|index| NAMES[index][1])
}
