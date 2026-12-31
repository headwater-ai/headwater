// SPDX-License-Identifier: Apache-2.0
//! A document at the state a succession relation sets, and no document named
//! as its replacement (#2404).
//!
//! The tree under `fixtures/successor-absent/` holds one document for each way
//! the rule is easy to get wrong. The table runs twice. The second run renames
//! every state and every relation, in the taxonomy, in the documents and in
//! the folder that supplies a state, so a rule that held one of those names
//! gives other verdicts there.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Date, Declared, Finding, Outcome, Register, Run, Shape};
use headwater_graph::anchors::{Binding, Resolver, Resolvers};
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const PINNED: &str = "2026-12-27";
const RULE: &str = headwater_check::successor_absent::RULE;
const TREE: &str = "successor-absent";

/// A directory under the temporary directory that is removed when this value
/// is dropped.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Withholds every `remote:` target, in the place of a pinned export.
struct Withheld;

impl Resolver for Withheld {
    fn name(&self) -> &str {
        "fixture-withheld"
    }

    fn resolve(&self, raw: &str) -> Binding {
        match raw.starts_with("remote:") {
            true => Binding::Withheld {
                profile: "public".to_string(),
            },
            false => Binding::Unresolved("is not a remote item".to_string()),
        }
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// Every state and every relation, and the name the second run gives it. An
/// inverse stands before the word it contains.
const RENAMES: [(&str, &str); 20] = [
    ("superseded_by", "ousted_by"),
    ("supersedes", "ousts"),
    ("superseded", "gone"),
    ("folds_in", "takes_up"),
    ("folded_into", "taken_up_by"),
    ("replaces_minute", "ousts_minute"),
    ("overrides", "trumps"),
    ("overridden_by", "trumped_by"),
    ("renews", "extends"),
    ("renewed_by", "extended_by"),
    ("yields_to", "bows_to"),
    ("yielded_from", "bowed_from"),
    ("withdraws", "pulls"),
    ("withdrawn_by", "pulled_by"),
    ("deprecated", "dropped"),
    ("shelved", "parked"),
    ("absorbed", "merged"),
    ("paused", "resting"),
    ("draft", "idea"),
    ("current", "in_force"),
];

fn as_written(text: &str) -> String {
    text.to_string()
}

fn renamed(text: &str) -> String {
    RENAMES
        .iter()
        .fold(text.to_string(), |text, (from, to)| text.replace(from, to))
}

/// Copy the tree under `from` to `to`, with `name` over each path and text.
fn copy(from: &Path, to: &Path, name: fn(&str) -> String) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(name(&entry.file_name().to_string_lossy()));
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target, name),
            false => {
                let text = std::fs::read_to_string(entry.path()).expect("the fixture reads");
                std::fs::write(&target, name(&text)).expect("the fixture writes");
            }
        }
    }
}

