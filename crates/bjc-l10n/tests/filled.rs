// BoltJointCheck - crates/bjc-l10n/tests/filled.rs
// Places of a text and the words that fill them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_l10n::filled;

#[test]
fn places_take_their_arguments_in_any_order() {
    assert_eq!(filled("{1} and {0}, {1}", &["a", "b"]), "b and a, b");
    assert_eq!(filled("nothing here", &["a"]), "nothing here");
}

#[test]
fn braces_in_the_words_of_the_user_stay() {
    assert_eq!(filled("{0} on {1}", &["{1}", "P2"]), "{1} on P2");
}

#[test]
fn a_brace_without_an_argument_stays() {
    assert_eq!(filled("{2} { {x} {0", &["a"]), "{2} { {x} {0");
}
