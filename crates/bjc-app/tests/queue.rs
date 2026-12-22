// BoltJointCheck - crates/bjc-app/tests/queue.rs
// Test: the queue calculates projects in processes of their own and goes on after a break.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bjc_app::batch::{FULFILLED, NOT_FULFILLED, NO_REPORT};
use bjc_app::queue::entry::{Method, Standing};
use bjc_app::queue::job::Settings;
use bjc_app::queue::kept::Ending;
use bjc_app::queue::plan::Plan;
use bjc_app::queue::{command, overview, words, Queue};
use bjc_core::calc::CalcKind;
use bjc_core::model::Joint;
use bjc_core::project::Project;

const PROGRAM: &str = env!("CARGO_BIN_EXE_boltjointcheck");
const WAIT_LIMIT: Duration = Duration::from_secs(60);

fn folder(name: &str) -> PathBuf {
    let own = format!("boltjointcheck-queue-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(own);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("folder");
    folder
}

fn save(path: &Path, load: f64, elements: bool) -> PathBuf {
    let mut joint = Joint::example();
    for own in &mut joint.loads {
        own.force = own.force.map(|part| load * part);
    }
    let kinds = vec![CalcKind::RigidBody, CalcKind::SingleBolt];
    let mut project = Project::new(joint, kinds);
    project.finite_elements = elements;
    project.save(path).expect("project");
    path.to_path_buf()
}

/// A queue that leaves the sleep of the computer alone.
fn queue() -> Queue {
    Queue::new(Plan {
        awake: false,
        ..Plan::default()
    })
}

fn settle(queue: &mut Queue) {
    let start = Instant::now();
    while queue.is_running() {
        assert!(start.elapsed() < WAIT_LIMIT, "the queue does not end");
        std::thread::sleep(Duration::from_millis(20));
        queue.poll(Path::new(PROGRAM));
    }
}

fn run(queue: &mut Queue) {
    queue.start(Path::new(PROGRAM), Settings::default());
    settle(queue);
}

fn standings(queue: &Queue) -> Vec<Standing> {
    queue.entries().iter().map(|own| own.standing()).collect()
}

#[test]
fn projects_get_their_results_and_reports() {
    let folder = folder("results");
    let good = save(&folder.join("M12x1.5 good.bjc"), 1.0, false);
    let weak = save(&folder.join("weak.bjc"), 20.0, false);
    let broken = folder.join("broken.bjc");
    std::fs::write(&broken, "no project").expect("file");
    let mut queue = queue();
    assert_eq!(queue.add(&[good.clone(), weak, broken]), 3);
    assert_eq!(queue.add(&[good]), 0, "a project is listed once");
    assert_eq!(queue.open(), [0, 1], "a faulty input does not run");
    run(&mut queue);
    let fulfilled = Standing::Done(Ending::Fulfilled);
    let failed = Standing::Done(Ending::Failed);
    assert_eq!(standings(&queue), [fulfilled, failed, Standing::Fault]);
    assert!(queue.open().is_empty());
    assert_eq!(queue.order(), [1, 2, 0], "what needs attention comes first");
    let results = queue.folder();
    for name in ["M12x1.5 good.pdf", "M12x1.5 good.csv", "weak.pdf"] {
        assert!(results.join(name).is_file(), "{name}");
    }
    let record = queue.entries()[1].valid().expect("record");
    assert!(record.tightest.as_ref().expect("check").reserve < 0.0);
    assert_eq!(overview::table(&queue).rows.len(), 3);
    assert!(words::summary(&queue).contains('3'));
    std::fs::remove_dir_all(folder).expect("cleaned");
}

#[test]
fn only_what_is_open_runs_again() {
    let folder = folder("again");
    let first = save(&folder.join("first.bjc"), 1.0, false);
    let second = save(&folder.join("second.bjc"), 1.0, false);
    let mut queue = queue();
    queue.plan_mut().csv = false;
    queue.add(&[first.clone(), second]);
    run(&mut queue);
    // Another program run finds the results in the folder.
    let mut later = Queue::new(queue.plan().clone());
    later.refresh();
    assert!(later.open().is_empty());
    // A report that is wanted now, and an input that has changed.
    std::fs::remove_file(later.folder().join("second.pdf")).expect("removed");
    assert_eq!(later.open(), [1]);
    save(&first, 20.0, false);
    later.refresh();
    assert_eq!(later.entries()[0].standing(), Standing::Stale);
    run(&mut later);
    let failed = Standing::Done(Ending::Failed);
    let fulfilled = Standing::Done(Ending::Fulfilled);
    assert_eq!(standings(&later), [failed, fulfilled]);
    assert!(later.folder().join("second.pdf").is_file());
    std::fs::remove_dir_all(folder).expect("cleaned");
}

#[test]
fn a_run_ends_at_the_time_limit_or_on_demand_and_stays_open() {
    let folder = folder("limit");
    let slow = save(&folder.join("a slow.bjc"), 1.0, true);
    let quick = save(&folder.join("b quick.bjc"), 1.0, false);
    let mut queue = queue();
    queue.plan_mut().limit = 1;
    queue.add(&[slow, quick]);
    let method = |queue: &Queue, index: usize| queue.entries()[index].look.method;
    assert!(matches!(method(&queue, 0), Some(Method::Elements(_))));
    assert_eq!(method(&queue, 1), Some(Method::Model));
    assert_eq!(queue.open(), [1, 0], "the quick project goes first");
    run(&mut queue);
    let over = Standing::Done(Ending::TimeOver);
    let fulfilled = Standing::Done(Ending::Fulfilled);
    assert_eq!(standings(&queue), [over, fulfilled]);
    assert_eq!(queue.open(), [0]);
    // Stopped by hand, the project keeps its earlier record.
    queue.plan_mut().limit = 600;
    queue.start(Path::new(PROGRAM), Settings::default());
    std::thread::sleep(Duration::from_millis(500));
    let asked = Instant::now();
    queue.stop();
    assert!(asked.elapsed() < Duration::from_secs(5));
    assert!(!queue.is_running());
    assert_eq!(queue.open(), [0]);
    std::fs::remove_dir_all(folder).expect("cleaned");
}

#[test]
fn a_program_that_breaks_off_does_not_hold_the_others() {
    let folder = folder("broken");
    let paths =
        ["one", "two"].map(|name| save(&folder.join(name).with_extension("bjc"), 1.0, false));
    let mut queue = queue();
    queue.add(&paths);
    // This program ends without a result file.
    let missing = folder.join("no program");
    queue.start(&missing, Settings::default());
    let start = Instant::now();
    while queue.is_running() {
        assert!(start.elapsed() < WAIT_LIMIT, "the queue does not end");
        std::thread::sleep(Duration::from_millis(20));
        queue.poll(&missing);
    }
    let broken = Standing::Done(Ending::Broken);
    assert_eq!(standings(&queue), [broken, broken]);
    assert_eq!(queue.open(), [0, 1]);
    std::fs::remove_dir_all(folder).expect("cleaned");
}

#[test]
fn a_project_added_meanwhile_runs_as_well() {
    let folder = folder("added");
    let first = save(&folder.join("first.bjc"), 1.0, false);
    let mut queue = queue();
    queue.add(&[first]);
    queue.start(Path::new(PROGRAM), Settings::default());
    let other = folder.join("other");
    std::fs::create_dir_all(&other).expect("folder");
    let second = save(&other.join("First.bjc"), 1.0, false);
    assert_eq!(queue.add(&[second]), 1);
    settle(&mut queue);
    let fulfilled = Standing::Done(Ending::Fulfilled);
    assert_eq!(standings(&queue), [fulfilled, fulfilled]);
    // Two projects of one name keep their results apart.
    assert!(queue.folder().join("First (2).pdf").is_file());
    std::fs::remove_dir_all(folder).expect("cleaned");
}

#[test]
fn the_command_line_calculates_a_folder() {
    let folder = folder("command");
    let program = Path::new(PROGRAM);
    assert_eq!(command::run(program, &folder, 60), NO_REPORT);
    save(&folder.join("good.bjc"), 1.0, false);
    assert_eq!(command::run(program, &folder, 60), FULFILLED);
    save(&folder.join("weak.bjc"), 20.0, false);
    assert_eq!(command::run(program, &folder, 60), NOT_FULFILLED);
    let call = |words: &[&str]| {
        let words: Vec<std::ffi::OsString> = words.iter().map(Into::into).collect();
        command::read(&words)
    };
    let read = call(&["bjc", "--batch", "a", "--limit", "20"]);
    assert_eq!(read, Some((PathBuf::from("a"), 20)));
    assert_eq!(call(&["bjc", "--batch"]), None);
    assert_eq!(call(&["bjc", "--batch", "a", "b"]), None);
    std::fs::remove_dir_all(folder).expect("cleaned");
}
