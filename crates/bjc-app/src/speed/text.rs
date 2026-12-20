// BoltJointCheck - crates/bjc-app/src/speed/text.rs
// Text of the report of the speed test and the choice of the fastest setting.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::Write;

use super::report::{deviation, ending, label, Measured, ALLOWED};
use super::Setup;
use crate::build_info;
use crate::i18n::{fill, tr};

/// Most lines of the trace of one run in the report.
const TRACE_LINES: usize = 150;

/// Words of the trace lines of the card search, which the report shows once.
const SEARCH: [&str; 6] = [
    "loaded ",
    "version ",
    "cards ",
    "card memory",
    "taken ",
    "failed with",
];

/// The reference of `run`: the first run of its model.
fn reference(runs: &[Measured], run: &Measured) -> Option<usize> {
    runs.iter()
        .position(|first| first.setup.large == run.setup.large)
}

/// Mean time of each setting of one model over its runs with forces equal
/// to the reference, in the order of the first run; the warm-up run, the
/// very first, counts for no mean.
fn means(runs: &[Measured], large: bool) -> Vec<(Setup, f64)> {
    let mut sums: Vec<(Setup, f64, usize)> = Vec::new();
    for run in runs.iter().skip(1) {
        let Some(base) = reference(runs, run).filter(|_| run.setup.large == large) else {
            continue;
        };
        let equal = deviation(&runs[base], run).is_some_and(|value| value <= ALLOWED);
        let (Some(total), true) = (run.number("total"), equal) else {
            continue;
        };
        match sums.iter_mut().find(|(setup, _, _)| *setup == run.setup) {
            Some(entry) => {
                entry.1 += total;
                entry.2 += 1;
            }
            None => sums.push((run.setup, total, 1)),
        }
    }
    sums.into_iter()
        .map(|(setup, sum, count)| (setup, sum / count as f64))
        .collect()
}

fn table(text: &mut String, runs: &[Measured]) {
    let _ = writeln!(
        text,
        "\n{}\n{}",
        tr("speed.report_runs"),
        tr("speed.report_columns")
    );
    for (index, run) in runs.iter().enumerate() {
        let shown = |key| {
            run.number(key)
                .map_or("-".into(), |value| format!("{value:.1}"))
        };
        let card = run.fact("card").filter(|name| *name != "-").unwrap_or("");
        let name = match index {
            0 => fill("speed.warm", &[&label(run.setup)]),
            _ => label(run.setup),
        };
        let base = reference(runs, run).map(|at| &runs[at]);
        let ending = ending(run, base);
        let (total, factor) = (shown("total"), shown("factor"));
        let row = [
            (index + 1).to_string(),
            name,
            total,
            factor,
            ending,
            card.to_string(),
        ];
        let _ = writeln!(text, "{}", row.join(" | "));
    }
}

/// Means of one model; the fastest setting with its mean.
fn summary(text: &mut String, runs: &[Measured], large: bool) -> Option<(Setup, f64, String)> {
    let means = means(runs, large);
    if means.is_empty() {
        return None;
    }
    let key = if large {
        "speed.report_means_large"
    } else {
        "speed.report_means"
    };
    let _ = writeln!(text, "\n{}", tr(key));
    let base = means.first().map(|entry| entry.1);
    for (setup, mean) in &means {
        let _ = writeln!(
            text,
            "{}: {mean:.1}\u{202f}s{}",
            label(*setup),
            change(base, *mean)
        );
    }
    let best = means.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1))?;
    Some((best.0, best.1, change(base, best.1)))
}

/// The text of the report and the fastest setting with equal forces: of
/// the large model when two of its settings ended, else of the program's
/// mesh.
pub fn compose(
    machine: &[String],
    search: &[String],
    runs: &[Measured],
    complete: bool,
) -> (String, Option<Setup>) {
    let mut text = String::new();
    let stamp = chrono::Local::now().format("%Y-%m-%d %H:%M");
    let _ = writeln!(text, "{}\n", tr("speed.report_title"));
    let _ = writeln!(text, "{}", fill("speed.report_date", &[&stamp.to_string()]));
    let program = fill("speed.report_program", &[&build_info::version()]);
    let _ = writeln!(text, "{program}");
    section(&mut text, "speed.report_machine", machine);
    section(&mut text, "speed.report_search", search);
    let unknowns = |large: bool| {
        let run = runs.iter().filter(|run| run.setup.large == large);
        run.filter_map(|run| run.fact("unknowns"))
            .next()
            .unwrap_or("-")
    };
    let model = [tr("sample.flange"), unknowns(false), unknowns(true)];
    let _ = writeln!(text, "\n{}", fill("speed.report_model", &model));
    table(&mut text, runs);
    if !complete {
        let _ = writeln!(text, "{}", tr("speed.report_partial"));
    }
    let medium = summary(&mut text, runs, false);
    let larger = summary(&mut text, runs, true).filter(|_| means(runs, true).len() > 1);
    let best = larger.or(medium);
    let _ = match &best {
        Some((setup, mean, gain)) => {
            let values = [label(*setup), format!("{mean:.1}"), gain.clone()];
            let line = fill("speed.report_best", &[&values[0], &values[1], &values[2]]);
            writeln!(text, "\n{line}")
        }
        None => writeln!(text, "\n{}", tr("speed.report_none")),
    };
    let _ = writeln!(text, "{}", tr("speed.report_tolerance"));
    trace(&mut text, runs);
    let chosen = best.map(|(setup, _, _)| Setup {
        large: false,
        ..setup
    });
    (text, chosen)
}

fn change(base: Option<f64>, mean: f64) -> String {
    match base {
        Some(base) if base > 0.0 => format!(" ({:+.0}\u{202f}%)", (mean / base - 1.0) * 100.0),
        _ => String::new(),
    }
}

fn section(text: &mut String, key: &'static str, lines: &[String]) {
    let _ = writeln!(text, "\n{}", tr(key));
    for line in lines {
        let _ = writeln!(text, "  {line}");
    }
}

fn trace(text: &mut String, runs: &[Measured]) {
    let _ = writeln!(text, "\n{}", tr("speed.report_trace"));
    for (index, run) in runs.iter().enumerate() {
        let _ = writeln!(text, "\n[{}] {}", index + 1, label(run.setup));
        let facts = run
            .output
            .iter()
            .filter(|line| !line.starts_with("search "));
        for line in facts {
            let _ = writeln!(text, "  {line}");
        }
        let kept: Vec<&String> = if run.succeeded() {
            let solver = run
                .trace
                .iter()
                .filter(|line| line.starts_with("fem-contact"));
            let search = |line: &&String| SEARCH.iter().any(|word| line.contains(word));
            solver
                .filter(|line| !search(line))
                .take(TRACE_LINES)
                .collect()
        } else {
            let skip = run.trace.len().saturating_sub(TRACE_LINES);
            run.trace.iter().skip(skip).collect()
        };
        for line in kept {
            let _ = writeln!(text, "  {line}");
        }
    }
}
