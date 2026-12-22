// SPDX-License-Identifier: Apache-2.0
//! A section a kind owes only while a facet holds one value, and the corpus
//! that separates a document that owes it from one that does not (#2374,
//! HW-DR-0182).
//!
//! [The check layer](../../../../docs/spec/check-layer.md#testing-a-check-without-a-failing-fixture-does-not-ship)
//! sets the floor: "every check ships with at least one fixture that it fails
//! and one that it passes." The tree under `fixtures/section-required-when/` is
//! written to be wrong under the mistakes this reading is easiest to make.
//!
//! A reading that ignores the condition, which is the engine before
//! `sections.require_when`, either reports `proposals/proposed-missing.md` or
//! never reports `proposals/accepted-missing.md`. A reading that stops at the
//! kind's own declaration finds no condition on `proposal`, because the clause
//! stands on the abstract `motion`. A reading of the front matter alone
//! misses `states/accepted/folder-missing.md`, whose folder makes it accepted.
//! A reading that lets the parent's condition excuse a child that requires the
//! section outright misses `charters/proposed-missing.md`. And a placeholder
//! reading that holds every listed section names the empty `Review` of
//! `proposals/proposed-empty.md`, which nothing owes yet.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Date, Declared, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

/// As every other recorded run: a verdict is a function of the injected clock.
const PINNED: &str = "2026-08-12";

const MISSING: &str = headwater_check::sections::RULE;

const UNWRITTEN: &str = headwater_check::placeholder::RULE;

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn source() -> headwater_yaml::Mapping {
    let text = std::fs::read_to_string(fixtures_dir().join("section-required-when.taxonomy.yml"))
        .expect("the fixture taxonomy");
    headwater_yaml::load(&text)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone()
}

fn run() -> Run {
    let corpus = Corpus::new(fixtures_dir(), "section-required-when");
    let root = source();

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
            lock: "sha256:section-required-when-fixture",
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
            source: "engine/crates/check/fixtures/section-required-when.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    )
}

/// The findings `rule` reported, as `(path, message)`, in a stable order.
fn reported(run: &Run, rule: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| (finding.path.clone(), finding.message.clone()))
        .collect();
    found.sort();
    found
}

fn over<'a>(found: &'a [(String, String)], path: &str) -> Vec<&'a str> {
    found
        .iter()
        .filter(|(at, _)| at == path)
        .map(|(_, message)| message.as_str())
        .collect()
}

/// The decisive case table, as the adjudication of #2374 states it.
///
/// | document | status | headings | expected |
/// |---|---|---|---|
/// | `proposals/accepted-missing.md` | accepted | no Review | one finding naming `Review` |
/// | `proposals/proposed-missing.md` | proposed | no Review | none |
/// | `proposals/accepted-present.md` | accepted | `## review` | none |
/// | `proposals/no-status.md` | absent | no Review | none |
/// | `states/accepted/folder-missing.md` | from the folder | no Review | one |
/// | `charters/proposed-missing.md` | proposed, child requires outright | no Review | one |
/// | `proposals/release-missing.md` | accepted | no `Release criteria` | one |
#[test]
fn an_accepted_proposal_owes_its_review_and_a_proposed_one_does_not() {
    let run = run();
    let found = reported(&run, MISSING);
    let at = |path: &str| over(&found, &format!("section-required-when/{path}"));

    assert_eq!(
        at("proposals/accepted-missing.md"),
        vec!["`proposal` requires the section `Review`, and no heading of this document says so"],
        "an accepted proposal with no Review is reported once, through the parent's condition: {found:?}"
    );
    assert!(
        at("proposals/proposed-missing.md").is_empty(),
        "a proposed proposal owes no Review: {found:?}"
    );
    assert!(
        at("proposals/accepted-present.md").is_empty(),
        "a lower-case heading names the section: {found:?}"
    );
    assert!(
        at("proposals/no-status.md").is_empty(),
        "an absent status holds no condition: {found:?}"
    );
    assert_eq!(
        at("states/accepted/folder-missing.md"),
        vec!["`proposal` requires the section `Review`, and no heading of this document says so"],
        "a status its folder supplies holds the condition (HW-DR-0139): {found:?}"
    );
    assert_eq!(
        at("charters/proposed-missing.md"),
        vec!["`charter` requires the section `Review`, and no heading of this document says so"],
        "a child that requires the section outright owes it whatever the status: {found:?}"
    );
    assert_eq!(
        at("proposals/release-missing.md"),
        vec!["`proposal` requires the section `Release criteria`, and no heading of this document says so"],
        "a two-word section owed under a condition is held: {found:?}"
    );
    assert!(
        at("proposals/accepted-empty.md").is_empty()
            && at("proposals/proposed-empty.md").is_empty(),
        "a heading that is present satisfies the contract, empty or not: {found:?}"
    );
    let severities: Vec<_> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == MISSING)
        .map(|finding| finding.severity)
        .collect();
    assert!(
        severities
            .iter()
            .all(|severity| *severity == headwater_check::finding::Severity::Error),
        "a conditional section missing is the same error as an unconditional one: {severities:?}"
    );
}

