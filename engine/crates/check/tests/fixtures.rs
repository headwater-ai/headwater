// SPDX-License-Identifier: Apache-2.0
//! The check fixture tree, and this repository's own run.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#testing-a-check-without-a-failing-fixture-does-not-ship)
//! sets the floor: "every check ships with at least one fixture that it fails
//! and one that it passes." The tree under `fixtures/check/` carries both for
//! each rule, and `check.report` records every instance and every finding it
//! produces.
//!
//! One test here runs over another crate's tree. `crates/graph/fixtures/graph/`
//! is where the five defects of a `relations:` block were first detected, one
//! per member, and it is the corpus that proved detection was real while
//! nothing routed it. Running the check layer over that same tree is what says
//! the route exists, on the corpus the claim was made about.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-check --test main fixtures::
//!
//! Read the diff before committing it. A blessed fixture is the change.
//!
//! This file is what HW-VER-0001 names as its proof. The `comment-scan`
//! resolver binds the verification's `cited_in` edge from any comment in this
//! file that cites the identifier. This sentence is one such comment, and the
//! doc comment of the decisive test below is another, so either one alone
//! binds the edge. That test removes every citation to show the edge unbinds.

use headwater_census::census;
use headwater_census::census::Census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::paint::ColorMode;
use headwater_check::scope::{over_documents, over_edges, Digests};
use headwater_check::{
    coverage, declaration, duplicate, endpoint, facet_required, facet_value, identity, language,
    participation, placement, reciprocity, retired, sections, source_form, target, voice, Cache,
    Context, Date, Declared, Detail, DocumentCheck, DocumentView, EdgeCheck, EdgeView, Grain,
    Outcome, Register, Run, Shape,
};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_yaml::Mapping;
use std::path::{Path, PathBuf};

/// The date every recorded report is evaluated at.
///
/// A recorded report is a function of its inputs, and
/// [the check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
/// makes the clock one of them: "same corpus, same lock, same injected clock,
/// byte-identical output". A test that read today's date would record a file
/// that a windowed rule rewrites as the calendar moves, which is a fixture
/// nobody reads.
const PINNED: &str = "2026-08-12";

fn pinned() -> Context {
    Context::at(Date::parse(PINNED).expect("the pinned date"))
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root")
}

fn compare(recorded: &Path, actual: &str) {
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::write(recorded, actual).expect("cannot write the expectation");
        return;
    }
    let expected = std::fs::read_to_string(recorded).unwrap_or_else(|e| {
        panic!(
            "{}: {e}. Run with HEADWATER_BLESS=1 to record it.",
            recorded.display()
        )
    });
    assert_eq!(
        expected,
        actual,
        "\nthe run no longer matches {}",
        recorded.display()
    );
}

/// One run over one corpus: the whole pipeline, in the order [the engine architecture](../../../../docs/spec/engine-architecture.md) draws it.
fn run_over(corpus: &Corpus, root: &Mapping, lock: &str, source: &str, cache: &mut Cache) -> Run {
    run_at(corpus, root, lock, source, &pinned(), cache, None)
}

/// Where the fixture tree's taxonomy lives, as a reader would open it.
///
/// A run of the verb passes `.headwater/taxonomy.lock`, which [the engine architecture](../../../../docs/spec/engine-architecture.md) fixes.
/// This tree has no lock, and the source stands in for one exactly as its
/// digest stands in for a lock digest.
const FIXTURE_SOURCE: &str = "engine/crates/check/fixtures/check.taxonomy.yml";

fn run_at(
    corpus: &Corpus,
    root: &Mapping,
    lock: &str,
    source: &str,
    ctx: &Context,
    cache: &mut Cache,
    adoption: Option<&Mapping>,
) -> Run {
    run_scanning(
        corpus,
        root,
        lock,
        source,
        ctx,
        cache,
        adoption,
        &corpus.base,
    )
}

/// [`run_at`], with the tree that `comment-scan` reads named apart from the
/// corpus. A run of the verb reads both from one root, and so does every
/// caller here except the one that has to show a removed citation unbinding.
#[allow(clippy::too_many_arguments)]
fn run_scanning(
    corpus: &Corpus,
    root: &Mapping,
    lock: &str,
    source: &str,
    ctx: &Context,
    cache: &mut Cache,
    adoption: Option<&Mapping>,
    scan_base: &Path,
) -> Run {
    let taxonomy = Taxonomy::read(root).expect("the taxonomy reads");
    let declarations = Declarations::read(root).expect("the declarations read");
    let register = Register::read(root).expect("the register reads");
    let shape = Shape::read(root).expect("the shape reads");
    let taken = census::take(corpus, &taxonomy);
    let config = Config::default();
    let resolvers = resolvers(corpus, &declarations, scan_base);
    let graph = Graph::build(&taken, &declarations, &resolvers, corpus, &config);
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock,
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
            adoption,
            source,
        },
        &headwater_check::claim::Claims::at(&corpus.base),
        ctx,
        cache,
    )
}

/// The resolver set a run of the verb builds, and not the corpus set alone.
///
/// `Resolvers::over` builds `source-tree`; `headwater_check::anchors` owns
/// `check-rule`, and `main.rs` is where a run puts the two together. A fixture
/// that took `over` alone would report every `check_rule` target in this
/// repository as resolving to nothing, which is the state before that resolver
/// existed rather than the state a user sees. See the module comment of
/// `headwater_check::anchors` and #411.
///
/// `comment-scan` joins on the condition `main.rs` sets: a declared anchor kind
/// names it and carries a pattern. It reads files and the claim store under
/// `scan_base`, which a run of the verb sets to the repository root. Leaving
/// it out records every `test_site` edge of this repository as having no
/// resolver, which is #411 again for a third resolver (#1097).
fn resolvers(corpus: &Corpus, declarations: &Declarations, scan_base: &Path) -> Resolvers {
    let resolvers = Resolvers::over(corpus)
        .with(Box::new(headwater_check::anchors::Rules::shipped()))
        .expect("the check-rule resolver is the only one of its name");
    match declarations
        .anchors
        .iter()
        .find(|anchor| anchor.resolver == "comment-scan")
        .and_then(|anchor| anchor.pattern.clone())
    {
        Some(pattern) => resolvers
            .with(Box::new(headwater_graph::anchors::CommentScan::new(
                scan_base,
                pattern,
                headwater_graph::anchors::CommentScan::claimed(scan_base),
            )))
            .expect("the comment-scan resolver is the only one of its name"),
        None => resolvers,
    }
}

fn fixture_run() -> Run {
    let corpus = Corpus::new(fixtures_dir(), "check");
    let root = load_map(&fixtures_dir().join("check.taxonomy.yml"));
    run_over(
        &corpus,
        &root,
        &fixture_lock(),
        FIXTURE_SOURCE,
        &mut Cache::disabled(),
    )
}

/// The fixture tree has no lock, so the digest of its taxonomy source stands
/// in for one. It is the same fact a lock digest is: the bytes every result in
/// this tree rests on.
fn fixture_lock() -> String {
    let source = std::fs::read_to_string(fixtures_dir().join("check.taxonomy.yml"))
        .expect("the fixture taxonomy");
    headwater_hash::hex(source.as_bytes())
}

/// The fixture tree as Phase A leaves it, which is what a scoped view is built
/// from.
fn fixture_census() -> Census {
    let corpus = Corpus::new(fixtures_dir(), "check");
    let root = load_map(&fixtures_dir().join("check.taxonomy.yml"));
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    census::take(&corpus, &taxonomy)
}

/// The fixture tree's graph, built from that census exactly as a run builds it.
fn fixture_graph() -> Graph {
    let corpus = Corpus::new(fixtures_dir(), "check");
    let root = load_map(&fixtures_dir().join("check.taxonomy.yml"));
    let declarations = Declarations::read(&root).expect("the declarations read");
    Graph::build(
        &fixture_census(),
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &Config::default(),
    )
}

fn corpus_run() -> Run {
    cached_corpus_run(&mut Cache::disabled())
}

fn cached_corpus_run(cache: &mut Cache) -> Run {
    let root = repository_root();
    let resolved = repository(&root);
    let lock = headwater_lock::at(&root).expect("the committed lock");
    // The committed payload, because a run of the verb reads it and a recorded
    // report of a run that ignored it would record a corpus nobody checks.
    run_at(
        &corpus_of(&root, &resolved),
        &resolved.resolution.taxonomy,
        &lock.digest,
        headwater_lock::LOCK,
        &pinned(),
        cache,
        lock.adoption.as_ref(),
    )
}

/// One taxonomy source, loaded. The fixture taxonomy is written whole, and a
/// source with no overlays over it is a resolved taxonomy already.
fn load_map(path: &Path) -> Mapping {
    let source =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    headwater_yaml::load(&source)
        .unwrap_or_else(|errors| panic!("{}: {:?}", path.display(), errors))
        .value
        .as_map()
        .unwrap_or_else(|| panic!("{} is not a mapping", path.display()))
        .clone()
}

/// This repository, resolved. `headwater-resolve` replaced the stand-in that
/// `headwater-census` used to carry, and the recorded totals did not move when
/// it did.
fn repository(root: &Path) -> headwater_resolve::Repository {
    headwater_resolve::repository(root)
        .unwrap_or_else(|errors| panic!("{}", headwater_resolve::render_errors(&errors)))
}

fn corpus_of(root: &Path, resolved: &headwater_resolve::Repository) -> Corpus {
    Corpus::declared(
        root,
        &resolved.consumer.corpus_roots,
        &resolved.consumer.exclusions,
    )
}

/// The precedence [the assurance model](../../../../docs/spec/assurance-model.md) fixes, over one tree that exercises both mechanisms.
///
/// [The assurance model](../../../../docs/spec/assurance-model.md) orders waiver, then migration-pending, then suppression, "so the
/// three inventories partition the escaped findings, and no finding is counted
/// three times". The fixture tree carries a directive that hides a real
/// finding. This declares a task over the same `(document, rule)` pair and
/// asserts the finding moved buckets rather than appearing in both.
///
/// The pair is read off the run rather than written here, so the test follows
/// the fixture tree when its prose changes instead of pinning a line number.
#[test]
fn a_payload_takes_precedence_over_a_directive_and_the_two_inventories_partition() {
    let bare = fixture_run();
    let hidden = bare.suppressions.hidden();
    assert!(hidden > 0, "the fixture tree suppresses something");
    let applied = bare
        .suppressions
        .suppressions
        .iter()
        .find(|suppression| !suppression.hid.is_empty())
        .expect("an applied directive");
    let (path, rule) = (applied.path.clone(), applied.rule.clone());

    let payload = headwater_yaml::load(&format!(
        "\
tasks:
  - id: AD-1
    statement: the directive and the task name one pair
    owner: the fixture tree
    until: 2027-01-01
    pairs:
      - {{path: {path}, rule: {rule}}}
"
    ))
    .expect("the payload loads");
    let payload = payload.value.as_map().expect("a mapping").clone();

    let corpus = Corpus::new(fixtures_dir(), "check");
    let root = load_map(&fixtures_dir().join("check.taxonomy.yml"));
    let laden = run_at(
        &corpus,
        &root,
        &fixture_lock(),
        FIXTURE_SOURCE,
        &pinned(),
        &mut Cache::disabled(),
        Some(&payload),
    );

    // The payload holds it, so the directive never sees it.
    assert_eq!(laden.adoption.open(), 1, "the task holds the pair");
    assert_eq!(
        laden.suppressions.hidden(),
        hidden - 1,
        "the directive hid one fewer finding, so nothing is in both inventories"
    );

    // And it is out of the findings list, which is what "never blocking" means.
    assert!(
        !laden
            .findings
            .iter()
            .any(|finding| finding.path == path && finding.rule == rule),
        "a pending finding is not reported as a finding"
    );
    assert_eq!(laden.adoption.pending.len(), 1);

    // The report says both numbers, and no code adds them together.
    let report = laden.render(headwater_check::Detail::Findings, ColorMode::Plain);
    assert!(
        report.contains("1 migration-pending"),
        "the precedence line names the payload:\n{report}"
    );
}

