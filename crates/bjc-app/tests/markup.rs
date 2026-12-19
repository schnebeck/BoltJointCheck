// BoltJointCheck - crates/bjc-app/tests/markup.rs
// Tests of the subscripts and superscripts of formula symbols.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::i18n;
use bjc_app::markup::{flat, literal, runs, Level, Run};

fn pieces(text: &str) -> Vec<(String, Level)> {
    let pair = |run: Run| (run.text, run.level);
    runs(text).into_iter().map(pair).collect()
}

fn piece(text: &str, level: Level) -> (String, Level) {
    (text.to_string(), level)
}

#[test]
fn subscript_follows_a_symbol_of_one_letter() {
    let expected = vec![piece("F", Level::Base), piece("A,max", Level::Sub)];
    assert_eq!(pieces("F_A,max"), expected);
    let expected = vec![
        piece("Durchmesser D'", Level::Base),
        piece("A", Level::Sub),
        piece(", d", Level::Base),
        piece("h", Level::Sub),
        piece(" und l", Level::Base),
        piece("K", Level::Sub),
        piece(".", Level::Base),
    ];
    assert_eq!(pieces("Durchmesser D'_A, d_h und l_K."), expected);
    let expected = vec![
        piece("F", Level::Base),
        piece("Mzul", Level::Sub),
        piece(" / F", Level::Base),
        piece("Mmax", Level::Sub),
    ];
    assert_eq!(pieces("F_Mzul / F_Mmax"), expected);
    let expected = vec![
        piece("\u{3b4}**", Level::Base),
        piece("P", Level::Sub),
        piece(" und \u{3a6}*", Level::Base),
        piece("en", Level::Sub),
    ];
    assert_eq!(pieces("\u{3b4}**_P und \u{3a6}*_en"), expected);
}

#[test]
fn subscript_keeps_a_decimal_point_between_digits() {
    let expected = vec![
        piece("R", Level::Base),
        piece("p0.2", Level::Sub),
        piece(".", Level::Base),
    ];
    assert_eq!(pieces("R_p0.2."), expected);
    let expected = vec![piece("F", Level::Base), piece("0.2min", Level::Sub)];
    assert_eq!(pieces("F_0.2min"), expected);
    let expected = vec![
        piece("d", Level::Base),
        piece("3", Level::Sub),
        piece(". Next", Level::Base),
    ];
    assert_eq!(pieces("d_3. Next"), expected);
}

#[test]
fn underscore_in_a_word_stays() {
    assert_eq!(pieces("my_file"), vec![piece("my_file", Level::Base)]);
    assert_eq!(pieces("_x"), vec![piece("_x", Level::Base)]);
    assert_eq!(pieces("a_ b"), vec![piece("a_ b", Level::Base)]);
}

#[test]
fn superscript_follows_the_caret() {
    let expected = vec![
        piece("10", Level::Base),
        piece("\u{2212}6", Level::Super),
        piece(" mm/N", Level::Base),
    ];
    assert_eq!(pieces("10^-6 mm/N"), expected);
    assert_eq!(
        pieces("mm^2"),
        vec![piece("mm", Level::Base), piece("2", Level::Super)]
    );
    assert_eq!(pieces("a ^ b"), vec![piece("a ^ b", Level::Base)]);
}

#[test]
fn literal_text_keeps_its_marks() {
    let name = "a_b^2";
    assert_eq!(pieces(&literal(name)), vec![piece(name, Level::Base)]);
    assert_eq!(flat(&literal(name)), name);
}

#[test]
fn flat_text_drops_the_marks_only() {
    assert_eq!(flat("F_A,max in N"), "FA,max in N");
    assert_eq!(flat("ohne Formel"), "ohne Formel");
}

#[test]
fn every_symbol_of_the_texts_gets_its_subscript() {
    // A mark that survives would show up as an underscore or caret.
    for code in i18n::codes() {
        for (key, text) in i18n::texts(code).expect("language") {
            let shown = flat(text);
            assert!(!shown.contains('_'), "{code}: {key}: {shown}");
            assert!(!shown.contains('^'), "{code}: {key}: {shown}");
        }
    }
}

#[test]
fn subscript_follows_a_symbol_after_a_difference_mark() {
    let expected = vec![piece("\u{394}F", Level::Base), piece("Vth", Level::Sub)];
    assert_eq!(pieces("\u{394}F_Vth"), expected);
    // A word that ends in a letter keeps its underscore.
    assert_eq!(flat("a\u{394}F_Vth"), "a\u{394}F_Vth");
}
