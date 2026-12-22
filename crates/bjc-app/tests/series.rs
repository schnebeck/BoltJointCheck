// BoltJointCheck - crates/bjc-app/tests/series.rs
// Series of variants: points, lines, project files and results of the queue.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bjc_app::i18n;
use bjc_app::queue::job::Settings;
use bjc_app::queue::plan::Plan;
use bjc_app::queue::{words as queue_words, Queue};
use bjc_app::samples;
use bjc_app::series::curve::{Curve, Point, Share, Verdict, MOST_LINES};
use bjc_app::series::model::{self, Series};
use bjc_app::series::{kept, projects, table, words};
use bjc_app::sizing;
use bjc_core::coverage::covered;
use bjc_core::fem::MeshLevel;
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::series::range::Range;
use bjc_core::series::{Follow, Kind, Quantity};

fn joint() -> Joint {
    samples::PATTERN.project().expect("sample").joint
}

fn quantity(kind: Kind, index: usize) -> Quantity {
    Quantity { kind, index }
}

fn series(joint: &Joint, own: Quantity, range: Range) -> Series {
    let found = model::series(joint, own, range, Follow::ALL);
    found.expect("value").expect("range")
}

fn loads() -> Series {
    let range = Range {
        from: 50.0,
        to: 300.0,
        step: 50.0,
    };
    series(&joint(), quantity(Kind::AllLoads, 0), range)
}

#[test]
fn a_point_shows_what_the_joint_by_itself_shows() {
    let joint = joint();
    let own = quantity(Kind::Thickness, 1);
    let range = Range::around(Kind::Thickness, own.value(&joint).expect("value"));
    let found = series(&joint, own, range);
    assert!(found.curve.points.len() > 4);
    for (place, point) in found.curve.points.iter().enumerate() {
        let alone = sizing::present(&found.joints[place]).expect("variant");
        if point.verdict == Verdict::Missing {
            assert!(!point.note.is_empty() && point.shares.is_empty());
            continue;
        }
        let share = |check: &sizing::Check| check.reserve;
        let alone: Vec<f64> = alone.checks.iter().filter_map(share).collect();
        let shown: Vec<f64> = point.shares.iter().map(|own| own.reserve).collect();
        assert_eq!(shown, alone, "{}", point.value);
    }
}

#[test]
fn more_load_leaves_less_reserve() {
    let curve = loads().curve;
    let least = |point: &Point| point.tightest().map(|own| own.reserve);
    let known: Vec<f64> = curve.points.iter().filter_map(least).collect();
    assert!(known.len() > 1);
    assert!(known.windows(2).all(|pair| pair[1] <= pair[0]), "{known:?}");
    assert_eq!(curve.points[0].verdict, Verdict::Fulfilled);
    let last = curve.points.last().expect("point").verdict;
    assert_ne!(last, Verdict::Fulfilled);
}

#[test]
fn every_value_of_every_sample_gives_a_series_quickly() {
    let start = Instant::now();
    let mut count = 0u32;
    for sample in samples::ALL {
        let joint = sample.project().expect("sample").joint;
        for kind in Kind::ALL {
            for index in kind.places(&joint) {
                let own = quantity(kind, index);
                let present = own.value(&joint).expect("value");
                let found = series(&joint, own, Range::around(kind, present));
                assert!(!words::title(&joint, own).is_empty());
                assert_eq!(found.curve.points.len(), found.joints.len());
                count += found.joints.len() as u32;
            }
        }
    }
    let each = start.elapsed() / count;
    println!("{count} variants, {each:?} each");
    assert!(each < Duration::from_millis(40), "{each:?}");
}

fn point(value: f64, verdict: Verdict, shares: &[(&str, f64)]) -> Point {
    let share = |(check, reserve): &(&str, f64)| Share {
        check: check.to_string(),
        reserve: *reserve,
    };
    Point {
        value,
        verdict,
        note: "note".to_string(),
        shares: shares.iter().map(share).collect(),
    }
}