/// A pending finding does not fail a `--strict` run.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): migration-pending findings are "counted, visible in coverage, never
/// blocking". `has_errors` is what `--strict` reads, so this is the property
/// stated in the coordinate the flag uses.
#[test]
fn a_pending_finding_never_blocks() {
    let corpus = Corpus::new(fixtures_dir(), "check");
    let root = load_map(&fixtures_dir().join("check.taxonomy.yml"));
    let bare = fixture_run();
    let mut errors: Vec<(String, String)> = bare
        .findings
        .iter()
        .filter(|finding| finding.severity == headwater_check::Severity::Error)
        .map(|finding| (finding.path.clone(), finding.rule.to_string()))
        .collect();
    errors.sort();
    errors.dedup();
    assert!(
        bare.has_errors(),
        "the fixture tree carries an error finding"
    );

    // A pair is a `(document, rule)` cell, so it holds every finding of that
    // rule on that document rather than the one that prompted it. That is the
    // grain distribution and federation (docs/spec/distribution-and-federation.md) fixes, and the expected count follows from it rather than
    // from the number of pairs written below.
    let expected = bare
        .findings
        .iter()
        .filter(|finding| {
            errors
                .iter()
                .any(|(path, rule)| *path == finding.path && *rule == finding.rule)
        })
        .count();

    let mut pairs = String::new();
    for (path, rule) in &errors {
        use std::fmt::Write;
        let _ = writeln!(pairs, "      - {{path: {path}, rule: {rule}}}");
    }
    let payload = headwater_yaml::load(&format!(
        "\
tasks:
  - id: AD-1
    statement: every error this tree raises, declared as debt
    owner: the fixture tree
    until: 2027-01-01
    pairs:
{pairs}"
    ))
    .expect("the payload loads");
    let payload = payload.value.as_map().expect("a mapping").clone();

    let laden = run_at(
        &corpus,
        &root,
        &fixture_lock(),
        FIXTURE_SOURCE,
        &pinned(),
        &mut Cache::disabled(),
        Some(&payload),
    );
    assert!(
        !laden.has_errors(),
        "declared debt failed a strict run, which distribution and federation says it never does"
    );
    // The two numbers, and they are different numbers. A pair is what an
    // adopter closes; a finding is what a reader would have seen. The cell
    // absorbs the second finding of one rule on one document, which is the
    // property the module doc states and the reason the report prints both.
    assert_eq!(
        laden.adoption.open(),
        errors.len(),
        "one pair per declared cell"
    );
    assert_eq!(
        laden.adoption.held(),
        expected,
        "every finding in those cells"
    );
    assert!(
        expected > errors.len(),
        "this tree has a document with two findings of one rule, which is what \
         makes the two assertions above a statement about the grain"
    );
}

#[test]
fn the_fixture_tree_runs_to_the_recorded_report() {
    compare(
        &fixtures_dir().join("check.report"),
        &fixture_run().render(Detail::EveryInstance, ColorMode::Plain),
    );
}

/// The two lexical rules read the facet in the `scent` role, and no other.
///
/// A stable corpus count is no evidence that a widened population runs, because
/// this repository's own summaries are already clean. So the evidence is a
/// document whose body holds nothing and whose front matter holds one defect of
/// each kind. `21-summary-facet-prose.md` carries the same three defects twice:
/// once in `summary`, which is the facet in the `scent` role, and once in
/// `title`, which is in no role this rule reads.
///
/// It also holds the `--fix` outcome. No patch shape reaches a mapping, which
/// [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)
/// records, so a front-matter finding carries remediation prose and nothing
/// else. A finding here that offered a patch would offer one over a body span.
#[test]
fn a_lexical_rule_reads_the_facet_in_the_scent_role_and_no_other() {
    const PATH: &str = "check/spec/21-summary-facet-prose.md";
    // `title:` is line 6 of the fixture and `summary:` is line 7. Both are read
    // from the source rather than assumed, so an edit to the front matter above
    // them moves the expectation with the file.
    let source = std::fs::read_to_string(fixtures_dir().join(PATH)).expect("the fixture");
    let line_of = |key: &str| {
        source
            .lines()
            .position(|line| line.starts_with(key))
            .expect("the facet")
            + 1
    };
    let (title, summary) = (line_of("title:"), line_of("summary:"));

    let run = fixture_run();
    let mine: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.path == PATH)
        .collect();

    let controlled: Vec<&&headwater_check::Finding> = mine
        .iter()
        .filter(|finding| finding.rule == language::RULE)
        .collect();
    assert_eq!(controlled.len(), 2, "{mine:#?}");
    assert!(
        controlled
            .iter()
            .any(|finding| finding.message.contains("doesn't")),
        "{controlled:#?}"
    );
    assert!(
        controlled
            .iter()
            .any(|finding| finding.message.contains("organisation")),
        "{controlled:#?}"
    );

    let retired: Vec<&&headwater_check::Finding> = mine
        .iter()
        .filter(|finding| finding.rule == retired::RULE)
        .collect();
    assert_eq!(retired.len(), 1, "{mine:#?}");
    assert!(
        retired[0].message.contains("reference system"),
        "{retired:#?}"
    );

    for finding in &mine {
        assert_eq!(
            finding.severity,
            headwater_check::Severity::Error,
            "{finding:#?}"
        );
        assert_eq!(finding.line, summary, "{finding:#?}");
        assert_ne!(
            finding.line, title,
            "a label in the `name` role is not prose"
        );
        assert!(finding.patch.is_none(), "{finding:#?}");
        assert!(finding.message.contains("summary"), "{finding:#?}");
    }
}

/// The sibling case for `voice.forbidden_construction`, which #774 brought
/// into line with the lexical rules above. A `future_intent` construction
/// planted in the `summary` facet alone produced zero `voice.*` findings
/// before this fix, silently missing the facet.
#[test]
fn the_voice_rule_reads_the_facet_in_the_scent_role_and_the_body_and_not_the_title() {
    const PATH: &str = "check/spec/22-voice-facet-prose.md";
    const PHRASE: &str = "The reference will be rewritten once the lock format settles.";
    // Every line is read from the source rather than assumed, so an edit to
    // the fixture moves the expectation with the file.
    let source = std::fs::read_to_string(fixtures_dir().join(PATH)).expect("the fixture");
    let line_of = |key: &str| {
        source
            .lines()
            .position(|line| line.starts_with(key))
            .expect("the facet")
            + 1
    };
    let title = line_of("title:");
    let summary = line_of("summary:");
    let body = source
        .lines()
        .position(|line| line == PHRASE)
        .expect("the body sentence")
        + 1;
    assert_ne!(
        summary, body,
        "the facet and the body must be different lines"
    );

    let run = fixture_run();
    let mine: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.path == PATH && finding.rule == voice::RULE)
        .collect();
    assert_eq!(mine.len(), 2, "{mine:#?}");

    for finding in &mine {
        assert_eq!(
            finding.severity,
            headwater_check::Severity::Warn,
            "{finding:#?}"
        );
        assert!(finding.patch.is_none(), "{finding:#?}");
        assert_ne!(
            finding.line, title,
            "a label in the `name` role is not prose: {finding:#?}"
        );
    }

    let from_facet: Vec<&&headwater_check::Finding> = mine
        .iter()
        .filter(|finding| finding.message.contains("facet"))
        .collect();
    assert_eq!(from_facet.len(), 1, "{mine:#?}");
    assert_eq!(from_facet[0].line, summary, "{from_facet:#?}");
    assert!(
        from_facet[0].message.contains("the `summary` facet"),
        "{from_facet:#?}"
    );

    let from_body: Vec<&&headwater_check::Finding> = mine
        .iter()
        .filter(|finding| !finding.message.contains("facet"))
        .collect();
    assert_eq!(from_body.len(), 1, "{mine:#?}");
    assert_eq!(from_body[0].line, body, "{from_body:#?}");
}

/// The ruling of #606 that no voice regime names the sections it reads, held
/// through the whole run rather than through the pattern alone. A
/// `change_narration` sentence under `## Context` reports, on its own line,
/// like a sentence under any other heading. A section scope added anywhere
/// between the parse and `Voice::evaluate` fails this case, and that change
/// has to meet the price that `engine/crates/check/src/voice.rs` records.
#[test]
fn the_voice_rule_reads_a_context_section_like_any_other() {
    const PATH: &str = "check/spec/24-voice-context-section.md";
    const SENTENCE: &str = "There was no declaration, no authored form, and no owner.";
    let source = std::fs::read_to_string(fixtures_dir().join(PATH)).expect("the fixture");
    let lines: Vec<&str> = source.lines().collect();
    let line = lines
        .iter()
        .position(|line| *line == SENTENCE)
        .expect("the sentence")
        + 1;
    assert_eq!(
        lines[..line - 1]
            .iter()
            .rev()
            .find(|l| l.starts_with('#'))
            .copied(),
        Some("## Context"),
        "the sentence must stand under `## Context`"
    );

    let run = fixture_run();
    let mine: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.path == PATH && finding.rule == voice::RULE)
        .collect();
    assert_eq!(mine.len(), 1, "{mine:#?}");
    assert_eq!(mine[0].line, line, "{mine:#?}");
    assert!(mine[0].message.contains("change_narration"), "{mine:#?}");
    assert!(mine[0].message.contains("`there was no`"), "{mine:#?}");
}

