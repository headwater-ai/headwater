// SPDX-License-Identifier: Apache-2.0
//! A declared conflict that a later decision has settled.
//!
//! The owner ruled on #1541 (2026-11-30): "Silence when resolved." Two
//! `current` decisions joined by `conflicts_with` stop warning once a current
//! decision overrides one side and links the other, which is the remedy
//! [the taxonomy model](../../../../docs/spec/taxonomy-model.md) and
//! [the assurance model](../../../../docs/spec/assurance-model.md) already
//! state. The cases below are the ways a rule about it is easy to get wrong.
//!
//! **A rule keyed on the name `overrides`** reports the settled pair, because
//! the succession relation of this taxonomy is `prevails_over`.
//!
//! **A rule that read any override as a settlement** goes quiet on the
//! `unlinked-` pair, whose winner never links the other end.
//!
//! **A rule that ignored the winner's state** goes quiet on the `retired-`
//! pair, whose winner is superseded, and on the `drafted-` pair, whose winner
//! is a draft.
//!
//! **A rule that read the declared half alone** reports the `backlinked-`
//! pair, whose loser writes `prevailed_by` and whose winner writes no
//! `prevails_over`.
//!
//! **A rule that looked for a third document** reports the `direct-` pair,
//! where the other end of the conflict is the winner.
//!
//! **A rule that read a succession edge in either direction** goes quiet on
//! the `reversed-` pair, where an end prevails over a third document that
//! links the other end, and **a rule that took an end as its own winner** goes
//! quiet on the `selfish-` pair, where an end prevails over itself.
//!
//! **A rule whose cache key did not cover the winner** serves a stale silence
//! after the winner is deleted or superseded.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Date, Declared, Finding, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

/// As every other recorded run: a verdict is a function of the injected clock.
const PINNED: &str = "2026-08-12";

/// Named as a literal rather than through the crate, so this table compiles
/// and fails on the change's absence before the change exists.
const RULE: &str = "relation.pair.invalid";

const TREE: &str = "adjudicated-pair";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// One run over the tree under `root` and the fixture taxonomy, through
/// `cache`.
fn run_at(root: &Path, cache: &mut Cache) -> Run {
    let corpus = Corpus::new(root, TREE);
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
    let source = format!("engine/crates/check/fixtures/{TREE}.taxonomy.yml");
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: LOCK,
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
        cache,
    )
}

const LOCK: &str = "sha256:adjudicated-pair-fixture";

fn run() -> Run {
    run_at(&fixtures_dir(), &mut Cache::disabled())
}

fn path(file: &str) -> String {
    format!("{TREE}/decisions/{file}")
}

/// The findings of this rule reported against one file.
fn against<'a>(run: &'a Run, file: &str) -> Vec<&'a Finding> {
    let wanted = path(file);
    run.findings
        .iter()
        .filter(|finding| finding.rule == RULE)
        .filter(|finding| finding.path == wanted)
        .collect()
}

/// The decisive case. Each pair is two `current` decisions that declare
/// `conflicts_with` at each other, and a third decision prevails over one end.
/// Only a current winner that links the other end settles the pair.
#[test]
fn a_conflict_goes_quiet_only_while_a_current_winner_overrides_one_end_and_links_the_other() {
    let run = run();
    for file in ["settled-a.md", "settled-b.md"] {
        let found = against(&run, file);
        assert!(
            found.is_empty(),
            "a settled pair is quiet on {file}: {found:?}"
        );
    }
    for file in ["unlinked-a.md", "unlinked-b.md"] {
        let found = against(&run, file);
        assert_eq!(
            found.len(),
            1,
            "a winner that never links the other end settles nothing on {file}: {found:?}"
        );
        assert!(
            found[0].remediation.contains("`prevails_over`"),
            "the remedy names the succession relation this taxonomy declares: {}",
            found[0].remediation
        );
    }
    for file in ["retired-a.md", "retired-b.md"] {
        let found = against(&run, file);
        assert_eq!(
            found.len(),
            1,
            "a superseded winner settles nothing on {file}: {found:?}"
        );
    }
}

/// The loser names its winner with the inverse half, and the winner writes no
/// `prevails_over`. The graph gives both halves one direction, so the pair is
/// settled.
#[test]
fn a_settlement_written_from_the_losing_end_alone_is_read() {
    let run = run();
    for file in ["backlinked-a.md", "backlinked-b.md"] {
        let found = against(&run, file);
        assert!(
            found.is_empty(),
            "the inverse half settles the pair on {file}: {found:?}"
        );
    }
}

