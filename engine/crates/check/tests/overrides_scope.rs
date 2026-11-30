// SPDX-License-Identifier: Apache-2.0
//! A back-link of `overrides` names the part of the loser that its winner
//! displaces, because the `scope` attribute is owned by the winner and the
//! inverse half mirrors it (#1721).
//!
//! One loser carries five winners, each for a different part.
//!
//! **A reciprocity fix that wrote the bare back-link** patches winner one's
//! loser with `overridden_by: DEC-FIX-winner-one` and no scope. The reader of
//! the loser learns that it is overridden, and not which part. That is the
//! behavior before #1721, and the first case fails on it.
//!
//! **A reciprocity fix that copied only from the source** writes a bare
//! `overrides` onto winner four, which wrote no half while the loser wrote the
//! back-link with a scope. The mirror rule would then read the bare source as
//! the authority, and its fix would erase the one statement of the scope.
//!
//! **A world with no mirror rule** passes the loser's back-link to winner two,
//! whose scope is `something else` while winner two writes
//! `the retention period`.
//!
//! **A mirror rule that reported the source** reports winner two's own entry
//! rather than the back-link, which is the half that is wrong.
//!
//! **A mirror rule that read every attribute** reports the symmetric pair
//! with the partner, whose two `note` values differ by design, or the `cites`
//! pair, whose `note` is edge-owned.
//!
//! What applying both patches writes, and that a second run then reports
//! neither rule, is held end to end through `headwater check --fix` in
//! `engine/crates/cli/tests/overrides_scope_fix.rs`, because this crate cannot
//! reach the splice without a dependency cycle.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Date, Declared, Finding, Patch, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const PINNED: &str = "2026-11-30";

/// Named as literals, as the sibling tables do.
const RECIPROCITY: &str = "relation.reciprocity.missing";
const DIVERGED: &str = "relation.attribute.diverged";

const TREE: &str = "overrides-scope";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn run() -> Run {
    let corpus = Corpus::new(fixtures_dir(), TREE);
    let source = std::fs::read_to_string(fixtures_dir().join(format!("{TREE}.taxonomy.yml")))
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
    let lock = format!("sha256:{TREE}-fixture");
    let source = format!("engine/crates/check/fixtures/{TREE}.taxonomy.yml");
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: &lock,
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
            source: &source,
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    )
}

fn path(file: &str) -> String {
    format!("{TREE}/decisions/{file}")
}

/// The findings of `rule`, wherever they anchor.
fn findings<'a>(run: &'a Run, rule: &str) -> Vec<&'a Finding> {
    run.findings
        .iter()
        .filter(|finding| finding.rule == rule)
        .collect()
}

fn half(file: &str, relation: &str, id: &str, scope: &str) -> Patch {
    Patch::Half {
        path: path(file),
        relation: relation.to_string(),
        id: id.to_string(),
        members: None,
        attributes: vec![("scope".to_string(), scope.to_string())],
    }
}

/// The reciprocity fix writes the back-link with the scope its winner wrote,
/// and writes a missing source half with the scope its back-link wrote.
#[test]
fn the_missing_half_is_patched_with_the_scope_of_the_half_that_exists() {
    let run = run();
    let found = findings(&run, RECIPROCITY);
    assert_eq!(
        found.len(),
        2,
        "winner one lacks its back-link, and winner four its own half: {found:#?}"
    );
    let on_one: Vec<&&Finding> = found
        .iter()
        .filter(|finding| finding.path == path("winner-one.md"))
        .collect();
    assert_eq!(on_one.len(), 1, "{found:#?}");
    assert_eq!(
        on_one[0].patch,
        Some(half(
            "loser.md",
            "overridden_by",
            "DEC-FIX-winner-one",
            "the storage choice"
        )),
        "the back-link names which part winner one displaces"
    );
    let on_loser: Vec<&&Finding> = found
        .iter()
        .filter(|finding| finding.path == path("loser.md"))
        .collect();
    assert_eq!(on_loser.len(), 1, "{found:#?}");
    assert_eq!(
        on_loser[0].patch,
        Some(half(
            "winner-four.md",
            "overrides",
            "DEC-FIX-loser",
            "the naming scheme"
        )),
        "the source half keeps the one statement of the scope"
    );
}