/// The category of #2632 through the whole run: a passive whose sentence
/// names the agent is one advisory finding, and the remedy is in the finding.
/// A passive with no agent, `by` before a method, a quotation and a code span
/// each report nothing. The page also writes one such passive under a
/// directive, which `a_directive_hides_an_agent_passive_and_the_instance_keeps_it`
/// reads.
#[test]
fn a_passive_that_names_its_agent_is_one_advisory_finding() {
    const PATH: &str = "check/spec/25-agent-passive.md";
    let source = std::fs::read_to_string(fixtures_dir().join(PATH)).expect("the fixture");
    let line_of = |sentence: &str| {
        source
            .lines()
            .position(|line| line == sentence)
            .unwrap_or_else(|| panic!("the fixture writes `{sentence}`"))
            + 1
    };
    let reported = line_of("The file is read by the engine.");
    for silent in [
        "A target that matches no path is refused.",
        "The claim is refuted by counterexample.",
        "The rule is met by changing syntax.",
        "The note says \"the file is read by the engine\" and stops.",
        "The note shows `is read by the engine` as code.",
    ] {
        line_of(silent);
    }

    let run = fixture_run();
    let mine: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.path == PATH && finding.rule == voice::RULE)
        .collect();
    assert_eq!(mine.len(), 1, "{mine:#?}");
    let finding = mine[0];
    assert_eq!(finding.line, reported, "{finding:#?}");
    assert_eq!(
        finding.message,
        "`declarative` forbids agent_passive, and this sentence writes `is read by`"
    );
    assert_eq!(finding.severity, headwater_check::Severity::Warn);
    assert!(
        finding.patch.is_none(),
        "a rewrite has no patch: {finding:#?}"
    );
    assert!(
        finding.remediation.contains("the subject") && finding.remediation.contains("active voice"),
        "the finding names the rewrite: {finding:#?}"
    );
}

/// A `headwater allow=voice.forbidden_construction` directive hides a finding
/// of the fourth category like any other voice finding, and the instance still
/// holds it. The page writes two such passives and allows the second.
#[test]
fn a_directive_hides_an_agent_passive_and_the_instance_keeps_it() {
    const PATH: &str = "check/spec/25-agent-passive.md";
    let run = fixture_run();
    let instance = run
        .instances
        .iter()
        .find(|instance| instance.rule == voice::RULE && instance.at() == PATH)
        .expect("the voice instance over the fixture");
    let Outcome::Failed(held) = &instance.outcome else {
        panic!("{:?}", instance.outcome);
    };
    let written: Vec<&str> = held.iter().map(|f| f.message.as_str()).collect();
    assert_eq!(
        written,
        [
            "`declarative` forbids agent_passive, and this sentence writes `is read by`",
            "`declarative` forbids agent_passive, and this sentence writes `is written by`",
        ]
    );
    assert!(
        !run.findings
            .iter()
            .any(|finding| finding.path == PATH && finding.message.contains("`is written by`")),
        "the allowed passive reached the report"
    );
    assert!(
        run.suppressions
            .by_shelf()
            .iter()
            .any(|(shelf, count)| *shelf == "spec_series" && *count == 3),
        "the directive counts as one more hidden finding: {:?}",
        run.suppressions.by_shelf()
    );
}

/// A document whose kind binds a voice regime, with no body sentence and no
/// `scent`-role facet carrying one, skips with a written reason rather than
/// silently claiming a hold it never checked. #774: the empty population was
/// reachable before this fix too, and fell through to `Outcome::failed(vec![])`,
/// which reports the same as a genuine hold.
#[test]
fn the_voice_rule_skips_a_document_with_nothing_to_read_rather_than_passing_it() {
    const PATH: &str = "check/spec/23-voice-empty-population.md";
    let run = fixture_run();
    let mine: Vec<&headwater_check::Instance> = run
        .instances
        .iter()
        .filter(|instance| {
            instance.rule == voice::RULE && instance.reads.iter().any(|input| input.path == PATH)
        })
        .collect();
    assert_eq!(mine.len(), 1, "{mine:#?}");
    match &mine[0].outcome {
        headwater_check::Outcome::Skipped(reason) => {
            assert!(
                !reason.is_empty(),
                "a skip carries a written reason, not an empty one"
            );
        }
        other => panic!("expected a skip with a reason, got {other:#?}"),
    }
    assert!(
        !run.findings
            .iter()
            .any(|finding| finding.path == PATH && finding.rule == voice::RULE),
        "a skip carries no finding"
    );
}

/// This repository, checked by the taxonomy that types it.
///
/// Nothing here is recorded. The totals used to be, in `fixtures/corpus.checks`,
/// and that file opened with a count over the whole corpus, so any two branches
/// that changed the corpus both rewrote its first line and conflicted on it
/// (#1251). A count that a document edit legitimately moves is left to the run
/// itself, and CI publishes it in the step summary. The per-rule regression
/// record is `fixtures/check.report`, over the pinned fixture tree, and the
/// properties that no corpus edit may change are asserted below.
///
/// The case that would reopen a recorded total: an engine regression that
/// `check.report` missed and a diff of the corpus totals would have caught.
#[test]
fn this_repository_holds_the_properties_no_corpus_edit_may_change() {
    let run = corpus_run();
    assert!(
        run.coverage.classified() > 30,
        "only {} classified documents, which is fewer than this repository has",
        run.coverage.classified()
    );

    // This repository holds no blocking defect, which is the property the
    // recorded finding list used to carry. It survives a prose edit, and the
    // finding list did not.
    let errors: Vec<&str> = run
        .findings
        .iter()
        .filter(|finding| finding.severity == headwater_check::Severity::Error)
        .map(|finding| finding.rule)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");

    // A check that never fires on any input is indistinguishable from one
    // that does not work, and the fixture tree proves that per rule against a
    // constructed document. `language::RULE` also runs against real prose,
    // which is what Q5's instrument is: the count is not recorded, and that
    // it is not zero is.
    assert!(
        run.findings
            .iter()
            .any(|finding| finding.rule == language::RULE),
        "{} found nothing over this repository's own prose",
        language::RULE
    );

    // `voice::RULE` does not get the same corpus assertion. PR #444 and PR
    // #446 swept this repository's corpus to zero
    // `voice.forbidden_construction` instances, on purpose, and a test that
    // required one back would require this corpus to stay imperfect for the
    // test to mean anything. The fixture tree carries the liveness proof
    // instead, over a document this test controls rather than one the
    // corpus's own prose quality can clear out from under it.
    let fixtures = fixture_run();
    assert!(
        fixtures
            .findings
            .iter()
            .any(|finding| finding.rule == voice::RULE),
        "{} found nothing over the fixture tree",
        voice::RULE
    );

    // The totals render, and they state what was seen, which CI's step
    // summary prints for every run.
    let totals = run.render(Detail::Totals, ColorMode::Plain);
    assert!(totals.contains(" seen"), "{totals}");
}

/// One digest over what a run of this repository reads from the tree: the
/// path and digest of every census row, inside the corpus root and outside it,
/// and the lock digest.
///
/// It does not cover the source files that the comment scan reads. An edit
/// under `docs/` moves the census, and that is the edit HW-OBL-0144 measured.
fn tree_fingerprint(root: &Path) -> String {
    let resolved = repository(root);
    let taxonomy = Taxonomy::read(&resolved.resolution.taxonomy).expect("the taxonomy reads");
    let taken = census::take(&corpus_of(root, &resolved), &taxonomy);
    let mut text = String::new();
    for (path, digest) in taken.rows.iter().map(|row| (&row.path, &row.digest)).chain(
        taken
            .outside
            .rows
            .iter()
            .map(|row| (&row.path, &row.digest)),
    ) {
        text.push_str(&format!("{path}\t{digest:?}\n"));
    }
    text.push_str(&headwater_lock::at(root).expect("the committed lock").digest);
    headwater_hash::digest(text.as_bytes())
}

/// The differential of the correctness root, over the real corpus.
///
/// `tests/cache.rs` holds the same property over the fixture tree, where a
/// test may edit a document and re-run. This one runs it over the corpus the
/// recorded report above is of, so the report and the property are about one
/// set of numbers. The runs are `corpus_run` and `cached_corpus_run`, the same
/// runs the recorded report reads, and that tie is the reason this case reads
/// the live tree and not a copy. The cache is written to this crate's target
/// directory, because a test that wrote into `.headwater/` would leave a
/// repository dirtier than it found it.
///
/// The live tree can move while the three runs read it. A person or an agent
/// who edits a document under `docs/` during `cargo test` moves it, and the
/// reports then differ for a reason that is not the cache (HW-OBL-0144). So
/// the case takes a fingerprint of the tree before the first run and after
/// the last one. When the two differ, it fails with a message that names the
/// edit and compares no report. An edit that is undone before the last run
/// ends leaves the two equal, and the case then compares as before.
#[test]
fn this_repository_reports_the_same_run_from_a_cache_as_from_none() {
    let store = Path::new(env!("CARGO_TARGET_TMPDIR")).join("corpus-cache");
    let _ = std::fs::remove_dir_all(&store);
    let tree = repository_root();
    let before = tree_fingerprint(&tree);
    let lock = headwater_lock::at(&tree).expect("the committed lock");

    let without = corpus_run();

    let mut cold = Cache::at(&store, &lock.digest, &headwater_check::rules_digest());
    let first = cached_corpus_run(&mut cold);
    cold.write(&store).expect("the cache writes");

    let mut warm = Cache::at(&store, &lock.digest, &headwater_check::rules_digest());
    let second = cached_corpus_run(&mut warm);

    assert_eq!(
        before,
        tree_fingerprint(&tree),
        "a file in {} changed while the three runs read it, so their reports are \
         not comparable. That is an edit during the test and not a cache defect. \
         Run the test again on a tree that nothing edits.",
        tree.display()
    );
    let expected = without.render(Detail::Findings, ColorMode::Plain);
    assert_eq!(expected, first.render(Detail::Findings, ColorMode::Plain));
    assert_eq!(expected, second.render(Detail::Findings, ColorMode::Plain));

    assert!(first.cache.misses > 0, "{:?}", first.cache);
    assert_eq!(second.cache.hits, first.cache.misses, "{:?}", second.cache);
    assert_eq!(second.cache.misses, 0, "{:?}", second.cache);
}

