// BoltJointCheck - crates/bjc-app/tests/expression.rs
// Tests of the arithmetic expressions of the number fields.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use bjc_app::expression::{evaluate, evaluate_whole, Problem};

fn value(text: &str) -> f64 {
    match evaluate(text) {
        Ok(value) => value,
        Err(problem) => panic!("{text}: {problem:?}"),
    }
}

fn close(text: &str, expected: f64) {
    let found = value(text);
    assert!(
        (found - expected).abs() < 1e-12,
        "{text}: {found} instead of {expected}"
    );
}

#[test]
fn products_bind_tighter_than_sums() {
    assert_eq!(value("1+2*3"), 7.0);
    assert_eq!(value("(1+2)*3"), 9.0);
    assert_eq!(value("10-4-3"), 3.0);
    assert_eq!(value("12/3/2"), 2.0);
    assert_eq!(value("2*(3+4)"), 14.0);
}

#[test]
fn powers_bind_to_the_right_and_tighter_than_a_sign() {
    assert_eq!(value("2^3^2"), 512.0);
    assert_eq!(value("-2^2"), -4.0);
    assert_eq!(value("(-2)^2"), 4.0);
    assert_eq!(value("2^-1"), 0.5);
    assert_eq!(value("3*2^2"), 12.0);
}

#[test]
fn signs_may_repeat() {
    assert_eq!(value("--3"), 3.0);
    assert_eq!(value("-+3"), -3.0);
    assert_eq!(value("4*-2"), -8.0);
    assert_eq!(value("\u{2212}5+1"), -4.0);
}

#[test]
fn comma_and_point_both_mark_the_decimals() {
    assert_eq!(value("1,5*2"), 3.0);
    assert_eq!(value(" 1.5 + 0,25 "), 1.75);
    assert_eq!(value(",5"), 0.5);
    assert_eq!(value("2e3"), 2000.0);
    assert_eq!(value("1,5e-1"), 0.15);
}

#[test]
fn every_function_gives_its_value() {
    close("sin(pi()/2)", 1.0);
    close("cos(pi())", -1.0);
    close("tan(pi()/4)", 1.0);
    close("asin(1)", PI / 2.0);
    close("acos(0)", PI / 2.0);
    close("atan(1)", PI / 4.0);
    close("sqr(16)", 4.0);
    close("sqrt(16)", 4.0);
    close("deg(pi())", 180.0);
    close("rad(90)", PI / 2.0);
    close("SIN(0)", 0.0);
}

#[test]
fn degrees_and_radians_convert_back_and_forth() {
    for angle in [0.0, 12.5, 45.0, 90.0, 270.0, -30.0] {
        close(&format!("deg(rad({angle}))"), angle);
    }
    close("cos(rad(60))", 0.5);
}

#[test]
fn texts_without_value_name_the_reason() {
    assert_eq!(evaluate("2*"), Err(Problem::Unfinished));
    assert_eq!(evaluate("(1+2"), Err(Problem::Unfinished));
    assert_eq!(evaluate("1+2)"), Err(Problem::Unexpected(4)));
    assert_eq!(evaluate("2 $ 3"), Err(Problem::Unexpected(3)));
    assert_eq!(evaluate("1.2.3"), Err(Problem::Unexpected(4)));
    assert_eq!(
        evaluate("log(2)"),
        Err(Problem::UnknownFunction("log".into()))
    );
    assert_eq!(evaluate("pi(2)"), Err(Problem::NoArgument("pi".into())));
    assert_eq!(evaluate("sin()"), Err(Problem::OneArgument("sin".into())));
    assert_eq!(evaluate("1/0"), Err(Problem::DivisionByZero));
    assert_eq!(
        evaluate("asin(2)"),
        Err(Problem::OutsideUnit("asin".into()))
    );
    assert_eq!(
        evaluate("acos(-1,5)"),
        Err(Problem::OutsideUnit("acos".into()))
    );
    assert_eq!(evaluate("sqr(-1)"), Err(Problem::NegativeRoot));
    assert_eq!(evaluate("sqrt(-1)"), Err(Problem::NegativeRoot));
    assert_eq!(evaluate("0^-1"), Err(Problem::NotFinite));
    assert_eq!(evaluate("10^400"), Err(Problem::NotFinite));
    let deep = format!("{}1{}", "(".repeat(100), ")".repeat(100));
    assert_eq!(evaluate(&deep), Err(Problem::TooDeep));
}

#[test]
fn whole_fields_take_whole_values_only() {
    assert_eq!(evaluate_whole("12/3"), Ok(4.0));
    assert_eq!(evaluate_whole("sqr(2)^2"), Ok(2.0));
    assert!(matches!(evaluate_whole("7/2"), Err(Problem::NotWhole(_))));
}

#[test]
fn every_reason_has_a_text() {
    let problems = [
        Problem::Unexpected(3),
        Problem::Unfinished,
        Problem::UnknownFunction("log".into()),
        Problem::NoArgument("pi".into()),
        Problem::OneArgument("sin".into()),
        Problem::DivisionByZero,
        Problem::OutsideUnit("asin".into()),
        Problem::NegativeRoot,
        Problem::NotFinite,
        Problem::NotWhole(3.5),
        Problem::TooDeep,
    ];
    for problem in problems {
        let text = problem.message();
        assert!(!text.contains("expression."), "{problem:?} has no text");
        assert!(!text.contains('{'), "{problem:?}: {text}");
    }
    assert!(Problem::NotWhole(3.5).message().contains("3,5"));
}