/// The back-link to winner two carries another scope, so the mirror rule
/// reports it, on the loser, with a patch that writes winner two's scope.
#[test]
fn a_back_link_whose_scope_differs_from_its_winner_is_reported_on_the_loser() {
    let run = run();
    let found: Vec<&Finding> = findings(&run, DIVERGED)
        .into_iter()
        .filter(|finding| finding.path != path("question.md"))
        .collect();
    assert_eq!(
        found.len(),
        2,
        "two back-links of `overrides` diverge: {found:#?}"
    );
    // A bare back-link to a winner that writes a scope is a difference too.
    let bare: Vec<&&Finding> = found.iter().filter(|finding| finding.line == 9).collect();
    assert_eq!(bare.len(), 1, "{found:#?}");
    assert_eq!(
        bare[0].patch,
        Some(half(
            "loser.md",
            "overridden_by",
            "DEC-FIX-winner-five",
            "the backup window"
        )),
    );
    let found: Vec<&&Finding> = found.iter().filter(|finding| finding.line != 9).collect();
    let finding = found[0];
    assert_eq!(
        finding.path,
        path("loser.md"),
        "the back-link is the wrong half"
    );
    assert_eq!(
        finding.line, 6,
        "the finding anchors at the entry naming winner two"
    );
    assert_eq!(
        finding.patch,
        Some(half(
            "loser.md",
            "overridden_by",
            "DEC-FIX-winner-two",
            "the retention period"
        )),
    );
    assert!(
        finding.message.contains("something else")
            && finding.message.contains("the retention period"),
        "the message names both values: {}",
        finding.message
    );
}

/// The fix replaces the whole entry, so it keeps the attribute that another
/// end owns beside the corrected one.
#[test]
fn the_fix_of_a_diverged_back_link_keeps_its_other_attributes() {
    let run = run();
    let found: Vec<&Finding> = findings(&run, DIVERGED)
        .into_iter()
        .filter(|finding| finding.path == path("question.md"))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "the back-link to the answer diverges: {found:#?}"
    );
    assert_eq!(
        found[0].patch,
        Some(Patch::Half {
            path: path("question.md"),
            relation: "answered_by".to_string(),
            id: "DEC-FIX-answer".to_string(),
            members: None,
            attributes: vec![
                ("scope".to_string(), "the first part".to_string()),
                ("note".to_string(), "agreed in review".to_string()),
            ],
        }),
    );
}

/// No winner is reported by the mirror rule, and it reads no pair of a
/// symmetric relation, of a relation whose attribute another end owns, or of a
/// relation with no inverse.
#[test]
fn no_source_and_no_other_pair_is_reported() {
    let run = run();
    for file in [
        "winner-one.md",
        "winner-two.md",
        "winner-three.md",
        "winner-four.md",
        "winner-five.md",
        "partner.md",
        "citer.md",
    ] {
        let on: Vec<&Finding> = findings(&run, DIVERGED)
            .into_iter()
            .filter(|finding| finding.path == path(file))
            .collect();
        assert_eq!(
            on,
            Vec::<&Finding>::new(),
            "{file} is not a wrong back-link"
        );
    }
    let instances: Vec<_> = run
        .instances
        .iter()
        .filter(|instance| instance.rule == DIVERGED)
        .collect();
    // Five pairs of `overrides` and one of `answers`. The symmetric pair, the
    // `cites` pair and the `remarks` edge make none.
    assert_eq!(instances.len(), 6, "{instances:#?}");
    let read: Vec<&str> = instances
        .iter()
        .flat_map(|instance| instance.reads.iter().map(|input| input.path.as_str()))
        .collect();
    for file in ["partner.md", "citer.md"] {
        assert!(
            !read.contains(&path(file).as_str()),
            "the rule generates no instance over {file}'s pair: {read:?}"
        );
    }
}