/// A target that binds to nothing is a finding, and the two ways it can differ.
///
/// This is the rule's failing fixture, and the gap it closes is that there used
/// to be none: the graph resolved these two edges to nothing, printed both, and
/// `--strict` exited 0 over them.
///
/// The two entries send an author to two different files, which is the whole
/// reason `Unbound` is a closed set with five members rather than one message.
/// One entry names an identifier that nothing carries, so the link is the
/// defect. The other names a document that exists and has no kind, so that
/// document is the defect and the link is already right.
#[test]
fn a_target_that_binds_to_nothing_is_a_finding_that_names_which_defect_it_is() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == target::RULE)
        .collect();
    assert_eq!(findings.len(), 2, "{findings:#?}");

    // Every one of them blocks a strict run, which is the property that was
    // missing: a structural finding nobody could gate on.
    assert!(
        findings
            .iter()
            .all(|finding| finding.severity == headwater_check::Severity::Error),
        "{findings:#?}"
    );
    // And none of them offers a fix. A target that names nothing has no one
    // derivable outcome, which is the check layer's (docs/spec/check-layer.md) bar for offering one.
    assert!(
        !findings.iter().any(|finding| finding.fixable()),
        "{findings:#?}"
    );

    let nothing = findings
        .iter()
        .find(|finding| finding.message.contains("SPEC-FIX-no-such-document"))
        .expect("the target that nothing carries");
    assert!(
        nothing.message.contains("resolves to nothing at all"),
        "{nothing:#?}"
    );
    assert!(
        nothing
            .remediation
            .contains("mint `SPEC-FIX-no-such-document`"),
        "{nothing:#?}"
    );

    let untyped = findings
        .iter()
        .find(|finding| finding.message.contains("SPEC-FIX-untyped"))
        .expect("the target that carries no kind");
    assert!(
        untyped
            .remediation
            .contains("give check/spec/04-untyped.md a kind"),
        "{untyped:#?}"
    );

    // Both report at the entry that declared them, in the document that wrote
    // it, and the two entries sit on two lines of one block.
    assert!(
        findings
            .iter()
            .all(|finding| finding.path == "check/spec/13-dangling.md"),
        "{findings:#?}"
    );
    assert_ne!(nothing.line, untyped.line, "{findings:#?}");
}

/// The path the one verification in this repository cites itself from.
const CITED: &str = "engine/crates/check/tests/fixtures.rs";

/// The one `test_site` edge this repository carries binds, through the
/// resolver set the harness builds, and unbinds when its citation goes.
///
/// `comment-scan` shipped with fixtures of its own and no live edge, so no run
/// over a real corpus had ever reached it (#1097). Arm A reads this
/// repository: `HW-VER-0001` reaches this file under `cited_in`, bound to the
/// `test_site` anchor kind and to nothing else. Arm B reads the same corpus
/// with the scanned tree swapped for a copy of this file whose citation is
/// removed, and the edge is then a blocking target finding that names the
/// anchor kind. `comment_scan_target.rs` holds the resolver's own cases over a
/// fixture taxonomy, and this test does not repeat them.
#[test]
fn this_repository_binds_hw_ver_0001_under_test_site_and_a_removed_citation_unbinds_it() {
    let root = repository_root();
    let resolved = repository(&root);
    let corpus = corpus_of(&root, &resolved);
    let taxonomy = Taxonomy::read(&resolved.resolution.taxonomy).expect("the taxonomy reads");
    let declarations =
        Declarations::read(&resolved.resolution.taxonomy).expect("the declarations read");
    let graph = Graph::build(
        &census::take(&corpus, &taxonomy),
        &declarations,
        &resolvers(&corpus, &declarations, &root),
        &corpus,
        &Config::default(),
    );

    // Arm A.
    let cited: Vec<&headwater_graph::edges::Edge> = graph
        .edges
        .iter()
        .filter(|edge| edge.source.id == "HW-VER-0001" && edge.raw_target == CITED)
        .filter(|edge| edge.declared == "cited_in")
        .collect();
    assert_eq!(cited.len(), 1, "{cited:#?}");
    match &cited[0].target {
        headwater_graph::edges::Target::Anchor {
            anchor_kind,
            resolver,
            normalized,
            ..
        } => {
            assert_eq!(anchor_kind, "test_site", "{:#?}", cited[0]);
            assert_eq!(resolver, "comment-scan", "{:#?}", cited[0]);
            assert_eq!(normalized, CITED, "{:#?}", cited[0]);
        }
        other => panic!("`HW-VER-0001 cited_in {CITED}` did not bind: {other:#?}"),
    }

    // Arm B. The tree `comment-scan` reads holds the claim store and this file
    // with every citation of the identifier taken out. Keyed on the test name
    // and the pid, because cargo runs this file's cases as threads of one
    // process.
    let scan = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("removed-citation-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scan);
    let claim = ".headwater/ids/verification_id/HW-VER-0001";
    std::fs::create_dir_all(scan.join(claim).parent().expect("a parent"))
        .expect("the claim directory");
    std::fs::copy(root.join(claim), scan.join(claim)).expect("the claim file copies");
    let source = std::fs::read_to_string(root.join(CITED)).expect("this file reads");
    std::fs::create_dir_all(scan.join(CITED).parent().expect("a parent"))
        .expect("the source directory");
    std::fs::write(scan.join(CITED), source.replace("HW-VER-0001", ""))
        .expect("the stripped copy writes");

    let lock = headwater_lock::at(&root).expect("the committed lock");
    let run = run_scanning(
        &corpus,
        &resolved.resolution.taxonomy,
        &lock.digest,
        headwater_lock::LOCK,
        &pinned(),
        &mut Cache::disabled(),
        lock.adoption.as_ref(),
        &scan,
    );
    let _ = std::fs::remove_dir_all(&scan);
    let unbound: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == target::RULE && finding.message.contains(CITED))
        .collect();
    assert_eq!(unbound.len(), 1, "{unbound:#?}");
    assert_eq!(
        unbound[0].severity,
        headwater_check::Severity::Error,
        "{unbound:#?}"
    );
    assert!(unbound[0].message.contains("test_site"), "{unbound:#?}");
    assert!(
        unbound[0].path.starts_with("docs/verifications/0001-"),
        "{unbound:#?}"
    );
}

/// Every way a `relations:` block fails reaches a rule, and a clean block passes.
///
/// The graph detected all four of these and printed them under its own heading,
/// and `--strict` exited 0 over every one. The fixture carries the block defect
/// in a file of its own, because it stops the build before it reads an entry,
/// and the four entry defects together in a second file.
#[test]
fn every_defect_of_a_relations_block_is_a_finding_that_names_the_entry() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == declaration::RULE)
        .collect();
    assert_eq!(findings.len(), 5, "{findings:#?}");
    assert!(
        findings
            .iter()
            .all(|finding| finding.severity == headwater_check::Severity::Error),
        "{findings:#?}"
    );
    // No fix. A repeated triple looks mechanical and is not: either entry may
    // carry an attribute the other does not.
    assert!(!findings.iter().any(|finding| finding.fixable()));

    let block = findings
        .iter()
        .find(|finding| finding.path == "check/spec/14-relations-not-a-mapping.md")
        .expect("the block that is not a mapping");
    assert!(block.message.contains("is a sequence"), "{block:#?}");

    // The four entry defects, each with its own repair, all in one document and
    // all at different lines.
    let entries: Vec<&&headwater_check::Finding> = findings
        .iter()
        .filter(|finding| finding.path == "check/spec/15-unusable-entries.md")
        .collect();
    assert_eq!(entries.len(), 4, "{entries:#?}");
    let mut lines: Vec<usize> = entries.iter().map(|finding| finding.line).collect();
    lines.sort_unstable();
    lines.dedup();
    assert_eq!(lines.len(), 4, "{entries:#?}");
    for expected in [
        "is neither a declared relation nor a declared inverse",
        "twice, and the second declares no second edge",
        "is a sequence, and an entry is a target or a mapping with `to`",
        "declares no `to`, so it names no target",
    ] {
        assert!(
            entries
                .iter()
                .any(|finding| finding.message.contains(expected)),
            "no finding said {expected}: {entries:#?}"
        );
    }

    // The passing half. Every typed document of a kind a relation admits gets
    // an instance, so the rule has a denominator rather than a finding count
    // that reads as one.
    let clean = run
        .instances
        .iter()
        .find(|instance| {
            instance.rule == declaration::RULE && instance.at() == "check/spec/00-both-halves.md"
        })
        .expect("the fixture");
    assert!(clean.findings().is_empty(), "{clean:#?}");

    // And the same document that carries the four defects also declared one
    // usable entry, which became an edge. A rule that reported the block rather
    // than the entry would have thrown that edge away with the rest.
    assert!(
        run.instances.iter().any(|instance| {
            instance.rule == target::RULE
                && instance
                    .paths()
                    .contains(&"check/spec/15-unusable-entries.md")
        }),
        "the usable entry of the failing fixture produced no edge"
    );
}

/// A document nothing can name is one finding, and it says what the block lost.
///
/// Three phase-A reports name one repair: the identifier index says the
/// document has no identity, it says a sequence of two is not an identifier,
/// and the edge build says the block below has no source. One rule reports
/// once, because one edit closes all three.
#[test]
fn a_document_that_cannot_be_named_reports_once_and_states_what_it_cost() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == identity::RULE)
        .collect();
    assert_eq!(findings.len(), 2, "{findings:#?}");
    assert!(
        findings
            .iter()
            .all(|finding| finding.severity == headwater_check::Severity::Error),
        "{findings:#?}"
    );

    // The document with edges: one finding, and the sentence carries the cost.
    let sourceless = findings
        .iter()
        .find(|finding| finding.path == "check/spec/16-no-identifier.md")
        .expect("the document with no identifier");
    assert!(
        sourceless.message.contains("declares no identifier"),
        "{sourceless:#?}"
    );
    assert!(
        sourceless
            .message
            .contains("every entry of its `relations:` block is lost with it"),
        "{sourceless:#?}"
    );

    // The document with none: the same defect, and no claim about edges it
    // never declared.
    let unnamed = findings
        .iter()
        .find(|finding| finding.path == "check/spec/17-identifier-not-a-word.md")
        .expect("the identifier that is not a word");
    assert!(
        unnamed.message.contains("an identifier is a word"),
        "{unnamed:#?}"
    );
    assert!(!unnamed.message.contains("relations"), "{unnamed:#?}");

    // The pattern rule reads neither of them, and it skips rather than passing.
    // Two rules over one key, and only one of them owns absence.
    for path in [
        "check/spec/16-no-identifier.md",
        "check/spec/17-identifier-not-a-word.md",
    ] {
        let instance = run
            .instances
            .iter()
            .find(|instance| {
                instance.rule == headwater_check::identifier::RULE && instance.at() == path
            })
            .expect("the fixture");
        assert!(
            matches!(instance.outcome, Outcome::Skipped(_)),
            "{instance:#?}"
        );
    }
}