fn curve(points: Vec<Point>) -> Curve {
    Curve {
        title: "Dicke P2".to_string(),
        unit: "mm".to_string(),
        present: 15.0,
        points,
    }
}

#[test]
fn the_deciding_checks_stand_out() {
    let rows = (0..12).map(|place| {
        let names = ["A", "B", "C", "D", "E", "F"];
        let least = place % 5;
        let share = |(index, name)| (name, if index == least { -0.1 } else { 0.5 });
        let shares: Vec<_> = names.into_iter().enumerate().map(share).collect();
        point(place as f64, Verdict::Failed, &shares)
    });
    let lines = curve(rows.collect()).lines();
    assert_eq!(lines.len(), 6);
    let main: Vec<&str> = lines
        .iter()
        .filter(|line| line.main)
        .map(|line| line.check.as_str())
        .collect();
    assert_eq!(main.len(), MOST_LINES);
    assert_eq!(main, ["A", "B", "C", "D"]);
}

#[test]
fn the_next_smallest_reserves_join_a_single_deciding_check() {
    let shares = [("A", 3.0), ("B", 0.1), ("C", 0.2), ("D", 0.3)];
    let points = [1.0, 2.0].map(|value| point(value, Verdict::Fulfilled, &shares));
    let lines = curve(points.to_vec()).lines();
    let main: Vec<bool> = lines.iter().map(|line| line.main).collect();
    assert_eq!(main, [false, true, true, true]);
}

#[test]
fn ranges_and_suggestion_follow_the_verdicts() {
    use Verdict::{Failed, Fulfilled, Missing};
    let verdicts = [Fulfilled, Failed, Missing, Fulfilled, Fulfilled];
    let points = verdicts.into_iter().zip([10.0, 12.0, 14.0, 16.0, 18.0]);
    let points = points.map(|(verdict, value)| point(value, verdict, &[("A", 0.1)]));
    let found = curve(points.collect());
    assert_eq!(found.fulfilled(), [[0, 0], [3, 4]]);
    assert_eq!(found.suggestion(), Some(3));
    let text = words::fulfilled(&found).expect("results");
    assert!(text.contains("10; 16"), "{text}");
    assert!(text.ends_with("18\u{202f}mm"), "{text}");
}