/// | document | status | headings | expected |
/// |---|---|---|---|
/// | `proposals/accepted-empty.md` | accepted | `## Review` with nothing under it | one `scaffold.placeholder.unwritten` |
/// | `proposals/proposed-empty.md` | proposed | `## Review` with nothing under it | none |
#[test]
fn an_empty_review_is_unwritten_only_where_the_state_owes_it() {
    let run = run();
    let found = reported(&run, UNWRITTEN);
    let at = |path: &str| over(&found, &format!("section-required-when/{path}"));

    assert_eq!(
        at("proposals/accepted-empty.md"),
        vec!["the section `Review` that `proposal` requires has nothing under its heading"],
        "an accepted proposal with an empty Review is named once: {found:?}"
    );
    assert!(
        at("proposals/proposed-empty.md").is_empty(),
        "a proposed proposal owes no Review, so its empty heading is not unwritten: {found:?}"
    );
}

/// The owed set is read at the document's resolved values, so a status its
/// folder binds decides whether an empty heading is unwritten (HW-DR-0139). A
/// reading of the front matter alone finds no status in either document.
///
/// | document | status | headings | expected |
/// |---|---|---|---|
/// | `states/accepted/folder-empty.md` | accepted, from the folder | `## Review` with nothing under it | one `scaffold.placeholder.unwritten` |
/// | `states/proposed/folder-empty.md` | proposed, from the folder | `## Review` with nothing under it | none |
#[test]
fn an_empty_review_is_unwritten_where_the_folder_supplies_the_owed_state() {
    let run = run();
    let found = reported(&run, UNWRITTEN);
    let at = |path: &str| over(&found, &format!("section-required-when/{path}"));

    assert_eq!(
        at("states/accepted/folder-empty.md"),
        vec!["the section `Review` that `proposal` requires has nothing under its heading"],
        "a folder that binds the owed status makes the empty Review unwritten: {found:?}"
    );
    assert!(
        at("states/proposed/folder-empty.md").is_empty(),
        "a folder that binds another status owes no Review: {found:?}"
    );
}

/// The contract lists a conditional section, as it lists a conditional facet,
/// and the condition is the parent's, unless a kind in the chain requires the
/// section outright.
#[test]
fn the_contract_lists_the_section_and_the_condition_is_inherited() {
    let shape = Shape::read(&source()).expect("the shape reads");
    assert_eq!(
        shape.required_sections("proposal"),
        ["Context", "Review", "Release criteria"]
    );
    let accepted = [("status".to_string(), "accepted".to_string())];
    assert_eq!(
        shape.section_condition("proposal", "Review"),
        Some(&accepted[..])
    );
    assert_eq!(
        shape.section_condition("proposal", "  release CRITERIA "),
        Some(&accepted[..]),
        "a section name compares as a heading does"
    );
    assert_eq!(shape.section_condition("proposal", "Context"), None);
    assert_eq!(shape.section_condition("charter", "Review"), None);
    assert_eq!(
        shape.required_sections("charter"),
        ["Context", "Review", "Release criteria"],
        "a section the parent conditions and the child requires is listed once"
    );

    let front = |text: &str| {
        headwater_yaml::load(text)
            .expect("front matter loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone()
    };
    assert_eq!(
        shape.sections_owed("proposal", &front("status: proposed\n")),
        ["Context"]
    );
    assert_eq!(
        shape.sections_owed("proposal", &front("status: accepted\n")),
        ["Context", "Review", "Release criteria"]
    );
    assert_eq!(
        shape.sections_owed("proposal", &front("status: [accepted]\n")),
        ["Context"],
        "a list is not the scalar a condition names"
    );
    assert_eq!(
        shape.sections_owed("charter", &front("status: proposed\n")),
        ["Context", "Review"]
    );
}

/// A condition of two pairs holds only where both hold, as an expectation's
/// `when` reads, and a value that differs by case does not hold.
#[test]
fn a_condition_holds_only_where_every_pair_holds() {
    let condition = [
        ("status".to_string(), "accepted".to_string()),
        ("track".to_string(), "fast".to_string()),
    ];
    let front = |text: &str| {
        headwater_yaml::load(text)
            .expect("front matter loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone()
    };
    let holds = |text: &str| headwater_check::shape::condition_holds(&condition, &front(text));
    assert!(holds("status: accepted\ntrack: fast\n"));
    assert!(!holds("status: accepted\ntrack: slow\n"));
    assert!(!holds("status: proposed\ntrack: fast\n"));
    assert!(!holds("status: accepted\n"));
    assert!(!holds("status: Accepted\ntrack: fast\n"));
}