/// The corpus that proved detection, run through the check layer.
///
/// `crates/graph/fixtures/graph/` holds one instance of each member of
/// `headwater_graph::edges::Problem` and of `index::Defect`. Before this change
/// the graph printed all of them and not one reached a rule, so none carried an
/// obligation or a severity. This asserts the route, member by member, on that
/// same tree.
///
/// It does **not** assert that `--strict` goes from 0 to 1 there, because it was
/// already 1: that tree declares four edges whose targets bind to nothing, and
/// `relation.target.unresolved` has reported them since #132. What was 0 is the
/// number of these seven defects that a gate could act on.
#[test]
fn the_graph_fixture_corpus_routes_every_phase_a_defect_of_a_relation() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../graph/fixtures");
    let corpus = Corpus::new(&dir, "graph");
    let root = load_map(&dir.join("graph.taxonomy.yml"));
    let run = run_over(
        &corpus,
        &root,
        "sha256:the-graph-fixture-tree",
        "engine/crates/graph/fixtures/graph.taxonomy.yml",
        &mut Cache::disabled(),
    );

    // One row per member, in the words the graph build already wrote.
    let expected = [
        (
            declaration::RULE,
            "graph/spec/02-listed-relations.md",
            "`relations` is a sequence",
        ),
        (
            declaration::RULE,
            "graph/spec/01-second.md",
            "`invented_relation` is neither a declared relation",
        ),
        (
            declaration::RULE,
            "graph/spec/01-second.md",
            "is a sequence, and an entry is a target or a mapping",
        ),
        (
            declaration::RULE,
            "graph/spec/01-second.md",
            "declares no `to`, so it names no target",
        ),
        // The member no reader of front matter alone can reach: two spellings
        // of one path are one target because a resolver said so.
        (
            declaration::RULE,
            "graph/spec/00-first.md",
            "names graph/spec/01-second.md twice",
        ),
        (
            identity::RULE,
            "graph/spec/03-anonymous.md",
            "every entry of its `relations:` block is lost with it",
        ),
        (
            identity::RULE,
            "graph/spec/05-sequence-identifier.md",
            "an identifier is a word",
        ),
    ];
    for (rule, path, text) in expected {
        assert!(
            run.findings.iter().any(|finding| finding.rule == rule
                && finding.path == path
                && finding.message.contains(text)),
            "{rule} reported nothing at {path} about {text}:\n{:#?}",
            run.findings
                .iter()
                .map(|finding| (finding.rule, &finding.path, &finding.message))
                .collect::<Vec<_>>()
        );
    }

    // Every one of them blocks a strict run, which is what none of them did.
    for finding in run
        .findings
        .iter()
        .filter(|finding| finding.rule == declaration::RULE || finding.rule == identity::RULE)
    {
        assert_eq!(
            finding.severity,
            headwater_check::Severity::Error,
            "{finding:#?}"
        );
    }
    assert!(run.has_errors());

    // The eighth defect, at the grain that reads both of its claimants.
    // `04-twin.md` and `00-first.md` both claim `SPEC-FIX-first`, so this is
    // one collision and two findings, one in each file.
    let twins: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == duplicate::RULE)
        .collect();
    assert_eq!(twins.len(), 2, "{twins:#?}");
    let mut paths: Vec<&str> = twins.iter().map(|finding| finding.path.as_str()).collect();
    paths.sort_unstable();
    assert_eq!(paths, ["graph/spec/00-first.md", "graph/spec/04-twin.md"]);

    // One sentence, read the same way in both files. The index reports the
    // claimant that comes second in path order, and path order is not a thing
    // either author did.
    assert_eq!(twins[0].message, twins[1].message, "{twins:#?}");
    for finding in &twins {
        assert_eq!(finding.severity, headwater_check::Severity::Error);
        assert!(!finding.fixable(), "{finding:#?}");
        assert!(finding.message.contains("`SPEC-FIX-first`"), "{finding:#?}");
        assert!(finding.message.contains("graph/spec/00-first.md"));
        assert!(finding.message.contains("graph/spec/04-twin.md"));
        // Each one anchors at the identifier key its own author wrote, rather
        // than at the top of a file somebody else edited.
        assert!(finding.line > 0, "{finding:#?}");
    }

    // One instance, whatever the size of the corpus. That is the barrier count
    // the check layer (docs/spec/check-layer.md) asks a reader to be able to read, and it is what separates this
    // grain from a document-scoped rule with a wide read set.
    let instances: Vec<&headwater_check::Instance> = run
        .instances
        .iter()
        .filter(|instance| instance.rule == duplicate::RULE)
        .collect();
    assert_eq!(instances.len(), 1, "{instances:#?}");
    assert!(
        instances[0].paths().len() > 2,
        "the read set of the barrier holds both claimants and everything else: {:#?}",
        instances[0]
    );
}

/// A corpus-scoped instance reads every document and is routed to none of them.
///
/// This is the trap `crates/check/src/coverage.rs` used to record as a reason
/// not to build a corpus-scoped check at all: such an instance reads every
/// document, so a coverage report that counted reading would call every
/// document checked and `coverage.document_unchecked` could never fire again.
///
/// The instance count would go up and the finding count would go down, which
/// reads in every report as an improvement. So the ruling is asserted rather
/// than commented: coverage counts routing, `Grain::routes` is where that is
/// written, and `03-no-instance.md` is the document that proves it. The rule
/// below reads that file and the coverage finding against it survives.
#[test]
fn a_corpus_instance_reads_a_document_without_covering_it() {
    let run = fixture_run();
    let unchecked = "check/spec/03-no-instance.md";

    let instances: Vec<&headwater_check::Instance> = run
        .instances
        .iter()
        .filter(|instance| instance.rule == duplicate::RULE)
        .collect();
    assert_eq!(instances.len(), 1, "one barrier, one instance");
    assert!(instances[0].ran(), "{:#?}", instances[0]);
    assert!(
        instances[0].paths().contains(&unchecked),
        "the barrier did not read the coverage rule's failing fixture"
    );

    // Read, and not routed. Both halves are asserted, because the first one
    // alone would pass over a rule that read nothing.
    let document = run
        .coverage
        .documents
        .iter()
        .find(|document| document.path == unchecked)
        .expect("the fixture");
    let routed = run
        .instances
        .iter()
        .filter(|instance| instance.grain.routes() && instance.paths().contains(&unchecked))
        .count();
    assert_eq!(
        document.created, routed,
        "coverage counted an instance that is not routed to this document"
    );
    assert_eq!(
        document.ran, 0,
        "a corpus-scoped instance was counted as checking a document"
    );
    assert!(
        run.instances
            .iter()
            .any(|instance| !instance.grain.routes() && instance.paths().contains(&unchecked)),
        "nothing unrouted read this document, so this test proves nothing"
    );
    assert!(
        run.findings
            .iter()
            .any(|finding| finding.rule == coverage::RULE && finding.path == unchecked),
        "the coverage rule lost its failing fixture to a rule that reads it"
    );

    // And the reach of the loss, so that the number is in the record rather
    // than in an argument: every document this barrier reads is one that
    // counting reading would have marked checked.
    let would_be_covered = instances[0]
        .paths()
        .iter()
        .filter(|path| {
            run.coverage
                .documents
                .iter()
                .any(|document| &document.path == *path && document.ran == 0)
        })
        .count();
    assert!(
        would_be_covered > 0,
        "nothing would have changed, so this test proves nothing"
    );

    // It read nothing outside the census, which is the denominator question
    // and is asked of every grain. The two rules of `claim` read the claim
    // store, which sits beside the corpus root where no walk reaches it, and
    // the list exempts it by name (`coverage::BESIDE_THE_ROOT`, #1146): the
    // read set states that read with its digest instead.
    assert!(
        run.coverage.unaccounted.is_empty(),
        "{:?}",
        run.coverage.unaccounted
    );
}

/// The unit is the authored entry, and the fixture tree shows both consequences.
///
/// A Q4 pair cannot carry a target that resolved to nothing, so a rule about
/// the target string has to count entries. One instance per declared edge is
/// what that means, and it is what makes the passing case visible: a rule whose
/// instances are only its findings has no denominator.
#[test]
fn one_instance_covers_one_entry_where_the_reciprocity_rule_covers_one_pair() {
    let run = fixture_run();
    let graph = fixture_graph();

    let instances = run
        .instances
        .iter()
        .filter(|instance| instance.rule == target::RULE)
        .count();
    assert_eq!(instances, graph.edges.len(), "{instances}");

    // The two rules disagree about one pair on purpose. `cites_evidence` from
    // `00-both-halves.md` is written at both ends, so reciprocity has one
    // instance over it and this rule has two.
    let both = |instance: &&headwater_check::Instance| {
        let paths = instance.paths();
        paths.contains(&"check/spec/00-both-halves.md")
            && paths.contains(&"check/evaluations/alpha.md")
    };
    assert_eq!(
        run.instances
            .iter()
            .filter(|instance| instance.rule == reciprocity::RULE)
            .filter(both)
            .count(),
        1
    );
    assert_eq!(
        run.instances
            .iter()
            .filter(|instance| instance.rule == target::RULE)
            .filter(both)
            .count(),
        2
    );

    // An unbound target reads one document and not two. There is no document at
    // the far end to hash, and a read set that named one would name a file that
    // this run never opened.
    for instance in run
        .instances
        .iter()
        .filter(|instance| instance.rule == target::RULE)
        .filter(|instance| instance.paths() == vec!["check/spec/13-dangling.md"])
    {
        assert_eq!(instance.reads.len(), 1, "{instance:#?}");
    }
}

/// The reciprocity check is generated, and the generation is what is asserted.
///
/// A relation that declares no `reciprocal` produces no instance. This is the
/// property that separates a generated check from one that names a relation in
/// its own source: the fixture tree declares `assesses` and writes an edge of
/// it, and no instance appears over that edge.
#[test]
fn a_relation_that_requires_nothing_generates_no_instance() {
    let run = fixture_run();
    let instances: Vec<&headwater_check::Instance> = run
        .instances
        .iter()
        .filter(|instance| instance.rule == reciprocity::RULE)
        .collect();

    // Four `cites_evidence` pairs, and nothing from the `assesses` edge that
    // `01-one-half.md` also declares.
    assert_eq!(instances.len(), 4, "{instances:#?}");
    assert!(
        !instances.iter().any(|instance| {
            let paths = instance.paths();
            paths.contains(&"check/spec/01-one-half.md")
                && paths.contains(&"check/evaluations/alpha.md")
        }),
        "an `assesses` edge produced a reciprocity instance"
    );
}

/// Both directions of a missing half are found, and each names the other file.
///
/// The two cases differ in which name the missing document would write, and a
/// check that handled only the forward one would report nothing about half of
/// this corpus, where 81 of 86 pairs are written from both ends.
#[test]
fn either_missing_half_is_found_and_the_remediation_names_the_other_document() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == reciprocity::RULE)
        .collect();
    assert_eq!(findings.len(), 3, "{findings:#?}");

    // The inverse half is missing: the citing document wrote its half.
    let forward = findings
        .iter()
        .find(|finding| finding.path == "check/spec/01-one-half.md")
        .expect("the forward case");
    assert_eq!(
        forward.remediation,
        "add `cited_by: SPEC-FIX-one-half` under `relations:` in check/evaluations/beta.md"
    );

    // The declared half is missing: the cited document wrote the inverse.
    let backward = findings
        .iter()
        .find(|finding| finding.path == "check/evaluations/delta.md")
        .expect("the backward case");
    assert_eq!(
        backward.remediation,
        "add `cites_evidence: EVAL-FIX-delta` under `relations:` in check/spec/02-cited-only.md"
    );

    assert!(findings.iter().all(|finding| finding.fixable()));
}

