// SPDX-License-Identifier: Apache-2.0
//! `relation.scope.unreached`: the gaps of a governed scope as they stand,
//! with no change (#2460, HW-DR-0175).
//!
//! The corpus is the slice A marker fixture: `fixtures/scope-marker/` holds
//! one spec that governs the module `a/` in full and `d/D1.java` alone. Under
//! `scope-marker-src/` the modules `b/`, `c/`, `e/`, `e/sub/` and `f/` (one
//! file) stand with nothing reaching them. The taxonomy is `scope-marker.taxonomy.yml` with an
//! obligation and a control appended, because the rule runs only where a
//! control names it.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Date, Declared, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const RULE: &str = headwater_check::scope_unreached::RULE;

const MARKER: &str = "scope-marker";

/// The one line of the fixture taxonomy that declares the scope entry.
const MARKED: &str = "      - {pattern: scope-marker-src/**, marker: pom.xml}\n";

/// The obligation and the control that turn the rule on.
const CONTROL: &str = "\nobligations:\n  OB-FIX-1:\n    statement: Every file of the governed \
    scope is reached\n    rationale: A file no document reaches is behavior nobody wrote down\n    \
    class: coverage\n    prevents: content.inconsistent\n    severity: medium\n\ncontrols:\n  \
    CT-FIX-1:\n    mechanism: check:relation.scope.unreached\n    discharges: [OB-FIX-1]\n    \
    trigger: pull_request\n    posture: advisory\n    acts: detective\n";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The fixture taxonomy with the scope entry written as `entries`, one line
/// each, and the control appended where `control` holds.
fn taxonomy(entries: &[&str], control: bool) -> String {
    let text = std::fs::read_to_string(fixtures_dir().join(format!("{MARKER}.taxonomy.yml")))
        .expect("the fixture taxonomy");
    assert_eq!(
        text.matches(MARKED).count(),
        1,
        "the fixture declares the entry once"
    );
    let lines: String = entries
        .iter()
        .map(|entry| format!("      - {entry}\n"))
        .collect();
    let text = text.replacen(MARKED, &lines, 1);
    match control {
        true => format!("{text}{CONTROL}"),
        false => text,
    }
}

/// A run over the marker fixture with no change.
fn run(source: &str) -> Run {
    let corpus = Corpus::new(fixtures_dir(), MARKER);
    let root = headwater_yaml::load(source)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let declarations = Declarations::read(&root).expect("the declarations read");
    let register = Register::read(&root).expect("the register reads");
    let shape = Shape::read(&root).expect("the shape reads");
    let taken = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &config,
    );
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: "sha256:scope-unreached-fixture",
            taxonomy: &taxonomy,
            shape: &shape,
            relations: &declarations,
            config: &config,
            register: &register,
            observations: &headwater_check::Observations::empty(),
            pin: None,
            lock_stale: None,
            agent_budgets: &[],
            scope_coverage: None,
            harvests: &[],
            imports: &[],
            adoption: None,
            source: "engine/crates/check/fixtures/scope-marker.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse("2026-12-17").expect("the date")),
        &mut Cache::disabled(),
    )
}

/// The path of each finding of the rule, in report order.
fn paths(run: &Run) -> Vec<&str> {
    run.findings
        .iter()
        .filter(|finding| finding.rule == RULE)
        .map(|finding| finding.path.as_str())
        .collect()
}

const MARKED_ENTRY: &str = "{pattern: scope-marker-src/**, marker: pom.xml}";

/// Under the marker, each module that nothing reaches is one finding at its
/// folder, the nested module `e/sub/` is its own, and neither `a/`, which the
/// spec governs, nor `d/`, which it reaches in part, gives one.
#[test]
fn each_unreached_module_is_one_finding_and_a_partly_reached_one_is_none() {
    let ran = run(&taxonomy(&[MARKED_ENTRY], true));
    assert_eq!(
        paths(&ran),
        [
            "scope-marker-src/b",
            "scope-marker-src/c",
            "scope-marker-src/e",
            "scope-marker-src/e/sub",
            "scope-marker-src/f",
        ]
    );
    let c = ran
        .findings
        .iter()
        .find(|finding| finding.rule == RULE && finding.path == "scope-marker-src/c")
        .expect("the finding at c/");
    assert_eq!(c.severity, headwater_check::Severity::Warn);
    assert!(
        c.patch.is_none(),
        "which document governs it is the author's call"
    );
    assert!(
        c.message.contains("holds `pom.xml` and 3 files"),
        "{}",
        c.message
    );
    // A module of one file is one finding too, and the count is singular.
    let f = ran
        .findings
        .iter()
        .find(|finding| finding.rule == RULE && finding.path == "scope-marker-src/f")
        .expect("the finding at f/, a module of one file");
    assert!(
        f.message.contains("holds `pom.xml` and 1 file that"),
        "{}",
        f.message
    );
}

/// With no control that names it, the rule reports nothing and makes no
/// instance.
#[test]
fn no_control_no_finding() {
    let ran = run(&taxonomy(&[MARKED_ENTRY], false));
    assert_eq!(paths(&ran), Vec::<&str>::new());
}

/// Two plain entries that both admit `c/`: each ungoverned file is one
/// finding, and a file both admit is reported once.
#[test]
fn a_path_two_entries_admit_is_reported_once() {
    let ran = run(&taxonomy(
        &["scope-marker-src/**", "scope-marker-src/c/**"],
        true,
    ));
    let found = paths(&ran);
    let c: Vec<&str> = found
        .iter()
        .copied()
        .filter(|path| path.starts_with("scope-marker-src/c/"))
        .collect();
    assert_eq!(
        c,
        [
            "scope-marker-src/c/C1.java",
            "scope-marker-src/c/C2.java",
            "scope-marker-src/c/pom.xml",
        ]
    );
    assert!(found.contains(&"scope-marker-src/d/D2.java"), "{found:?}");
    assert!(!found.contains(&"scope-marker-src/d/D1.java"), "{found:?}");
    assert!(
        !found
            .iter()
            .any(|path| path.starts_with("scope-marker-src/a/")),
        "{found:?}"
    );
}

/// A marked entry and a plain one that both admit `c/`: the unit of the
/// marked entry holds the files, so `c/` is one finding and not three.
#[test]
fn a_unit_holds_a_file_that_a_plain_entry_also_admits() {
    let ran = run(&taxonomy(&[MARKED_ENTRY, "scope-marker-src/c/**"], true));
    let found = paths(&ran);
    assert!(found.contains(&"scope-marker-src/c"), "{found:?}");
    assert!(
        !found
            .iter()
            .any(|path| path.starts_with("scope-marker-src/c/")),
        "{found:?}"
    );
}
