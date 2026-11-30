// SPDX-License-Identifier: Apache-2.0
//! A facet a kind owes only while another facet holds one value, and the corpus
//! that separates a document that owes it from one that does not (#2161).
//!
//! [The check layer](../../../../docs/spec/check-layer.md#testing-a-check-without-a-failing-fixture-does-not-ship)
//! sets the floor: "every check ships with at least one fixture that it fails
//! and one that it passes." The tree under `fixtures/facet-required-when/` is
//! written to be wrong under the four mistakes this reading is easiest to make.
//!
//! The first is a reading that ignores the condition, which is the engine
//! before `facets.require_when`: it reports `debts/paid-missing.md`. The second
//! is a reading that stops at the kind's own declaration: `debt` declares no
//! facet contract, so the condition can only come from walking to `record`,
//! and such a reading misses `debts/open-missing.md`. The third reads an absent
//! condition facet as one that holds, and reports `debts/unset.md` twice. The
//! fourth lets a condition on one kind excuse a kind that requires the facet
//! outright, and misses `ledgers/paid-missing.md`.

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

const RULE: &str = headwater_check::facet_required::RULE;

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn source() -> headwater_yaml::Mapping {
    let text = std::fs::read_to_string(fixtures_dir().join("facet-required-when.taxonomy.yml"))
        .expect("the fixture taxonomy");
    headwater_yaml::load(&text)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone()
}

fn run() -> Run {
    let corpus = Corpus::new(fixtures_dir(), "facet-required-when");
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
            lock: "sha256:facet-required-when-fixture",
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
            source: "engine/crates/check/fixtures/facet-required-when.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    )
}

/// The findings this rule reported, as `(path, message)`, in a stable order.
fn reported(run: &Run) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == RULE)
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

/// The decisive case table, as the adjudication of #2161 states it.
///
/// | document | status | `waiting_on` | expected |
/// |---|---|---|---|
/// | `debts/open-missing.md` | current | absent | one finding naming `waiting_on` |
/// | `debts/paid-missing.md` | discharged | absent | no finding of this rule |
/// | `debts/open-present.md` | current | `build` | no finding |
#[test]
fn a_discharged_record_owes_no_waiting_on_and_a_current_one_still_does() {
    let run = run();
    let found = reported(&run);

    let open = over(&found, "facet-required-when/debts/open-missing.md");
    assert_eq!(
        open,
        vec!["`debt` requires the facet `waiting_on`, and it is not declared"],
        "a current record without the facet must be reported once, through the parent's condition: {found:?}"
    );
    assert!(
        over(&found, "facet-required-when/debts/paid-missing.md").is_empty(),
        "a discharged record does not owe the facet: {found:?}"
    );
    assert!(
        over(&found, "facet-required-when/debts/open-present.md").is_empty(),
        "a current record that states the facet owes nothing: {found:?}"
    );
}

/// An absent condition facet does not hold, as an expectation's `when` reads
/// it. The document is reported for `status`, which it owes on its own, and
/// not a second time for `waiting_on`.
#[test]
fn a_record_with_no_status_is_reported_for_the_status_alone() {
    let run = run();
    let found = reported(&run);
    assert_eq!(
        over(&found, "facet-required-when/debts/unset.md"),
        vec!["`debt` requires the facet `status`, and it is not declared"],
        "{found:?}"
    );
}

/// A condition declared on one kind does not excuse another kind that requires
/// the same facet outright.
#[test]
fn a_kind_that_requires_the_facet_outright_is_not_excused_by_the_status() {
    let run = run();
    let found = reported(&run);
    assert_eq!(
        over(&found, "facet-required-when/ledgers/paid-missing.md"),
        vec!["`ledger` requires the facet `waiting_on`, and it is not declared"],
        "{found:?}"
    );
}

/// The contract still names the facet for every reader that lists what a kind
/// owes, `headwater new` among them, and the condition is the inherited one.
#[test]
fn the_contract_lists_the_facet_and_the_condition_is_inherited() {
    let shape = Shape::read(&source()).expect("the shape reads");
    assert!(shape
        .required_facets("debt")
        .iter()
        .any(|facet| facet == "waiting_on"));
    assert_eq!(
        shape.requirement_condition("debt", "waiting_on"),
        Some(&[("status".to_string(), "current".to_string())][..])
    );
    assert_eq!(shape.requirement_condition("ledger", "waiting_on"), None);
    assert_eq!(shape.requirement_condition("debt", "status"), None);
}

/// A child that requires outright what its parent requires under a condition
/// owes the facet on every document, whatever the status.
#[test]
fn a_child_that_requires_the_facet_outright_owes_it_whatever_the_status() {
    let run = run();
    let found = reported(&run);
    assert_eq!(
        over(&found, "facet-required-when/bonds/paid-missing.md"),
        vec!["`bond` requires the facet `waiting_on`, and it is not declared"],
        "{found:?}"
    );
    let shape = Shape::read(&source()).expect("the shape reads");
    assert_eq!(shape.requirement_condition("bond", "waiting_on"), None);
}