/// Every finding of one verdict is reported, and not the first of them.
///
/// A document can omit several facets its kind requires, and each omission is a
/// separate line for its author to write. [The check layer](../../../../docs/spec/check-layer.md) gives a check the signature
/// `-> [Finding]` for this, and a verdict that named the first omission would
/// make the rest cost one run each to find.
#[test]
fn a_required_facet_that_is_absent_is_a_finding_with_no_line_and_no_fix() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == facet_required::RULE)
        .collect();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0].path, "check/spec/05-no-summary.md");
    assert!(findings[0].message.contains("`summary`"), "{findings:#?}");
    // The finding is that a key is absent, so it anchors at no line, and its
    // value is a sentence somebody has to write rather than one to derive.
    assert_eq!(findings[0].line, 0);
    assert!(!findings[0].fixable());

    // The requirement is inherited: `governed_document` declares it and
    // `design_spec` is one. A check that read only the kind's own declaration
    // would report nothing here at all.
    let instance = run
        .instances
        .iter()
        .find(|instance| {
            instance.rule == facet_required::RULE && instance.at() == "check/spec/05-no-summary.md"
        })
        .expect("the fixture");
    assert_eq!(instance.findings().len(), 1);
}

/// A kind that forbids every enumerated facet generates no instance of the enum
/// rule, which is what keeps the coverage finding reachable.
#[test]
fn the_enum_rule_generates_per_kind_and_reports_at_the_value() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == facet_value::RULE)
        .collect();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0].path, "check/spec/06-retired.md");
    // At the value, because that is the text to change.
    assert_eq!(findings[0].line, 4);
    assert!(findings[0].message.contains("retired"), "{findings:#?}");

    // `03-no-instance.md` is a `note`, which forbids every enumerated facet.
    // No instance of either Shape rule is generated over it, and that is what
    // leaves it as the coverage rule's failing fixture.
    for rule in [facet_value::RULE, facet_required::RULE] {
        assert!(
            !run.instances
                .iter()
                .any(|instance| instance.rule == rule
                    && instance.at() == "check/spec/03-no-instance.md"),
            "{rule} generated an instance over a kind that forbids what it reads"
        );
    }
}

/// An endpoint is permitted when the kind at that end descends from one the
/// relation names, and the two ends do not swap when an author writes the
/// inverse.
#[test]
fn an_endpoint_is_read_through_the_is_a_chain() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == endpoint::RULE)
        .collect();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0].path, "check/evaluations/eta.md");
    assert!(findings[0].message.contains("from"), "{findings:#?}");

    // The passing half of the same relation: `01-one-half.md` writes
    // `assesses: EVAL-FIX-alpha`, whose target is an `evaluation` against a
    // declared `to: [governed_document]`. A check that compared the two names
    // directly would report every inherited endpoint in a corpus.
    let inherited = run
        .instances
        .iter()
        .find(|instance| {
            instance.rule == endpoint::RULE
                && instance.paths() == ["check/spec/01-one-half.md", "check/evaluations/alpha.md"]
        })
        .expect("the fixture");
    assert!(inherited.findings().is_empty(), "{inherited:#?}");
}

/// The clock decides this rule, and the fixture holds one document on each side
/// of the window.
#[test]
fn a_participation_expectation_is_met_by_either_half_or_by_an_open_window() {
    let run = fixture_run();
    let findings: Vec<&headwater_check::Finding> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == participation::RULE)
        .collect();

    // `epsilon.md` is outside the window and nothing reaches it.
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0].path, "check/evaluations/epsilon.md");
    // The severity is the taxonomy's, because the check is generated from the
    // declaration that carries it.
    assert_eq!(findings[0].severity, headwater_check::Severity::Warn);
    // At the origin facet, which is the line that started the window.
    assert_eq!(findings[0].line, 4);

    // `zeta.md` is in the same state with the same absent edge, and it passes
    // because its window is still open. Move the injected date and this is the
    // verdict that changes.
    let inside = run
        .instances
        .iter()
        .find(|instance| {
            instance.rule == participation::RULE && instance.at() == "check/evaluations/zeta.md"
        })
        .expect("the fixture");
    assert!(inside.findings().is_empty(), "{inside:#?}");

    // `beta.md` wrote no half of its own. The half `01-one-half.md` wrote
    // reaches it at the target end of the same relation, and the expectation is
    // satisfied by it: matching runs on the relation type and the end, never on
    // the name an author reached for.
    let other_end = run
        .instances
        .iter()
        .find(|instance| {
            instance.rule == participation::RULE && instance.at() == "check/evaluations/beta.md"
        })
        .expect("the fixture");
    assert!(other_end.findings().is_empty(), "{other_end:#?}");
    assert_eq!(
        other_end.paths(),
        ["check/evaluations/beta.md", "check/spec/01-one-half.md"],
        "the neighbourhood read set is the centre and its neighbours"
    );
}

/// The same corpus on a later date reaches a different verdict.
///
/// The clock is an input, and this is the test that says so from outside the
/// cache: nothing in the tree moves, and the report does.
#[test]
fn the_injected_clock_changes_a_verdict_and_nothing_else_does() {
    let corpus = Corpus::new(fixtures_dir(), "check");
    let root = load_map(&fixtures_dir().join("check.taxonomy.yml"));
    let later = run_at(
        &corpus,
        &root,
        &fixture_lock(),
        FIXTURE_SOURCE,
        &Context::at(Date::parse("2026-09-30").expect("a date")),
        &mut Cache::disabled(),
        None,
    );
    let overdue: Vec<&str> = later
        .findings
        .iter()
        .filter(|finding| finding.rule == participation::RULE)
        .map(|finding| finding.path.as_str())
        .collect();
    // `zeta.md` and `eta.md` were both inside their windows at the pinned
    // date and are outside them here. Nothing in the tree moved.
    assert_eq!(
        overdue,
        [
            "check/evaluations/epsilon.md",
            "check/evaluations/eta.md",
            "check/evaluations/zeta.md"
        ],
        "the windows did not close"
    );
}

/// A homogeneous shelf forbids the discriminator, and the finding is at the key.
#[test]
fn a_restated_discriminator_is_a_finding_at_the_line_that_restates_it() {
    let run = fixture_run();
    let finding = run
        .findings
        .iter()
        .find(|finding| finding.rule == placement::RULE)
        .expect("the fixture");
    assert_eq!(finding.path, "check/evaluations/gamma.md");
    assert_eq!(finding.line, 3, "the finding is not at the `doc_type` key");
    // No patch, and this rule used to claim one. The remedy is mechanical and
    // this engine does not write it, and `fixable` now says the second thing.
    // See `placement.rs` and HW-OBL-0104.
    assert!(!finding.fixable());

    // And exactly one, so no document on a heterogeneous shelf produced one.
    assert_eq!(
        run.findings
            .iter()
            .filter(|f| f.rule == placement::RULE)
            .count(),
        1
    );
}

/// An instance of an edge-scoped check is counted against both endpoints.
///
/// `02-cited-only.md` declares no edge at all, and the reciprocity instance
/// over the pair that names it still reads it. A coverage report that counted
/// that instance against one end would call the file unchecked by the rule that
/// did look at it, and send its author to a shelf pattern that is already
/// right.
#[test]
fn an_edge_instance_is_counted_against_both_of_its_endpoints() {
    let run = fixture_run();
    let counted = run
        .instances
        .iter()
        .filter(|instance| {
            instance.rule == reciprocity::RULE
                && instance.paths().contains(&"check/spec/02-cited-only.md")
        })
        .count();
    assert_eq!(counted, 1, "{:#?}", run.instances);

    let document = run
        .coverage
        .documents
        .iter()
        .find(|document| document.path == "check/spec/02-cited-only.md")
        .expect("the fixture");
    assert!(document.ran >= counted, "{document:#?}");
    // The claim store is exempt from the list, so nothing else is on it.
    assert!(
        run.coverage.unaccounted.is_empty(),
        "{:?}",
        run.coverage.unaccounted
    );
}

/// A suppressed finding leaves the report and never leaves the instance.
///
/// That is the property that keeps a cache honest. `crates/check/src/cache.rs`
/// stores the outcome of an instance, so a filter applied inside a check would
/// write a `Passed` record for a verdict that failed, and the inventory would
/// then lose the entry it exists to count for as long as that record lived.
/// The filter is the runner's and it runs after every outcome is fixed.
///
/// The fixture carries all four states of a directive, and each one is a
/// different piece of news: applied, expired, unused, refused.
#[test]
fn a_suppressed_finding_leaves_the_report_and_stays_in_the_instance() {
    let run = fixture_run();
    let suppressed = "check/spec/10-suppressed.md";

    // Nothing of the two suppressed rules reaches the report for that file.
    assert!(
        !run.findings
            .iter()
            .any(|finding| finding.path == suppressed && finding.rule == voice::RULE),
        "a suppressed voice finding reached the report"
    );

    // And the instance that produced one still holds it, which is what the
    // cache stores.
    let instance = run
        .instances
        .iter()
        .find(|instance| instance.rule == voice::RULE && instance.at() == suppressed)
        .expect("the voice instance over the suppressed fixture");
    assert!(
        matches!(instance.outcome, Outcome::Failed(_)),
        "{:?}",
        instance.outcome
    );

    // The expired directive is the other half: its finding is reported.
    assert!(
        run.findings
            .iter()
            .any(|finding| finding.path == suppressed && finding.rule == language::RULE),
        "the expired directive suppressed a finding anyway"
    );

    // The third is the allowed passive of `check/spec/25-agent-passive.md`.
    assert_eq!(run.suppressions.hidden(), 3);
    assert_eq!(run.suppressions.by_shelf(), vec![("spec_series", 3)]);
    assert_eq!(run.suppressions.refused.len(), 1);
}

/// OB-COV-2 is about classified documents, and only those.
///
/// A classified document that no rule read is a finding. An unclassified one is
/// a census row with its own outcome, and reporting it twice sends its author
/// to two places.
#[test]
fn a_classified_document_with_no_instance_is_a_finding_and_an_untyped_one_is_not() {
    let run = fixture_run();
    let paths: Vec<&str> = run
        .findings
        .iter()
        .filter(|finding| finding.rule == coverage::RULE)
        .map(|finding| finding.path.as_str())
        .collect();
    assert_eq!(paths, ["check/spec/03-no-instance.md"]);
    assert_eq!(run.coverage.seen(), 32);
    assert_eq!(run.coverage.classified(), 30);

    // A file this engine wrote is the third state, and it is accounted for
    // without being judged. `check/spec/12-generated.md` sits on a heterogeneous
    // shelf and satisfies none of the contracts its kinds declare, which is what
    // `04-untyped.md` is reported for. It is seen, it is counted under its own
    // class, and no rule names it.
    assert_eq!(run.coverage.generated(), 1);
    let generated = "check/spec/12-generated.md";
    assert!(
        run.coverage.documents.iter().any(|document| {
            document.path == generated && document.created == 0 && document.ran == 0
        }),
        "a generated file was routed to a check instance"
    );
    assert!(
        !run.findings.iter().any(|finding| finding.path == generated),
        "{generated} is reported by {:?}",
        run.findings
            .iter()
            .filter(|finding| finding.path == generated)
            .map(|finding| finding.rule)
            .collect::<Vec<_>>()
    );
    // Seen, and not classified, and not silently absent from either count.
    assert_eq!(
        run.coverage.seen(),
        run.coverage.classified() + run.coverage.generated() + 1,
        "the one remaining file is `04-untyped.md`, and every other row is \
         classified or generated"
    );
}

