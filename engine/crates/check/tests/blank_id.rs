// SPDX-License-Identifier: Apache-2.0
//! `identifier.unusable` counts a blank `id` with an absent one, under a kind
//! that a relation admits and that names no identifier scheme (#2862).
//!
//! The tree under `fixtures/blank-id/` holds one page of each, and one page
//! with an `id` that another tool wrote. The binary's side of this is
//! `blank_target.rs` in `headwater-cli`.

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

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn build() -> Run {
    let corpus = Corpus::new(fixtures(), "blank-id");
    let source = std::fs::read_to_string(fixtures().join("blank-id.taxonomy.yml"))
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
            lock: "sha256:blank-id-fixture",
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
            source: "engine/crates/check/fixtures/blank-id.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    )
}

#[test]
fn a_kind_with_no_scheme_is_one_finding_that_counts_a_blank_and_an_absent_id() {
    let run = build();
    let found: Vec<(&str, &str)> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == "identifier.unusable")
        .map(|finding| (finding.path.as_str(), finding.message.as_str()))
        .collect();
    assert_eq!(
        found,
        [(
            "engine/crates/check/fixtures/blank-id.taxonomy.yml",
            "the kind `page` declares no identifier scheme, and 2 of the 3 documents of the kind write no `id` or a blank one, so no edge can name them"
        )]
    );
}