/// The other end of the conflict is the winner: `direct-b` prevails over
/// `direct-a` and conflicts with it, so the edge that settles the pair joins
/// its two ends.
#[test]
fn a_winner_that_is_the_other_end_settles_the_pair() {
    let run = run();
    for file in ["direct-a.md", "direct-b.md"] {
        let found = against(&run, file);
        assert!(
            found.is_empty(),
            "the other end prevails on {file}: {found:?}"
        );
    }
}

/// A winner at the initial state is not live, so it settles nothing yet.
#[test]
fn a_draft_winner_settles_nothing() {
    let run = run();
    for file in ["drafted-a.md", "drafted-b.md"] {
        let found = against(&run, file);
        assert_eq!(
            found.len(),
            1,
            "a draft winner settles nothing on {file}: {found:?}"
        );
    }
}

/// The succession edge runs the other way: an end of the pair prevails over
/// `reversed-loser`, which links the other end. The loser settles nothing, so
/// a rule that read a succession neighbour at either end of its edge goes
/// quiet here and is wrong.
#[test]
fn a_document_an_end_prevails_over_settles_nothing() {
    let run = run();
    for file in ["reversed-a.md", "reversed-b.md"] {
        let found = against(&run, file);
        assert_eq!(
            found.len(),
            1,
            "a loser settles nothing on {file}: {found:?}"
        );
    }
}

/// An end that declares it prevails over itself is not a winner over the
/// pair, even though it links the other end through the conflict itself.
#[test]
fn an_end_that_prevails_over_itself_settles_nothing() {
    let run = run();
    for file in ["selfish-a.md", "selfish-b.md"] {
        let found = against(&run, file);
        assert_eq!(
            found.len(),
            1,
            "a self-edge settles nothing on {file}: {found:?}"
        );
    }
}

/// A directory under the temporary directory that is removed when this value
/// is dropped, so a case that fails an assertion leaves nothing behind.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A copy of the fixture tree, keyed on the label and on the process, because
/// cargo runs the cases of one file as threads of one process.
fn scratch(label: &str) -> Scratch {
    let root = Scratch(std::env::temp_dir().join(format!(
        "headwater-adjudicated-pair-{label}-{}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&root.0);
    let from = fixtures_dir().join(TREE).join("decisions");
    let to = root.0.join(TREE).join("decisions");
    std::fs::create_dir_all(&to).expect("the scratch tree creates");
    for entry in std::fs::read_dir(&from).expect("the fixture tree reads") {
        let entry = entry.expect("an entry");
        std::fs::copy(entry.path(), to.join(entry.file_name())).expect("the file copies");
    }
    root
}

/// The winner is a third document, so the two ends of the pair do not carry
/// it. A warm cache must not serve the silence it recorded once the winner is
/// gone or no longer current.
#[test]
fn a_warm_cache_serves_no_stale_silence_once_the_winner_is_gone_or_superseded() {
    for (label, edit) in [
        ("deleted", None),
        ("superseded", Some("status: superseded")),
    ] {
        let root = scratch(label);
        let mut cache = Cache::at(&root.0, LOCK, &headwater_check::rules_digest());
        let cold = run_at(&root.0, &mut cache);
        assert!(
            against(&cold, "settled-a.md").is_empty(),
            "{label}: the cold run is quiet"
        );
        cache.write(&root.0).expect("the cache writes");

        let settler = root.0.join(TREE).join("decisions").join("settler.md");
        match edit {
            None => std::fs::remove_file(&settler).expect("the winner deletes"),
            Some(status) => {
                let text = std::fs::read_to_string(&settler).expect("the winner reads");
                std::fs::write(&settler, text.replace("status: current", status))
                    .expect("the winner writes");
            }
        }

        let mut cache = Cache::at(&root.0, LOCK, &headwater_check::rules_digest());
        let warm = run_at(&root.0, &mut cache);
        assert!(
            cache.report().hits > 0,
            "{label}: the second run read the cache"
        );
        for file in ["settled-a.md", "settled-b.md"] {
            let found = against(&warm, file);
            assert_eq!(
                found.len(),
                1,
                "{label}: the pair warns again on {file}: {found:?}"
            );
        }
    }
}