/// The coverage numbers are computed against the census and never against the
/// set of documents that classified.
///
/// The failure this catches is the silent pass: a run whose denominator is the
/// set of files it managed to read reports "no findings" over a corpus it never
/// finished walking.
#[test]
fn the_denominator_is_the_census_and_not_the_classified_set() {
    let root = repository_root();
    let resolved = repository(&root);
    let corpus = corpus_of(&root, &resolved);
    let taxonomy = Taxonomy::read(&resolved.resolution.taxonomy).expect("reads");
    let taken = census::take(&corpus, &taxonomy);

    let run = corpus_run();
    assert_eq!(run.coverage.seen(), taken.rows.len());
    assert!(
        run.coverage.seen() > run.coverage.classified(),
        "this repository holds files that are not classified documents, and \
         coverage that reported otherwise would be counting the wrong set"
    );
    for (row, document) in taken.rows.iter().zip(&run.coverage.documents) {
        assert_eq!(row.path, document.path, "coverage lost the census order");
    }
}

/// Every rule reports a scope, and each one comes from the trait that binds it.
///
/// The order is [`headwater_check::RULES`], because a report that listed the
/// scopes in one order and the instance counts in another would be two lists
/// that a reader has to reconcile.
#[test]
fn the_scope_of_every_rule_comes_from_the_trait_that_binds_it() {
    let run = fixture_run();
    let listed: Vec<&str> = run.served.iter().map(|served| served.rule).collect();
    assert_eq!(listed, headwater_check::RULES.to_vec());

    let grains: Vec<Grain> = run
        .served
        .iter()
        .map(|served| served.scope.grain())
        .collect();
    assert_eq!(
        grains,
        [
            Grain::Document,
            Grain::Document,
            Grain::Document,
            // `facet.value.not_of_type`: one document's value against the
            // type its kind declares (#1492, HW-OBL-0171).
            Grain::Document,
            // `freshness.window.exceeded` and `facet.date.future`: one
            // document's dates against the date of the run (#2382).
            Grain::Document,
            Grain::Document,
            Grain::Document,
            Grain::Document,
            // `shelf.bound_facet.disagrees`: one document's value against the
            // one folder its path binds (#2101).
            Grain::Document,
            // `shelf.layout.not_met`: one file name against the layout of
            // its shelf (#2372).
            Grain::Document,
            // `relation.key.outside_block`: a top-level key is a fact about
            // the one file that wrote it.
            Grain::Document,
            Grain::Edge,
            // An entry that names the document that declares it (#1232).
            Grain::Edge,
            Grain::Edge,
            // A reading stamp whose declaring document's body moved in the
            // change (#2020).
            Grain::Edge,
            Grain::Edge,
            // A back-link whose source-owned attribute differs from its
            // source (#1721).
            Grain::Edge,
            Grain::Edge,
            Grain::Edge,
            Grain::Edge,
            Grain::Edge,
            // An authored target an edge declares retired (#1198).
            Grain::Edge,
            // A source at its initial state over the same edge, whose
            // retirement is still pending (#1973).
            Grain::Edge,
            // A pair whose declared `invalid_when` holds at both ends (#1491).
            Grain::Edge,
            // An evidenced claim with no evidence edge at its claimant end.
            // The defect is an edge nobody declared, so the unit is the
            // document that owes it, with its neighbours (#2376).
            Grain::Neighbourhood { depth: 1 },
            // A document at the state a succession relation sets, and no edge
            // that names what replaced it (#2404).
            Grain::Neighbourhood { depth: 1 },
            Grain::Neighbourhood { depth: 1 },
            // Two relations telling one generated document two states. A
            // neighbourhood centers on a typed document and a generated one is
            // not typed, so the corpus is the grain that reaches it (#1086).
            Grain::Corpus,
            // The two Graph-origin rules whose grain is the document. Each one
            // routes a phase-A defect that stops an edge from existing, so
            // there is no edge to instantiate over and the document that wrote
            // the block is the unit that survives.
            Grain::Document,
            Grain::Document,
            // The third of them, and the one whose subject is a pair of
            // documents that no edge connects. Nothing smaller than the corpus
            // holds both claimants of one identifier.
            Grain::Corpus,
            // A document whose discriminator names no kind. It has no kind,
            // so no document-scoped template reaches it, and the corpus is
            // the grain that does (#1491, HW-OBL-0191).
            Grain::Corpus,
            // A file that no shelf claims, where a control names the rule. It
            // has no kind either, so the corpus is the grain (#2341,
            // HW-DR-0148).
            Grain::Corpus,
            // A shelf file with no front matter, where a control names the
            // rule. It carries no document, so the corpus is the grain
            // (#1737).
            Grain::Corpus,
            // An entry the census could not read. It has no document, so the
            // corpus is the grain (#1737).
            Grain::Corpus,
            // A marked file at a path no projection declaration can write. A
            // generated file has no kind template either, so the corpus is
            // the grain that reaches it (#1491, HW-OBL-0038).
            Grain::Corpus,
            // The two rules over the identifier claim store. Each one decides
            // from the whole set of identifiers the corpus declares against
            // the whole store, and the store is one input outside the corpus
            // root, so nothing smaller than the corpus holds either question.
            Grain::Corpus,
            Grain::Corpus,
            // The eight Document-origin rules, which read the body rather than
            // the front matter. The grain is the same and the view is not:
            // each one declares `NEEDS_BODY`. `surface.local_path.instructed`
            // is the fourth, and it reads front matter as well.
            // `surface.command.undeclared` is the fifth (#1051).
            // `scaffold.placeholder.unwritten` is the eighth, and it reads
            // front matter as well (#1491, HW-OBL-0113).
            Grain::Document,
            Grain::Document,
            Grain::Document,
            Grain::Document,
            Grain::Document,
            Grain::Document,
            Grain::Document,
            Grain::Document,
            // The two halves of the link question, and both are the corpus. A
            // fragment names a heading of the document it points at, which is
            // another document as often as it is the citing one, and whether a
            // file stands at the path a link names is decided by the corpus
            // too. Either verdict rests on bytes the citing document does not
            // hold, so the citing document is the wrong unit and the wrong
            // cache key. `fragment` was document grained for two editions and
            // read only the near half; this is the widening that moved it.
            Grain::Corpus,
            Grain::Corpus,
            // Whether a link whose text is an identifier reaches the document
            // that carries it. A renumbering of the target changes no byte of
            // the citing document, so the corpus again (#1213).
            Grain::Corpus,
            // Whether a document that names another in prose declares a
            // relation to it. An edge the named document writes silences it,
            // and that is not a byte of the citing document (#1977).
            Grain::Corpus,
            // The two rules that declare the prior version. Both are document
            // grained like every rule above them, and what separates them is
            // the input rather than the unit: a change names documents.
            Grain::Document,
            Grain::Document,
            // The state a document stands in, which needs no prior version and
            // is the same grain for the reason the two above it are: the
            // defect survives in one document.
            Grain::Document,
            // The warrant against authoring and lifecycle's (docs/spec/authoring-and-lifecycle.md) closed set, and the acceptor against
            // the warrant: both are one document's provenance block (#1438,
            // #1437).
            Grain::Document,
            Grain::Document,
            // The shape of the same block: its members and the kind of each
            // value (HW-OBL-0030).
            Grain::Document,
            // The members of the same block that a document owes (#2376).
            Grain::Document,
            // The state beside the warrant: one document's state facet and its
            // provenance block, read together (#1832).
            Grain::Document,
            // The third rule that reads a lifecycle regime, and the only one
            // whose subject is a document this corpus no longer holds. A
            // deleted document has no census row, so there is nothing smaller
            // than the corpus to instantiate over. It is also the first rule
            // that declares the prior version at this grain.
            Grain::Corpus,
            // A file a change adds inside the governed scope with no
            // governance edge onto it. A source file has no census row either,
            // so the corpus again, and the second rule at this grain that
            // declares the prior version (#1573).
            Grain::Corpus,
            Grain::Corpus,
            // The three register rules, which read the taxonomy and no
            // document: whether an obligation carries one disposition,
            // whether a control names a mechanism this engine implements,
            // and whether the committed observation snapshot itself reads.
            Grain::Taxonomy,
            Grain::Taxonomy,
            Grain::Taxonomy,
            // `adoption.task.expired`, the same grain and for the same
            // reason: it is a fact about the lock rather than about a
            // document, so it creates no instance either.
            Grain::Taxonomy,
            // `language.outside_root.refused`, the same grain: a list the
            // taxonomy declares, read against the tree, and no document.
            Grain::Taxonomy,
            // `taxonomy.pin.diverged`, the same grain: the digest pin the
            // consumer declares, read against the vendored bytes.
            Grain::Taxonomy,
            // `taxonomy.lock.stale`, the same grain: the lock, read against
            // the sources it was resolved from.
            Grain::Taxonomy,
            // `taxonomy.overlay.unread`, the same grain: an overlay file on
            // the tree, read against the declaration that does not name it.
            Grain::Taxonomy,
            // `taxonomy.shelf.unread`, the same grain: a shelf of the
            // overlay, read against the corpus roots.
            Grain::Taxonomy,
            // `harvest.pin.unread`, the same grain: a pinned corpus export
            // the consumer declares, read against the tree.
            Grain::Taxonomy,
            // `import.pin.unread`, the same grain: a committed imports
            // snapshot the consumer declares, read against the tree.
            Grain::Taxonomy,
            // `relation.target.verification.suspect`, edge grained like
            // `basis::RULE`: the criterion is at one end and the
            // verification's snapshot entry is read against the digest of the
            // other.
            Grain::Edge,
            // `projection.budget.exceeded`, taxonomy grained like
            // `taxonomy.lock.stale`: an agent rules projection read against
            // the rule files it would write.
            Grain::Taxonomy,
            // `relation.scope.unmatched`, on the same terms: the governed
            // scope read against the tree beside the taxonomy (#2099).
            Grain::Taxonomy,
            // `relation.scope.unreached`, on the same terms: the governed
            // scope reach against the edges, with no change (#2460).
            Grain::Taxonomy,
            // `relation.citation.undeclared`, on the same terms: the
            // citations the graph build read in a citation scope, against
            // the edges (#2023).
            Grain::Taxonomy,
            // `harvest.live.unread`, `harvest.live.cycle` and
            // `harvest.live.outside_export`, on the same terms: a live
            // `harvests` entry the consumer declares, read against the
            // sibling corpus it names (HW-DR-0127, #2219).
            Grain::Taxonomy,
            Grain::Taxonomy,
            Grain::Taxonomy,
            // `corpus.identifier.clash` and `corpus.search.unread`, on the
            // same terms: every corpus the caller found in the repository,
            // read against this one (HW-DR-0127, #2219).
            Grain::Taxonomy,
            Grain::Taxonomy,
            // `harvest.pin.schemes_unstated`, on the same terms: a pinned
            // export the consumer declares, read for the schemes it states
            // (#2221).
            Grain::Taxonomy,
        ]
    );
    let bodies: Vec<&str> = run
        .served
        .iter()
        .filter(|served| served.scope.needs_body())
        .map(|served| served.rule)
        .collect();
    // `fragment::RULE` was the sixth of these until its third edition. It reads
    // the bodies of every document of the corpus now rather than one, and a
    // corpus-scoped view takes them through `NEEDS_ANCHORS` instead, so it is
    // absent here by construction and not by omission.
    assert_eq!(
        bodies,
        [
            voice::RULE,
            language::RULE,
            retired::RULE,
            headwater_check::surface::RULE,
            headwater_check::command::RULE,
            source_form::RULE,
            sections::RULE,
            headwater_check::placeholder::RULE,
        ]
    );

    // The required-facet check reads front matter and never a body, and the
    // report says so rather than leaving a reader to infer it from the name.
    assert!(!run.served[0].scope.needs_body());
    assert_eq!(
        run.served[0].scope.render(),
        "document scope, one document and its front matter"
    );

    // The blank-value rule sits third, beside the two rules it completes: a
    // key that is absent, a value outside a closed set, and a key that carries
    // no content. It reads front matter for the same reason they do.
    assert!(!run.served[2].scope.needs_body());
    assert_eq!(run.served[2].rule, headwater_check::facet_blank::RULE);

    // The type rule sits fourth and completes the set: a value that is there
    // and is not of its declared type (#1492, HW-OBL-0171). A type is a fact
    // about the front matter, so it reads no body either.
    assert!(!run.served[3].scope.needs_body());
    assert_eq!(run.served[3].rule, headwater_check::facet_type::RULE);

    // The identifier rule is the same, and it is worth stating: an identifier
    // is front matter, so a rule that read the body to find one would be
    // reading a mention of an identifier rather than the document's own.
    assert!(!run.served[6].scope.needs_body());
    assert_eq!(run.served[6].rule, headwater_check::identifier::RULE);

    // The thirteen edge-grained Graph-origin rules are consecutive, and the
    // target rule is the first of them. Whether a target resolved is prior to
    // every other question an edge rule asks about it. Whether a resolved
    // target is the document that declares it is the second, and whether the
    // upstream item behind a resolved target has moved is the third, because a
    // target that bound to nothing has neither an identity nor a revision.
    // Whether the declaring document's body moved under a reading stamp is the
    // fourth, beside the drift rule whose population it shares (#2020).
    assert_eq!(
        [
            run.served[11].rule,
            run.served[12].rule,
            run.served[13].rule,
            run.served[14].rule,
            run.served[15].rule,
            run.served[16].rule,
            run.served[17].rule,
            run.served[18].rule,
            run.served[19].rule,
            run.served[20].rule,
            run.served[21].rule,
            run.served[22].rule,
            run.served[23].rule
        ],
        [
            target::RULE,
            headwater_check::self_target::RULE,
            headwater_check::suspect::RULE,
            headwater_check::body_changed::RULE,
            reciprocity::RULE,
            headwater_check::attribute_diverged::RULE,
            endpoint::RULE,
            headwater_check::dependency::RULE,
            headwater_check::initial_dependency::RULE,
            headwater_check::state_not_set_by_edge::RULE,
            headwater_check::state_set_after_initial::RULE,
            headwater_check::invalid_pair::RULE,
            headwater_check::basis::RULE
        ]
    );

    // Four rules read what phase A could not make of their document, and the
    // report names them. The declaration is on the same footing as the body: a
    // view returns nothing to a check that did not ask. The fourth reads it as
    // a guard rather than as its subject: one claim path cannot hold two
    // claimants, so a claim written for a contended identifier would pick a
    // winner in silence.
    let structural: Vec<&str> = run
        .served
        .iter()
        .filter(|served| served.scope.needs_phase_a())
        .map(|served| served.rule)
        .collect();
    assert_eq!(
        structural,
        [
            declaration::RULE,
            identity::RULE,
            duplicate::RULE,
            headwater_check::claim::MISSING
        ]
    );

    // The one flag that reaches a directory rather than a document, and the
    // three rules that declare it. The third reads the store to prove a
    // folder move (#2383). It is on the scope line of the cache key as
    // well, which is what keeps a claim written between two runs from serving
    // a stale verdict.
    let storing: Vec<&str> = run
        .served
        .iter()
        .filter(|served| served.scope.needs_claims())
        .map(|served| served.rule)
        .collect();
    assert_eq!(
        storing,
        [
            headwater_check::claim::MISSING,
            headwater_check::claim::STALE,
            headwater_check::link_path::RULE
        ]
    );
    assert_eq!(
        run.served
            .iter()
            .find(|served| served.rule == headwater_check::claim::STALE)
            .expect("the rule ran")
            .scope
            .render(),
        concat!(
            "corpus scope, every row of the census, and the identifier claim store, ",
            "and it is a barrier"
        )
    );
    assert_eq!(
        run.served[28].scope.render(),
        "document scope, one document and its front matter, and what phase A could not make of it"
    );
    // The same declaration at the other grain, and the sentence says what the
    // difference is: one document's news against the identity of every
    // document. A reader counting the barriers finds the word here.
    assert_eq!(run.served[30].rule, duplicate::RULE);
    assert_eq!(
        run.served[30].scope.render(),
        "corpus scope, every row of the census, and what phase A could not make of each \
         document's identity, and it is a barrier"
    );

    // Three rules read the clock, and the report names each one. A reader who
    // asks why a warm run re-evaluated one rule and not another reads it here.
    // HW-DR-0161 is the contract of a rule that joins this list.
    // The suspect rule read it until #1259, to decide whether a document was
    // verified today. The change decides that now, and the rule reads the
    // version of the declaring document before the change instead.
    let clocked: Vec<&str> = run
        .served
        .iter()
        .filter(|served| served.scope.needs_clock())
        .map(|served| served.rule)
        .collect();
    assert_eq!(
        clocked,
        [
            headwater_check::freshness::WINDOW,
            headwater_check::freshness::FUTURE,
            participation::RULE
        ]
    );
    let restated: Vec<&str> = run
        .served
        .iter()
        .filter(|served| served.scope.needs_declarer_prior())
        .map(|served| served.rule)
        .collect();
    assert_eq!(
        restated,
        [
            headwater_check::suspect::RULE,
            headwater_check::body_changed::RULE
        ]
    );
    assert_eq!(run.served[26].rule, participation::RULE);
    assert_eq!(
        run.served[26].scope.render(),
        "neighbourhood scope, one document and the documents one relation away from it, \
         and the injected clock"
    );
}

