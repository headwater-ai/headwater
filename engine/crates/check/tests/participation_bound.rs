// SPDX-License-Identifier: Apache-2.0
//! An expectation whose `when` names a facet that the folder supplies (#2398).
//!
//! [HW-DR-0139](../../../../docs/decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md)
//! rules that a facet a shelf binds from its folder takes the folder's value,
//! and that every reader reads that value. `relation.participation.overdue`
//! decides whether an expectation applies to a document by its `when`, and
//! until #2398 it read the front matter as written. So a document whose folder
//! supplied the value fell outside the expectation, and the rule reported
//! nothing for it.
//!
//! The tree under `fixtures/participation-bound/` holds three proposals, each
//! past the window and each with no edge. They differ only in where `fill`
//! comes from and what it is:
//!
//! | document | `fill` from | expectation `when: {fill: forward}` | findings |
//! |---|---|---|---|
//! | `forward/late.md` | the folder | applies | one |
//! | `backfill/late.md` | the folder | does not apply | none |
//! | `forward/stated.md` | the front matter | applies | one |
//!
//! The third row is the control, and it is reported under either reading.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Date, Declared, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

/// Every proposal entered its state on 2026-08-01, eleven days before this
/// date, and the window is one day.
const PINNED: &str = "2026-08-12";

const RULE: &str = headwater_check::participation::RULE;

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn run() -> Run {
    let corpus = Corpus::new(fixtures_dir(), "participation-bound");
    let source = std::fs::read_to_string(fixtures_dir().join("participation-bound.taxonomy.yml"))
        .expect("the fixture taxonomy");
    let root = headwater_yaml::load(&source)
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
            lock: "sha256:participation-bound-fixture",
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
            source: "engine/crates/check/fixtures/participation-bound.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    )
}

/// The documents this rule reported, relative to the tree, sorted.
fn reported(run: &Run) -> Vec<String> {
    let mut names: Vec<String> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == RULE)
        .filter_map(|finding| finding.path.strip_prefix("participation-bound/"))
        .map(|name| name.to_string())
        .collect();
    names.sort();
    names
}

/// The table above, row for row.
#[test]
fn a_when_that_names_a_folder_facet_reads_the_value_the_folder_supplies() {
    let run = run();
    assert_eq!(
        reported(&run),
        vec![
            "forward/late.md".to_string(),
            "forward/stated.md".to_string()
        ],
        "the expectation applies to every proposal under `forward/`, whether the \
         folder or the front matter supplies `fill`, and to none under `backfill/`"
    );
}

/// The rule ran over all three proposals, so the empty `backfill/` row is a
/// verdict rather than a document the rule never reached.
#[test]
fn every_proposal_is_an_instance_of_the_rule() {
    let run = run();
    let mut instances: Vec<&str> = run
        .instances
        .iter()
        .filter(|instance| instance.rule == RULE)
        // The centre is the first document a neighbourhood instance reads.
        .filter_map(|instance| instance.reads.first())
        .map(|input| input.path.as_str())
        .collect();
    instances.sort_unstable();
    assert_eq!(
        instances,
        vec![
            "participation-bound/backfill/late.md",
            "participation-bound/forward/late.md",
            "participation-bound/forward/stated.md",
        ]
    );
}
