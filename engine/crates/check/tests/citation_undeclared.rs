// SPDX-License-Identifier: Apache-2.0
//! The decisive fixture of `relation.citation.undeclared` (#2023): a file
//! inside the declared scope of a `comment-scan` anchor kind that cites a
//! minted identifier, where the document of that identifier declares no edge
//! onto the file.
//!
//! [HW-DR-0122](../../../../docs/decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)
//! rules what this file holds: a citation inside the declared scope makes the
//! check propose the edge, a `comment-scan` scope counts in no coverage
//! reading, and the scope pattern binds as a walk of the source tree. The
//! table of the fixture tree is in
//! `engine/crates/check/fixtures/citation-undeclared.taxonomy.yml`.
//!
//! Each variant of the taxonomy is the fixture taxonomy with one marked line
//! replaced, so two arms differ in that line alone.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::change::Unbound;
use headwater_check::{Cache, Context, Date, Declared, Finding, Patch, Register, Run, Shape};
use headwater_graph::anchors::{CommentScan, Resolvers};
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const PINNED: &str = "2026-08-12";
/// Spelled out rather than read from the module, so this file compiles and
/// fails against an engine that does not have the rule.
const RULE: &str = "relation.citation.undeclared";
const UNMATCHED: &str = headwater_check::scope_unmatched::RULE;
const UNGOVERNED: &str = headwater_check::scope_ratchet::RULE;

const CITED: &str = "docs/0001-cited-and-undeclared.md";
const DECLARED: &str = "docs/0002-cited-and-declared.md";
const UNCLAIMED: &str = "docs/0003-cited-and-unclaimed.md";
/// Names its cited file under `exercised_by`, onto the `code_site` anchor kind.
const NAMED: &str = "docs/0004-cited-and-named-under-another-anchor-kind.md";

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/citation-undeclared")
}

fn fixture_taxonomy() -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/citation-undeclared.taxonomy.yml"),
    )
    .expect("the fixture taxonomy")
}

/// The fixture taxonomy with the line marked `variant: <marker>` replaced by
/// `with`.
fn variant(marker: &str, with: &str) -> String {
    let source = fixture_taxonomy();
    let tag = format!("# variant: {marker}");
    assert!(source.contains(&tag), "the fixture marks `{tag}`");
    source
        .lines()
        .map(|line| match line.contains(&tag) {
            true => with.to_string(),
            false => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Every claim the resolver treats as minted: `X-VER-0001`, `0002` and `0004`, and
/// not `X-VER-0003`, whose document stands with no claim, or `X-VER-9999`,
/// which `code/tests/d_test.rs` cites and no document holds.
fn minted() -> BTreeSet<String> {
    ["X-VER-0001", "X-VER-0002", "X-VER-0004"]
        .into_iter()
        .map(String::from)
        .collect()
}

fn at() -> Context {
    Context::at(Date::parse(PINNED).expect("the pinned date"))
}

/// Run every check over the fixture tree under `source`, with the resolvers
/// `headwater check` registers: `comment-scan` only where an anchor kind
/// that names it carries a pattern, as `headwater_api` decides.
fn run(source: &str, ctx: &Context) -> Run {
    let corpus = Corpus::new(base(), "docs");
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
    let mut resolvers = Resolvers::over(&corpus);
    if let Some(pattern) = declarations
        .anchors
        .iter()
        .find(|anchor| anchor.resolver == "comment-scan")
        .and_then(|anchor| anchor.pattern.clone())
    {
        resolvers = resolvers
            .with(Box::new(CommentScan::new(base(), pattern, minted())))
            .expect("comment-scan is the only resolver this fixture adds");
    }
    let graph = Graph::build(&taken, &declarations, &resolvers, &corpus, &config);
    let coverage = headwater_graph::scope::Scope::declared(&declarations).coverage(
        &resolvers,
        &base(),
        &[],
        &[],
        headwater_graph::scope::Ignored::default(),
    );
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: "sha256:citation-undeclared-fixture",
            taxonomy: &taxonomy,
            shape: &shape,
            relations: &declarations,
            config: &config,
            register: &register,
            observations: &headwater_check::Observations::empty(),
            pin: None,
            lock_stale: None,
            agent_budgets: &[],
            scope_coverage: Some(&coverage),
            harvests: &[],
            imports: &[],
            adoption: None,
            source: "engine/crates/check/fixtures/citation-undeclared.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        ctx,
        &mut Cache::disabled(),
    )
}

fn of<'a>(run: &'a Run, rule: &str) -> Vec<&'a Finding> {
    run.findings
        .iter()
        .filter(|finding| finding.rule == rule)
        .collect()
}

fn half(path: &str, relation: &str, id: &str) -> Patch {
    Patch::Half {
        path: path.to_string(),
        relation: relation.to_string(),
        id: id.to_string(),
        members: None,
        attributes: vec![],
    }
}