/// A document check receives the body only when it declares that it needs one.
///
/// This is scope enforcement at the one grain where it is observable at run
/// time. The rest is structural: `DocumentView` has no accessor for a second
/// document, so a document-scoped check cannot read a sibling and no test can
/// be written that catches it doing so.
#[test]
fn a_document_check_receives_the_body_only_when_it_declares_it() {
    struct Reader<const BODY: bool>;

    impl<const BODY: bool> DocumentCheck for Reader<BODY> {
        const RULE: &'static str = "test.body_arrives";
        const VERSION: u32 = 1;
        const NEEDS_BODY: bool = BODY;

        fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
            match view.body() {
                Some(_) => Outcome::Skipped("the body arrived".to_string()),
                None => Outcome::Passed,
            }
        }
    }

    let census = fixture_census();
    let graph = fixture_graph();
    let declared = over_documents(
        &Reader::<true>,
        &census,
        &graph,
        &pinned(),
        &mut Cache::disabled(),
    );
    let did_not = over_documents(
        &Reader::<false>,
        &census,
        &graph,
        &pinned(),
        &mut Cache::disabled(),
    );

    assert_eq!(declared.len(), 30, "one instance per typed document");
    assert_eq!(declared.len(), did_not.len());
    assert!(declared
        .iter()
        .all(|instance| matches!(instance.outcome, Outcome::Skipped(_))));
    assert!(did_not
        .iter()
        .all(|instance| matches!(instance.outcome, Outcome::Passed)));
}

/// The runner records what the view carried, and never what the check says.
///
/// A check that reports nothing at all still produces instances that read what
/// its scope fixes: one document at document grain, and both endpoints at edge
/// grain. That is the property every cache key and every coverage number
/// rests on, and it is the one a returned scope cannot give.
#[test]
fn the_read_set_of_an_instance_comes_from_the_view_and_not_from_the_check() {
    struct Quiet;

    impl EdgeCheck for Quiet {
        const RULE: &'static str = "test.every_pair";
        const VERSION: u32 = 1;

        fn evaluate(&self, _view: &EdgeView<'_>) -> Outcome {
            Outcome::Passed
        }
    }

    struct Silent;

    impl DocumentCheck for Silent {
        const RULE: &'static str = "test.every_document";
        const VERSION: u32 = 1;

        fn evaluate(&self, _view: &DocumentView<'_>) -> Outcome {
            Outcome::Passed
        }
    }

    let census = fixture_census();
    let corpus = Corpus::new(fixtures_dir(), "check");
    let root = load_map(&fixtures_dir().join("check.taxonomy.yml"));
    let declarations = Declarations::read(&root).expect("the declarations read");
    let graph = Graph::build(
        &census,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &Config::default(),
    );

    for instance in over_documents(&Silent, &census, &graph, &pinned(), &mut Cache::disabled()) {
        assert_eq!(instance.reads.len(), 1, "{instance:#?}");
        // And each read carries the hash of what it read, which is the half
        // that #54 left for the cache key to need.
        assert!(instance.reads[0].digest.is_some(), "{instance:#?}");
    }

    // A check with no generation step of its own gets every declared pair,
    // where the reciprocity rule declares `required` and gets four of them.
    let every = over_edges(
        &Quiet,
        &census,
        &graph,
        &Digests::of(&census),
        &headwater_check::Observations::empty(),
        &pinned(),
        &mut Cache::disabled(),
    );
    assert!(
        every.len() > 4,
        "the fixture tree declares a pair that requires no reciprocity"
    );
    for instance in &every {
        assert_eq!(instance.reads.len(), 2, "{instance:#?}");
        assert!(
            instance.reads.iter().all(|input| input.digest.is_some()),
            "{instance:#?}"
        );
    }
}