/// One run of the tree under one naming.
fn run(label: &str, name: fn(&str) -> String) -> Run {
    let scratch = Scratch(std::env::temp_dir().join(format!(
        "headwater-check-successor-absent-{}-{label}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&scratch.0);
    copy(&fixtures().join(TREE), &scratch.0.join(TREE), name);
    std::fs::write(
        scratch
            .0
            .join(TREE)
            .join(name(&format!("{OUTSIDE_NULL}.md"))),
        name(OUTSIDE_NULL_TEXT),
    )
    .expect("the document writes");
    let source = std::fs::read_to_string(fixtures().join("successor-absent.taxonomy.yml"))
        .expect("the fixture taxonomy");
    let root = headwater_yaml::load(&name(&source))
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let corpus = Corpus::new(scratch.0.clone(), TREE);
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let declarations = Declarations::read(&root).expect("the declarations read");
    let register = Register::read(&root).expect("the register reads");
    let shape = Shape::read(&root).expect("the shape reads");
    let taken = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let resolvers = Resolvers::over(&corpus)
        .with(Box::new(Withheld))
        .expect("the resolver name is free");
    let graph = Graph::build(&taken, &declarations, &resolvers, &corpus, &config);
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: "sha256:successor-absent-fixture",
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
            source: "engine/crates/check/fixtures/successor-absent.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    )
}

/// The inverse written outside the block with no value. It is written here and
/// not in the tree, because the editions ledger reads the tree, and there
/// `relation.key.outside_block` reports this key as an error with no patch.
const OUTSIDE_NULL: &str = "rulings/outside-null";
const OUTSIDE_NULL_TEXT: &str = "---\nid: NOTE-FIX-outside-null\nstatus: superseded\nsummary: a key with no value\nsuperseded_by:\n---\n\n# A key with no value\n";

/// What the rule decided over one document.
#[derive(Debug, PartialEq)]
enum Verdict {
    /// The rule makes no instance over the kind.
    None,
    Passed,
    /// Skipped, with this text in the reason.
    Skipped(&'static str),
    /// One finding, at this line.
    Found(usize),
}

use Verdict::{Found, Passed, Skipped};

/// Every document of the tree, and its verdict.
const TABLE: &[(&str, Verdict)] = &[
    ("rulings/orphan", Found(3)),
    // One half is enough, whichever document wrote it.
    ("rulings/old-half", Passed),
    ("rulings/next", Passed),
    ("rulings/new-half", Passed),
    ("rulings/successor", Passed),
    // A draft is named as the replacement, and is not in force.
    ("rulings/draft-named", Passed),
    ("rulings/draft-successor", Passed),
    // Another rule owns each of these.
    ("rulings/dead", Skipped("does not resolve")),
    ("rulings/blank", Skipped("does not resolve")),
    ("rulings/mapping", Skipped("does not resolve")),
    ("rulings/remote", Skipped("withheld")),
    ("rulings/itself", Skipped("this document")),
    ("rulings/outside", Skipped("relation.key.outside_block")),
    // Each of these names nothing.
    (OUTSIDE_NULL, Found(3)),
    ("rulings/facet-key", Found(3)),
    ("rulings/null", Found(3)),
    ("rulings/empty", Found(3)),
    // An edge that does not put another document in this one's place.
    ("rulings/overridden", Found(3)),
    ("rulings/renewed", Found(3)),
    ("rulings/yielding", Found(3)),
    ("rulings/only-replaces", Found(3)),
    // An edge that does, of another family and with another state.
    ("rulings/withdrawn-by", Passed),
    // A state that no succession relation puts a replaced document at.
    ("rulings/deprecated", Passed),
    ("rulings/shelved", Passed),
    ("rulings/absorbed", Passed),
    ("rulings/renewed-state", Passed),
    ("rulings/no-state", Passed),
    ("rulings/unknown-state", Passed),
    ("rulings/no-identifier", Found(2)),
    ("rulings/blank-identifier", Found(3)),
    ("standing/child", Found(3)),
    ("charters/two-relations", Found(3)),
    ("minutes/no-inverse", Found(3)),
    (
        "briefs/not-admitted",
        Skipped("lifecycle.state.not_admitted"),
    ),
    ("memos/memo", Verdict::None),
    // The folder supplies the state, so the finding stands at line 1.
    ("filed/superseded/by-folder", Found(1)),
];

fn findings<'r>(run: &'r Run, path: &str) -> Vec<&'r Finding> {
    run.findings
        .iter()
        .filter(|finding| finding.rule == RULE && finding.path == path)
        .collect()
}

#[test]
fn each_document_gets_the_verdict_of_the_table_under_both_namings() {
    let on_disk = count(&fixtures().join(TREE));
    assert_eq!(on_disk + 1, TABLE.len(), "the table names every document");
    for (label, name) in [
        ("as-written", as_written as fn(&str) -> String),
        ("renamed", renamed),
    ] {
        let run = run(label, name);
        for (stem, expected) in TABLE {
            let path = format!("{TREE}/{}.md", name(stem));
            let outcomes: Vec<&Outcome> = run
                .instances
                .iter()
                .filter(|instance| instance.rule == RULE)
                .filter(|instance| {
                    instance.reads.first().map(|input| input.path.as_str()) == Some(path.as_str())
                })
                .map(|instance| &instance.outcome)
                .collect();
            let found = findings(&run, &path);
            match expected {
                Verdict::None => assert!(outcomes.is_empty(), "{label} {stem}: {outcomes:?}"),
                Passed => assert!(
                    matches!(outcomes[..], [Outcome::Passed]),
                    "{label} {stem}: {outcomes:?}"
                ),
                Skipped(reason) => assert!(
                    matches!(outcomes[..], [Outcome::Skipped(why)] if why.contains(reason)),
                    "{label} {stem}: {outcomes:?}"
                ),
                Found(line) => {
                    assert_eq!(found.len(), 1, "{label} {stem}: {outcomes:?}");
                    assert_eq!(found[0].line, *line, "{label} {stem}: {:?}", found[0]);
                    assert_eq!(found[0].column, 1, "{label} {stem}: {:?}", found[0]);
                    assert_eq!(found[0].severity, headwater_check::Severity::Warn);
                    assert!(found[0].patch.is_none(), "{label} {stem}");
                }
            }
            if !matches!(expected, Found(_)) {
                assert!(found.is_empty(), "{label} {stem}: {found:?}");
            }
        }
    }
}

fn count(at: &Path) -> usize {
    std::fs::read_dir(at)
        .expect("the directory reads")
        .map(|entry| entry.expect("the entry reads").path())
        .map(|path| match path.is_dir() {
            true => count(&path),
            false => 1,
        })
        .sum()
}

/// The rule that a skip names does report the document, so a skip never hides
/// a defect that nothing else reports.
#[test]
fn each_skip_names_a_rule_that_reports_the_document() {
    let run = run("owners", as_written);
    for (stem, owner) in [
        ("rulings/dead", headwater_check::target::RULE),
        ("rulings/blank", headwater_check::target::RULE),
        ("rulings/mapping", headwater_check::declaration::RULE),
        ("rulings/itself", headwater_check::self_target::RULE),
        ("rulings/outside", headwater_check::outside_block::RULE),
        (
            "briefs/not-admitted",
            headwater_check::lifecycle_state::RULE,
        ),
    ] {
        let path = format!("{TREE}/{stem}.md");
        assert!(
            run.findings
                .iter()
                .any(|finding| finding.rule == owner && finding.path == path),
            "{owner} does not report {stem}"
        );
    }
}

/// The words, for each shape a taxonomy gives them.
#[test]
fn the_message_and_the_remedy_take_every_name_from_the_declarations() {
    let run = run("words", as_written);
    let none = ". If no document replaced it, record that in the body: `<!-- headwater \
                allow=lifecycle.successor.absent scope=file until=<date> \
                reason=accepted_deviation note=<why> -->`";
    let elsewhere =
        ". Where the state `superseded` is not committed yet, `shelved` can stand in its place";
    for (stem, message, remedy) in [
        (
            "rulings/orphan",
            "`NOTE-FIX-orphan` stands at `superseded`, the state that `supersedes` sets on the \
             document it replaces, and no document is named as its replacement"
                .to_string(),
            format!(
                "write `superseded_by: <identifier>` under `relations:` in \
                 successor-absent/rulings/orphan.md, with the identifier of the document that \
                 replaced it{none}{elsewhere}"
            ),
        ),
        (
            "rulings/no-identifier",
            "`successor-absent/rulings/no-identifier.md` stands at `superseded`, the state that \
             `supersedes` sets on the document it replaces, and no document is named as its \
             replacement"
                .to_string(),
            format!(
                "write `superseded_by: <identifier>` under `relations:` in \
                 successor-absent/rulings/no-identifier.md, with the identifier of the document \
                 that replaced it{none}{elsewhere}"
            ),
        ),
        (
            "rulings/blank-identifier",
            "`successor-absent/rulings/blank-identifier.md` stands at `superseded`, the state \
             that `supersedes` sets on the document it replaces, and no document is named as its \
             replacement"
                .to_string(),
            format!(
                "write `superseded_by: <identifier>` under `relations:` in \
                 successor-absent/rulings/blank-identifier.md, with the identifier of the \
                 document that replaced it{none}{elsewhere}"
            ),
        ),
        (
            "charters/two-relations",
            "`NOTE-FIX-two-relations` stands at `superseded`, the state that `supersedes` or \
             `folds_in` or `replaces_minute` sets on the document it replaces, and no document is named as its \
             replacement"
                .to_string(),
            format!(
                "write `superseded_by: <identifier>` or `folded_into: <identifier>` under \
                 `relations:` in successor-absent/charters/two-relations.md, with the identifier \
                 of the document that replaced it, or write `replaces_minute: \
                 NOTE-FIX-two-relations` under `relations:` in the document that replaced \
                 it{none}{elsewhere}"
            ),
        ),
        (
            "minutes/no-inverse",
            "`NOTE-FIX-no-inverse` stands at `superseded`, the state that `replaces_minute` sets \
             on the document it replaces, and no document is named as its replacement"
                .to_string(),
            format!(
                "write `replaces_minute: NOTE-FIX-no-inverse` under `relations:` in the document \
                 that replaced it{none}"
            ),
        ),
    ] {
        let found = findings(&run, &format!("{TREE}/{stem}.md"));
        assert_eq!(found.len(), 1, "{stem}");
        assert_eq!(found[0].message, message, "{stem}");
        assert_eq!(found[0].remediation, remedy, "{stem}");
    }
}

/// A null `id` is no name, and a path is no identifier to write in the
/// successor (#2910).
#[test]
fn a_document_with_a_null_id_is_named_by_its_path_and_asked_for_its_id() {
    fn bare(text: &str) -> String {
        text.replace("id: NOTE-FIX-no-inverse", "id:")
    }
    fn tilde(text: &str) -> String {
        text.replace("id: NOTE-FIX-no-inverse", "id: ~")
    }
    fn empty(text: &str) -> String {
        text.replace("id: NOTE-FIX-no-inverse", "id: \"\"")
    }
    for (label, name) in [
        ("null-bare", bare as fn(&str) -> String),
        ("null-tilde", tilde),
        ("null-empty", empty),
    ] {
        let run = run(label, name);
        let path = "successor-absent/minutes/no-inverse.md";
        let found = findings(&run, path);
        assert_eq!(found.len(), 1, "{label}: {found:?}");
        assert!(
            found[0]
                .message
                .starts_with(&format!("`{path}` stands at `superseded`")),
            "{label}: {}",
            found[0].message
        );
        assert!(
            found[0].remediation.starts_with(&format!(
                "give {path} its `id` and write `replaces_minute: <identifier>` under \
                 `relations:` in the document that replaced it"
            )),
            "{label}: {}",
            found[0].remediation
        );
    }
}