/// The decisive case. Before the rule, the run raised
/// `relation.scope.unmatched` for `code/tests/**` with the resolver's refusal,
/// because `comment-scan` binds no pattern on its own, and no citation
/// finding at all.
#[test]
fn each_cited_file_in_the_scope_is_one_warning_on_the_cited_document_with_the_edge_to_write() {
    let run = run(&fixture_taxonomy(), &at());
    let unmatched = of(&run, UNMATCHED);
    assert!(
        unmatched.is_empty(),
        "a `comment-scan` scope binds as a walk of the source tree: {unmatched:#?}"
    );
    let found = of(&run, RULE);
    assert_eq!(
        found.len(),
        2,
        "one finding for each cited file in the scope: {found:#?}"
    );
    for finding in &found {
        assert_eq!(finding.path, CITED);
        assert_eq!(finding.severity, headwater_check::Severity::Warn);
    }
    let patches: Vec<&Patch> = found
        .iter()
        .filter_map(|finding| finding.patch.as_ref())
        .collect();
    assert_eq!(
        patches,
        vec![
            &half(CITED, "cited_in", "code/tests/a_test.rs"),
            &half(CITED, "cited_in", "code/tests/b_test.py"),
        ]
    );
    assert!(found[0].message.contains("`code/tests/a_test.rs`"));
    assert!(found[0].message.contains("`X-VER-0001`"));
}

/// A pair an edge already asserts, an identifier the claim store does not
/// hold, a file outside every scope pattern, a file that cites nothing and a
/// file that holds the identifier only in a string literal are each silent,
/// in the same run as the decisive case.
#[test]
fn an_asserted_pair_an_unminted_identifier_and_a_file_outside_the_scope_are_silent() {
    let run = run(&fixture_taxonomy(), &at());
    let found = of(&run, RULE);
    assert!(
        found.iter().all(|finding| finding.path != DECLARED),
        "the pair `X-VER-0002` already asserts: {found:#?}"
    );
    assert!(
        found.iter().all(|finding| finding.path != UNCLAIMED),
        "a document whose identifier the claim store does not hold: {found:#?}"
    );
    // The written target of an edge onto another anchor kind asserts the
    // pair: no `test_site` pattern matched `code/tests/i_test.rs` for it.
    assert!(
        found.iter().all(|finding| finding.path != NAMED),
        "a document that names the file it is cited in under another relation: {found:#?}"
    );
    for silent in [
        "X-VER-9999",
        "code/other/e.rs",
        "code/tests/f_test.rs",
        "code/tests/g_test.py",
    ] {
        assert!(
            found
                .iter()
                .all(|finding| !finding.message.contains(silent)),
            "`{silent}` raises nothing: {found:#?}"
        );
    }
}

#[test]
fn a_taxonomy_with_no_pattern_registers_no_scan_and_reports_nothing() {
    let run = run(&variant("no pattern", ""), &at());
    assert!(of(&run, RULE).is_empty());
}

#[test]
fn a_taxonomy_with_no_scope_reports_nothing() {
    let run = run(&variant("no scope", ""), &at());
    assert!(of(&run, RULE).is_empty());
}

/// Two relations admit the pair, so which one is meant is the author's call:
/// the finding names both and carries no patch.
#[test]
fn two_relations_that_admit_the_pair_name_both_and_carry_no_patch() {
    let second = "  tested_in:\n    family: evidence\n    from: [verification]\n    to:   \
                  [test_site]\n    cardinality: many\n    created_by: agent";
    let run = run(&variant("a second relation", second), &at());
    let found = of(&run, RULE);
    assert_eq!(found.len(), 2, "{found:#?}");
    for finding in &found {
        assert!(finding.patch.is_none(), "{finding:#?}");
        assert!(
            finding.message.contains("`cited_in`") && finding.message.contains("`tested_in`"),
            "{}",
            finding.message
        );
    }
}

/// A file a change adds under a `comment-scan` scope is owed no governance
/// edge: that scope counts in no coverage reading (HW-DR-0122).
#[test]
fn a_file_added_under_a_citation_scope_is_owed_no_governance_edge() {
    let manifest = "headwater change 1\nadded\tcode/tests/f_test.rs\n";
    let change = Unbound::read(manifest, |_: &Path| Ok(Vec::new()))
        .expect("the manifest reads")
        .bind(|_| false);
    let run = run(&fixture_taxonomy(), &at().scoped_to(change));
    let ungoverned = of(&run, UNGOVERNED);
    assert!(ungoverned.is_empty(), "{ungoverned:#?}");
}

/// A relation from the verification kind onto a document kind, and a relation
/// from another kind onto the anchor kind, do not admit the pair. So the one
/// relation that does is the patch, and neither of the others is named.
#[test]
fn a_relation_with_another_endpoint_does_not_admit_the_pair() {
    let others = "  reviews:\n    family: evidence\n    from: [verification]\n    to:   \
                  [verification]\n    cardinality: many\n    created_by: author\n  noted_in:\n    \
                  family: evidence\n    from: [note]\n    to:   [test_site]\n    cardinality: \
                  many\n    created_by: agent";
    let run = run(&variant("a second relation", others), &at());
    let found = of(&run, RULE);
    assert_eq!(found.len(), 2, "{found:#?}");
    for finding in &found {
        assert!(
            matches!(&finding.patch, Some(Patch::Half { relation, .. }) if relation == "cited_in"),
            "{finding:#?}"
        );
        assert!(
            !finding.message.contains("reviews") && !finding.message.contains("noted_in"),
            "{}",
            finding.message
        );
    }
}

/// The walk does not wave a citation scope through: a pattern that matches no
/// file of the tree is still refused, in the words the source tree gives, and
/// the scope then reads no citation.
#[test]
fn a_citation_scope_pattern_that_matches_nothing_is_still_unmatched() {
    let run = run(&variant("no scope", "    scope: [\"nowhere/**\"]"), &at());
    let unmatched = of(&run, UNMATCHED);
    assert_eq!(unmatched.len(), 1, "{unmatched:#?}");
    assert!(
        unmatched[0].message.contains("`nowhere/**`"),
        "{}",
        unmatched[0].message
    );
    assert!(of(&run, RULE).is_empty());
}
