// BoltJointCheck - crates/bjc-app/src/speed/checks.rs
// Tests of the comparison and the choice of the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::report::{deviation, Ending, Measured};
use super::text::compose;
use super::Setup;

fn run(card: bool, single: bool, total: f64, force: f64) -> Measured {
    let output = [
        "card -".to_string(),
        "unknowns 1000".to_string(),
        format!("factor {:.3}", total / 2.0),
        format!("total {total:.3}"),
        format!("bolt 1-1 {force:.6e} 2.0e2 3.0e3"),
        "bolt 1-2 1.5e4 -1.0e2 2.5e3".to_string(),
    ];
    Measured {
        setup: Setup {
            card,
            single,
            threads: 4,
            large: false,
        },
        output: output.to_vec(),
        trace: vec!["fem-contact: factorised in 1.0 s".to_string()],
        seconds: total,
        ending: Ending::Exited(0),
    }
}

#[test]
fn equal_runs_do_not_deviate() {
    let base = run(false, false, 10.0, 1.2e4);
    assert_eq!(deviation(&base, &run(false, true, 8.0, 1.2e4)), Some(0.0));
    let off = deviation(&base, &run(false, true, 8.0, 1.2001e4)).unwrap();
    assert!(off > 1e-6 && off < 1e-4, "{off}");
    let far = deviation(&base, &run(false, true, 8.0, 1.3e4)).unwrap();
    assert!(far > super::report::ALLOWED, "{far}");
}

#[test]
fn failed_run_has_no_deviation() {
    let base = run(false, false, 10.0, 1.2e4);
    let mut failed = run(true, true, 5.0, 1.2e4);
    failed.ending = Ending::TimedOut;
    assert_eq!(deviation(&base, &failed), None);
}

#[test]
fn best_is_the_fastest_with_equal_forces() {
    let runs = [
        run(false, false, 30.0, 1.2e4),
        run(false, false, 10.0, 1.2e4),
        run(false, true, 8.0, 1.2e4),
        run(true, true, 5.0, 1.3e4),
        run(false, true, 9.0, 1.2e4),
    ];
    let (text, best) = compose(&["os: test".into()], &[], &runs, true);
    let best = best.unwrap();
    assert!(!best.card && best.single);
    assert!(text.contains("os: test"));
    assert!(text.contains("factorised in 1.0 s") && text.contains("bolt 1-2"));
}

#[test]
fn large_model_decides_when_two_of_its_settings_ended() {
    let large = |mut run: Measured| {
        run.setup.large = true;
        run
    };
    let runs = [
        run(false, false, 12.0, 1.2e4),
        run(false, false, 10.0, 1.2e4),
        run(false, true, 9.0, 1.2e4),
        run(true, true, 9.5, 1.2e4),
        large(run(false, false, 60.0, 2.0e4)),
        large(run(false, true, 50.0, 2.0e4)),
        large(run(true, true, 40.0, 2.0e4)),
    ];
    let (text, best) = compose(&[], &[], &runs, true);
    let best = best.unwrap();
    assert!(best.card && best.single && !best.large, "{text}");
}