fn folder(name: &str) -> PathBuf {
    let own = format!("boltjointcheck-series-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(own);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("folder");
    folder
}

#[test]
fn a_series_becomes_projects_and_never_replaces_files() {
    let near = folder("files");
    let base = samples::PATTERN.project().expect("sample");
    let found = loads();
    let write = || {
        let mesh = MeshLevel::Fine;
        projects::write(&found, &base, mesh, &near, "Test: 1/2").expect("written")
    };
    let first = write();
    assert_eq!(first.len(), found.calculable().len());
    for (path, member) in &first {
        let project = Project::load(path).expect("project");
        assert!(project.finite_elements);
        assert_eq!(project.joint.fem.mesh, MeshLevel::Fine);
        let own = found
            .curve
            .points
            .iter()
            .position(|point| point.value == member.value);
        assert_eq!(project.joint.loads, found.joints[own.expect("point")].loads);
    }
    let second = write();
    assert_ne!(first[0].1.series, second[0].1.series);
    assert_eq!(first[0].1.value, second[0].1.value);
    std::fs::remove_dir_all(near).expect("cleaned");
}

/// The queue calculates the series without finite elements here, so its
/// curve must be that of the model calculation.
#[test]
fn the_results_of_the_queue_give_the_same_curve() {
    let near = folder("queue");
    let base = samples::PATTERN.project().expect("sample");
    let found = loads();
    let mesh = MeshLevel::Coarse;
    let variants = projects::write(&found, &base, mesh, &near, "flange").expect("written");
    let mut known = Vec::new();
    for (path, member) in variants {
        let mut project = Project::load(&path).expect("project");
        project.finite_elements = false;
        project.save(&path).expect("saved");
        let own = found
            .curve
            .points
            .iter()
            .find(|own| own.value == member.value);
        if own.is_some_and(|own| own.verdict != Verdict::Missing) {
            known.push((path, member));
        }
    }
    let count = known.len();
    let mut queue = Queue::new(Plan {
        awake: false,
        ..Plan::default()
    });
    queue.add_series(known);
    let text = toml::to_string(queue.plan()).expect("text");
    let again: Plan = toml::from_str(&text).expect("plan");
    assert_eq!(&again, queue.plan(), "the series outlives the program");
    let places = kept::places(&queue, count - 1);
    assert_eq!(places.len(), count);
    let empty = kept::curve(&queue, &places).expect("curve");
    assert!(empty
        .points
        .iter()
        .all(|own| own.verdict == Verdict::Missing));
    let program = Path::new(env!("CARGO_BIN_EXE_boltjointcheck"));
    let settings = Settings {
        language: i18n::current().to_string(),
        ..Settings::default()
    };
    queue.start(program, settings);
    let start = Instant::now();
    while queue.is_running() {
        assert!(start.elapsed() < Duration::from_secs(60), "no end");
        std::thread::sleep(Duration::from_millis(20));
        queue.poll(program);
    }
    let shown = kept::curve(&queue, &places).expect("curve");
    let model = &found.curve.points[..count];
    for (own, model) in shown.points.iter().zip(model) {
        assert_eq!((own.value, own.verdict), (model.value, model.verdict));
        assert_eq!(own.shares.len(), model.shares.len());
        for (own, model) in own.shares.iter().zip(&model.shares) {
            assert_eq!(own.check, model.check);
            assert!((own.reserve - model.reserve).abs() < 1e-9);
        }
    }
    let written = table::table(&shown);
    assert_eq!(written.rows.len(), count);
    assert!(written
        .rows
        .iter()
        .all(|row| row.len() == written.head.len()));
    std::fs::remove_dir_all(near).expect("cleaned");
}

#[test]
fn a_plan_without_series_still_opens() {
    let text = "[[projects]]\npath = \"/a/b.bjc\"\nname = \"b\"\n";
    let plan: Plan = toml::from_str(text).expect("plan");
    assert_eq!(plan.projects[0].member, None);
}

#[test]
fn nothing_is_judged_outside_the_model_calculation() {
    let mut count = 0;
    for sample in samples::ALL {
        let joint = sample.project().expect("sample").joint;
        if covered(&joint) {
            continue;
        }
        let range = Range::around(Kind::FrictionInterface, 0.15);
        let found = series(&joint, quantity(Kind::FrictionInterface, 0), range);
        assert!(found.present.is_none(), "{}", sample.key);
        assert_eq!(words::fulfilled(&found.curve), None, "{}", sample.key);
        assert!(!found.calculable().is_empty(), "{}", sample.key);
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn a_joint_outside_the_model_names_both_meshes() {
    let near = folder("meshes");
    let outside = |sample: &&&samples::Sample| {
        let project = sample.project().expect("sample");
        !covered(&project.joint) && project.joint.fem.mesh == MeshLevel::Coarse
    };
    let outside = samples::ALL.iter().find(outside).expect("sample");
    let save = |name: &str, sample: &samples::Sample| {
        let mut project = sample.project().expect("sample");
        project.finite_elements = true;
        let path = near.join(name);
        project.save(&path).expect("saved");
        path
    };
    let paths = [
        save("plain.bjc", &samples::PATTERN),
        save("outside.bjc", outside),
    ];
    let mut queue = Queue::default();
    queue.add(&paths);
    let methods: Vec<&str> = queue.entries().iter().map(queue_words::method).collect();
    assert_ne!(methods[0], methods[1]);
    assert!(!queue.entries()[0].look.both_meshes);
    assert!(queue.entries()[1].look.both_meshes);
    std::fs::remove_dir_all(near).expect("cleaned");
}
