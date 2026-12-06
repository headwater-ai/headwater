// SPDX-License-Identifier: Apache-2.0
//! The sweep fixture corpus, and the one thing a suite over a sampler can hold.
//!
//! # What is testable here, and what is not
//!
//! Nothing in this file tests a model. The middle part of a sweep is a model
//! reading documents, no test can fix its output, and
//! [AI integration](../../../../docs/spec/ai-integration.md) says as much about a
//! skill rather than pretending otherwise. `fixtures/return.yml` is written by
//! hand and it stands for what a model returns.
//!
//! What a suite holds is the two deterministic halves. The plan is a function
//! of the tree, and the report is a function of the return file and the tree.
//! Both are recorded whole, so a change to either reaches a diff.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-sweep --test fixtures
//!
//! Read the diff before committing it. A blessed fixture is the change.
//!
//! # The test that matters most is the one where a check finds nothing
//!
//! `corpus/0003-…` is the document
//! [HW-OBL-0113](../../../../docs/obligations/0113-every-check-passes-a-document-that-is-still-the-scaffolder-s-placeholder.md)
//! records: a decision record whose two required sections each read `TODO write
//! this section.` and whose summary is the scaffolder's own prompt. The test
//! below runs this whole check layer over the fixture corpus and asserts that
//! **no finding names it**, then runs the sweep intake and asserts that a
//! finding does. A green run is no evidence that a constraint is enforced, and
//! that pair of assertions is what says so in a file rather than in a record.

use headwater_census::census;
use headwater_census::census::Census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::paint::ColorMode;
use headwater_check::{Cache, Context, Date, Declared, Register, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_sweep::intake::{Tree, Verdict};
use headwater_sweep::{Plan, Report};
use headwater_yaml::Mapping;
use std::path::{Path, PathBuf};

/// The lock digest the fixture tree stands on.
///
/// A pinned constant rather than a digest of the taxonomy source. The intake
/// holds a return file's `taxonomy` against this string, so a digest would put
/// the value in two files and a comment in the taxonomy would then rewrite
/// `return.yml`. What the value has to be is stable and named in both places,
/// which is what a constant is.
const LOCK: &str = "sha256:fixture";

/// The date the check run below is evaluated at, for the reason every recorded
/// report in this engine pins one: a run that read today's date records a file
/// that the calendar rewrites.
const PINNED: &str = "2026-08-14";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn corpus() -> Corpus {
    Corpus::new(fixtures_dir(), "corpus")
}

fn load_map(path: &Path) -> Mapping {
    let source =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    headwater_yaml::load(&source)
        .unwrap_or_else(|errors| panic!("{}: {errors:?}", path.display()))
        .value
        .as_map()
        .unwrap_or_else(|| panic!("{} is not a mapping", path.display()))
        .clone()
}

fn taxonomy_map() -> Mapping {
    load_map(&fixtures_dir().join("sweep.taxonomy.yml"))
}

fn fixture_census(root: &Mapping) -> Census {
    let taxonomy = Taxonomy::read(root).expect("the taxonomy reads");
    census::take(&corpus(), &taxonomy)
}

fn fixture_graph(root: &Mapping, taken: &Census) -> Graph {
    let declarations = Declarations::read(root).expect("the declarations read");
    Graph::build(
        taken,
        &declarations,
        &Resolvers::over(&corpus()),
        &corpus(),
        &Config::default(),
    )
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

fn plan_over(under: &str) -> Plan {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let graph = fixture_graph(&root, &taken);
    Plan::over(&taken, &graph, &Config::default(), LOCK, under)
}

fn report_of(source: &str) -> Report {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let graph = fixture_graph(&root, &taken);
    let relations = Declarations::read(&root).expect("the declarations read");
    let shape = Shape::read(&root).expect("the shape reads");
    let base = fixtures_dir();
    let tree = Tree {
        root: &base,
        census: &taken,
        graph: &graph,
        relations: &relations,
        shape: &shape,
        lock: LOCK,
    };
    Report::read(source, &tree)
}

/// A one-finding return file, written around a proposal.
///
/// The cases below differ in the proposal and in nothing else, so the rest of
/// the file is written once here. Every quotation is a passage of the document
/// it names, because a finding refused for its citation would never reach the
/// proposal tests at all.
fn returned_with(documents: &[&str], proposal: &str) -> String {
    let listed = documents
        .iter()
        .map(|path| format!("      - {path}\n"))
        .collect::<String>();
    format!(
        "taxonomy: {LOCK}\nslice: corpus\nfindings:\n  - class: undeclared_conflict\n    \
         documents:\n{listed}    evidence:\n      - path: {FIRST}\n        quote: An operator \
         may disable the cache for one run.\n    message: One document gives an operator a \
         setting the other says does not exist.\n    proposal:\n{proposal}"
    )
}

/// The document every case below quotes, and the `from` end of every legal
/// proposal it makes.
const FIRST: &str = "corpus/0001-an-operator-may-disable-the-cache.md";
const SECOND: &str = "corpus/0002-the-cache-is-not-an-operator-setting.md";
const THIRD: &str = "corpus/0003-every-check-may-be-disabled-by-an-operator.md";

fn returned() -> String {
    std::fs::read_to_string(fixtures_dir().join("return.yml")).expect("the return file")
}

// --- the two recorded artifacts ---------------------------------------------

#[test]
fn the_plan_over_the_fixture_corpus_is_recorded() {
    compare(
        &fixtures_dir().join("plan.txt"),
        &plan_over("corpus").render(ColorMode::Plain),
    );
}

#[test]
fn the_report_over_the_return_file_is_recorded() {
    compare(
        &fixtures_dir().join("report.txt"),
        &report_of(&returned()).render(ColorMode::Plain),
    );
}

#[test]
fn the_report_in_the_finding_shape_is_recorded() {
    compare(
        &fixtures_dir().join("report.json"),
        &headwater_sweep::json::render(&report_of(&returned())),
    );
}

// --- determinism, which is the only reproducibility a sweep claims -----------

#[test]
fn a_plan_is_the_same_bytes_twice() {
    assert_eq!(
        plan_over("corpus").render(ColorMode::Plain),
        plan_over("corpus").render(ColorMode::Plain)
    );
}

#[test]
fn a_report_is_the_same_bytes_twice() {
    let source = returned();
    assert_eq!(
        report_of(&source).render(ColorMode::Plain),
        report_of(&source).render(ColorMode::Plain)
    );
    assert_eq!(
        headwater_sweep::json::render(&report_of(&source)),
        headwater_sweep::json::render(&report_of(&source))
    );
}

// --- the HW-OBL-0113 case -------------------------------------------------

/// A claim for every identifier the fixture tree declares, as a bootstrapped
/// store holds them.
///
/// `sweep.taxonomy.yml` declares one scheme and it allocates reconcile-first,
/// so every typed document of this tree owes a claim.
fn claims_over(index: &headwater_graph::index::Index) -> headwater_check::claim::Claims {
    headwater_check::claim::Claims::of(
        index
            .typed
            .iter()
            .map(|node| headwater_check::claim::Claim {
                scheme: "decision_id".to_string(),
                id: node.id.clone(),
                claimant: node.path.clone(),
                special: false,
            })
            .collect(),
    )
}

/// The placeholder document, held twice: once against every check this engine
/// runs, and once against the sweep.
///
/// The first half is the finding HW-OBL-0113 recorded, and the rule that
/// discharged it: `scaffold.placeholder.unwritten` names the document once for
/// each of its two sections that still read `TODO write this section.` and
/// once for the summary that is still the scaffolder's prompt, and no other
/// rule names it. The second half is a judgment that no exact string reveals,
/// so the sweep still carries it.
#[test]
fn a_check_names_the_placeholder_document_and_the_sweep_still_does() {
    let placeholder = "corpus/0003-every-check-may-be-disabled-by-an-operator.md";
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let graph = fixture_graph(&root, &taken);
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let relations = Declarations::read(&root).expect("the declarations read");
    let register = Register::read(&root).expect("the register reads");
    let shape = Shape::read(&root).expect("the shape reads");
    let config = Config::default();
    let run = headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: LOCK,
            taxonomy: &taxonomy,
            shape: &shape,
            relations: &relations,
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
            source: "engine/crates/sweep/fixtures/sweep.taxonomy.yml",
        },
        // A store that covers what this fixture tree already spent, because
        // the subject here is what a rule can read in a document's prose and
        // an unclaimed identifier is a fact about the tree instead. A run over
        // an empty store would name this document for the one reason that has
        // nothing to do with HW-OBL-0113.
        &claims_over(&graph.index),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    );

    // It is a classified document, so it was seen and it was checked. That is
    // the half that makes the silence a result rather than an omission.
    assert!(
        taken
            .rows
            .iter()
            .any(|row| row.path == placeholder
                && matches!(row.outcome, census::Outcome::Typed { .. })),
        "the placeholder document is not classified, so this test proves nothing"
    );
    let named: Vec<&str> = run
        .findings
        .iter()
        .filter(|finding| finding.path == placeholder)
        .map(|finding| finding.rule)
        .collect();
    assert_eq!(
        named, ["scaffold.placeholder.unwritten"; 3],
        "the placeholder document is not named once per section prompt and \
         once for the summary prompt, and by nothing else"
    );

    let report = report_of(&returned());
    let seen: Vec<&str> = report
        .verified
        .iter()
        .filter(|verified| verified.finding.path == placeholder)
        .map(|verified| verified.finding.rule)
        .collect();
    assert_eq!(
        seen,
        ["sweep.unwritten_section"],
        "the sweep no longer carries a finding about the document every check passes"
    );
}

// --- what the intake refuses ------------------------------------------------

#[test]
fn a_quotation_the_document_does_not_hold_is_refused() {
    let report = report_of(&returned());
    let refused: Vec<String> = report
        .rejected
        .iter()
        .map(|rejected| rejected.reason.to_string())
        .collect();
    assert!(
        refused
            .iter()
            .any(|reason| reason.contains("does not hold the quotation")),
        "a fabricated quotation reached a reader: {refused:?}"
    );
}

#[test]
fn a_finding_that_restates_a_declared_edge_is_refused() {
    let report = report_of(&returned());
    assert!(
        report
            .rejected
            .iter()
            .any(|rejected| rejected.reason.to_string().contains("already declared")),
        "a restatement of the graph reached a reader"
    );
}

#[test]
fn a_path_that_is_not_a_classified_document_is_refused() {
    let report = report_of(&returned());
    assert!(
        report.rejected.iter().any(|rejected| rejected
            .reason
            .to_string()
            .contains("is not a classified document")),
        "a finding about a document nobody governs reached a reader"
    );
}

#[test]
fn a_class_this_sweep_does_not_carry_is_refused() {
    let report = report_of(&returned());
    assert!(
        report
            .rejected
            .iter()
            .any(|rejected| rejected.reason.to_string().contains("is not a class")),
        "a finding of an invented class reached a reader"
    );
}

#[test]
fn a_file_planned_against_another_taxonomy_reports_nothing() {
    let source = returned().replace("taxonomy: sha256:fixture", "taxonomy: sha256:another");
    let report = report_of(&source);
    assert!(report.verified.is_empty());
    assert!(
        matches!(
            report.refusal,
            Some(headwater_sweep::Refusal::TaxonomyMoved { .. })
        ),
        "a sweep of one taxonomy was read back against a second"
    );
}

#[test]
fn a_file_that_is_not_yaml_refuses_itself_and_never_the_process() {
    let report = report_of("findings: [\n  - class: undeclared_conflict\n");
    assert!(report.verified.is_empty());
    assert!(report.refusal.is_some());
}

// --- what the intake refuses about a proposal -------------------------------
//
// A proposal is the one thing a sweep prints that a person is told to paste
// into their own front matter, and until this section existed the whole
// explicit-proposal path had no case anywhere in the workspace. The one
// proposal in `return.yml` is a carried one whose first named document happens
// to be its own source, so nothing here could tell a printer that reads the
// proposal from one that reads the document list.

fn proposal(relation: &str, from: &str, to: &str) -> String {
    format!("      relation: {relation}\n      from: {from}\n      to: {to}\n")
}

fn refusals(report: &Report) -> Vec<String> {
    report
        .rejected
        .iter()
        .map(|rejected| rejected.reason.to_string())
        .collect()
}

/// The decisive case, and the reason it names three documents.
///
/// A finding may compare three documents and propose an edge between two of
/// them. The line that tells a person where to write the front matter then has
/// to name the source of the proposed edge, and the first path the finding
/// names is a different document. Before this, the printer read
/// `documents[0]`, so the report stated the edge on one line and named a
/// document outside it on the next.
#[test]
fn the_document_told_to_declare_an_edge_is_its_source_and_not_the_first_path_named() {
    let source = returned_with(
        &[THIRD, FIRST, SECOND],
        &proposal("conflicts_with", "DR-SWP-0001", "DR-SWP-0002"),
    );
    let report = report_of(&source);
    assert_eq!(
        report.verified.len(),
        1,
        "the finding did not carry: {:?}",
        refusals(&report)
    );
    let rendered = report.render(ColorMode::Plain);
    assert!(
        rendered.contains(&format!("in the front matter of {FIRST}:")),
        "the report tells a person to write the edge somewhere else:\n{rendered}"
    );
    assert!(
        !rendered.contains(&format!("in the front matter of {THIRD}:")),
        "the report names a document that is neither end of the edge:\n{rendered}"
    );
    assert_eq!(
        report.verified[0]
            .proposal
            .as_ref()
            .map(|found| found.path.as_str()),
        Some(FIRST)
    );
}

#[test]
fn a_proposal_the_relation_does_not_admit_at_an_end_is_refused() {
    let source = returned_with(
        &[FIRST, SECOND],
        &proposal("annotates", "DR-SWP-0001", "DR-SWP-0002"),
    );
    let report = report_of(&source);
    assert!(
        report.verified.is_empty(),
        "an illegal edge reached a reader"
    );
    let refused = refusals(&report);
    assert!(
        refused.iter().any(|reason| reason
            == "`annotates` admits `note` at the `from` end, and `DR-SWP-0001` there has the \
                kind `decision_record`"),
        "the endpoint refusal did not fire: {refused:?}"
    );
}

/// The same pair of documents, under the relation's inverse name.
///
/// `annotates` admits `note` at its `from` end and `decision_record` at its
/// `to` end. A proposal written as `annotated_by` puts its own `from` at the
/// declared `to` end, so the offending end is the other one. An intake that
/// discards the direction refuses this too, and names the wrong end while it
/// does.
#[test]
fn a_proposal_under_an_inverse_name_reads_the_ends_the_other_way_round() {
    let source = returned_with(
        &[FIRST, SECOND],
        &proposal("annotated_by", "DR-SWP-0001", "DR-SWP-0002"),
    );
    let report = report_of(&source);
    assert!(
        report.verified.is_empty(),
        "an illegal edge reached a reader"
    );
    let refused = refusals(&report);
    assert!(
        refused.iter().any(|reason| reason
            == "`annotated_by` admits `note` at the `to` end, and `DR-SWP-0002` there has the \
                kind `decision_record`"),
        "the refusal names the end the declared direction would have named: {refused:?}"
    );
}

#[test]
fn a_proposal_from_a_document_to_itself_is_refused() {
    let source = returned_with(
        &[FIRST, SECOND],
        &proposal("conflicts_with", "DR-SWP-0001", "DR-SWP-0001"),
    );
    let report = report_of(&source);
    assert!(report.verified.is_empty(), "a self-edge reached a reader");
    let refused = refusals(&report);
    assert!(
        refused
            .iter()
            .any(|reason| reason.contains("to itself, and a document declares nothing")),
        "the self-edge refusal did not fire: {refused:?}"
    );
}

/// Novelty, read backwards.
///
/// `conflicts_with` is its own inverse, and the corpus declares
/// `DR-SWP-0004 conflicts_with DR-SWP-0005`. So the same edge proposed the
/// other way round is the same edge, and a report that carried it would tell a
/// person to declare what their own front matter already says. The finding
/// names two other documents here, because the class-implied novelty test
/// already reads both orders over the pair a finding names and this test is
/// about the explicit proposal.
#[test]
fn a_proposal_that_reverses_a_declared_symmetric_edge_is_refused() {
    let source = returned_with(
        &[FIRST, SECOND],
        &proposal("conflicts_with", "DR-SWP-0005", "DR-SWP-0004"),
    );
    let report = report_of(&source);
    assert!(
        report.verified.is_empty(),
        "a restatement of a declared symmetric edge reached a reader"
    );
    let refused = refusals(&report);
    assert!(
        refused
            .iter()
            .any(|reason| reason.contains("is already declared, so this restates the graph")),
        "the symmetric novelty refusal did not fire: {refused:?}"
    );
}

/// The other direction, which is the half a refusal that never fires looks
/// exactly like.
///
/// A legal proposal between two documents the relation admits still carries,
/// and the recorded return file's one proposal is still one of them.
#[test]
fn a_legal_proposal_still_carries() {
    let source = returned_with(
        &[FIRST, SECOND],
        &proposal("conflicts_with", "DR-SWP-0001", "DR-SWP-0002"),
    );
    let report = report_of(&source);
    assert_eq!(
        report.rejected.len(),
        0,
        "a legal proposal was refused: {:?}",
        refusals(&report)
    );
    assert_eq!(report.verified.len(), 1);

    let recorded = report_of(&returned());
    let carried = recorded
        .verified
        .iter()
        .filter(|verified| verified.proposal.is_some())
        .count();
    assert_eq!(
        carried, 2,
        "the recorded return file no longer carries both of its proposals: one under a symmetric \
         relation and one under a relation that requires both ends"
    );
    assert!(
        !refusals(&recorded)
            .iter()
            .any(|reason| reason.contains("admits") || reason.contains("to itself")),
        "a new refusal now fires on the recorded file: {:?}",
        refusals(&recorded)
    );
}

// --- the quotation match ----------------------------------------------------

#[test]
fn a_quotation_matches_across_a_line_break_and_a_paragraph_break() {
    let source = "One line.\nA second line.\n\nA third, after a blank.\n";
    assert_eq!(
        headwater_sweep::intake::locate(source, "One line. A second line."),
        Some(1)
    );
    assert_eq!(
        headwater_sweep::intake::locate(source, "A second line. A third, after a blank."),
        Some(2)
    );
    assert_eq!(
        headwater_sweep::intake::locate(source, "A fourth line."),
        None
    );
}

#[test]
fn a_paraphrase_is_not_a_quotation() {
    let source = "The cache is keyed on the lock digest.\n";
    assert_eq!(
        headwater_sweep::intake::locate(source, "The cache is keyed on the lock's digest."),
        None
    );
}

// --- the round trip: what a person gets after pasting what the report printed

/// Every front-matter block the report told a reader to write, in order.
///
/// The report prints a block as four lines: one that names a document and ends
/// in a colon, then `relations:`, then the relation name, then one list entry.
/// This reads them back out of the rendered text rather than out of the
/// [`headwater_sweep::intake::Proposal`], because what a person applies is the
/// text. A block whose relation name or path the printer got wrong is a block
/// that lands in the wrong file or declares the wrong edge, and reading the
/// struct instead would agree with the printer about both.
fn blocks_of(rendered: &str) -> Vec<Block> {
    const MARKER: &str = "in the front matter of ";
    let lines: Vec<&str> = rendered.lines().collect();
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(rest) = line.split_once(MARKER) else {
            continue;
        };
        let path = rest.1.strip_suffix(':').unwrap_or_else(|| {
            panic!("the line naming a document does not end in a colon: {line}")
        });
        let read = |offset: usize| -> &str {
            lines
                .get(index + offset)
                .unwrap_or_else(|| panic!("the block after {path} is cut short"))
                .trim()
        };
        assert_eq!(read(1), "relations:", "the block under {path} is not one");
        found.push(Block {
            path: path.to_string(),
            relation: read(2)
                .strip_suffix(':')
                .expect("the relation name ends in a colon")
                .to_string(),
            id: read(3)
                .strip_prefix("- ")
                .expect("the entry is a list item")
                .to_string(),
        });
    }
    found
}

/// One block, as a reader would paste it.
#[derive(Debug)]
struct Block {
    path: String,
    relation: String,
    id: String,
}

/// A directory under the temporary directory that is removed when this value
/// is dropped, so a case that fails an assertion leaves nothing behind (#1158).
struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::path::Path> for Scratch {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for Scratch {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

/// A copy of the fixture corpus, under a directory named for the case.
///
/// Named for the case rather than for the process, because `cargo` runs the
/// cases of one target as threads of one process and a directory keyed on the
/// pid alone is shared between them.
fn scratch(case: &str) -> Scratch {
    let dir = Scratch(
        std::env::temp_dir().join(format!("headwater-sweep-{case}-{}", std::process::id())),
    );
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("corpus")).expect("the scratch corpus");
    for entry in std::fs::read_dir(fixtures_dir().join("corpus")).expect("the fixture corpus") {
        let entry = entry.expect("a corpus entry");
        std::fs::copy(entry.path(), dir.join("corpus").join(entry.file_name()))
            .expect("a document copies into the scratch corpus");
    }
    dir
}

/// Paste one block into the front matter of the document it names.
///
/// The report indents a block for display, so a reader dedents it. Where the
/// document already carries a `relations:` key the entry joins that mapping,
/// and where it carries none the whole key is written before the closing
/// fence. Both are what a person does by hand, and neither is a splicer this
/// engine ships.
fn paste(dir: &Path, block: &Block) {
    let file = dir.join(&block.path);
    let source =
        std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let mut lines: Vec<String> = source.lines().map(str::to_string).collect();
    let entry = vec![
        format!("  {}:", block.relation),
        format!("    - {}", block.id),
    ];
    let close = lines
        .iter()
        .skip(1)
        .position(|line| line == "---")
        .expect("the front matter closes")
        + 1;
    let at = match lines[..close].iter().position(|line| line == "relations:") {
        Some(index) => index + 1,
        None => {
            lines.insert(close, "relations:".to_string());
            close + 1
        }
    };
    for (offset, written) in entry.into_iter().enumerate() {
        lines.insert(at + offset, written);
    }
    std::fs::write(&file, lines.join("\n") + "\n").expect("the pasted document writes");
}

/// Every `relation.reciprocity.missing` this check layer reports over a tree.
///
/// The whole layer runs and the findings are filtered by rule, because the
/// question is what a reader's own gate says after the paste and their gate
/// runs every rule. Other findings are the fixture corpus being a fixture and
/// are not this case's subject.
fn reciprocity_over(dir: &Path) -> Vec<String> {
    let root = taxonomy_map();
    let corpus = Corpus::new(dir, "corpus");
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let taken = census::take(&corpus, &taxonomy);
    let relations = Declarations::read(&root).expect("the declarations read");
    let config = Config::default();
    let graph = Graph::build(
        &taken,
        &relations,
        &Resolvers::over(&corpus),
        &corpus,
        &config,
    );
    let register = Register::read(&root).expect("the register reads");
    let shape = Shape::read(&root).expect("the shape reads");
    let run = headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: LOCK,
            taxonomy: &taxonomy,
            shape: &shape,
            relations: &relations,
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
            source: "engine/crates/sweep/fixtures/sweep.taxonomy.yml",
        },
        &claims_over(&graph.index),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    );
    run.findings
        .iter()
        .filter(|finding| finding.rule == "relation.reciprocity.missing")
        .map(|finding| format!("{}: {}", finding.path, finding.message))
        .collect()
}

/// Render a report for one proposal, and return the blocks it printed.
fn blocks_for(relation: &str, from: &str, to: &str) -> Vec<Block> {
    let source = returned_with(&[FIRST, SECOND], &proposal(relation, from, to));
    let report = report_of(&source);
    assert_eq!(
        report.verified.len(),
        1,
        "the finding did not carry: {:?}",
        refusals(&report)
    );
    blocks_of(&report.render(ColorMode::Plain))
}

/// The case this whole section exists for, in the direction the relation
/// declares.
///
/// A reader pastes what the report printed and runs their own commit gate. The
/// assertion is the pair: the first block alone leaves an error, and every
/// block the report printed leaves none. The first half is what makes the
/// second one evidence — a run that reported zero because the rule never
/// instantiated would report zero for both.
#[test]
fn every_block_the_report_prints_for_a_required_relation_leaves_a_passing_corpus() {
    let blocks = blocks_for("supersedes", "DR-SWP-0001", "DR-SWP-0002");
    assert_eq!(
        blocks.len(),
        2,
        "a relation that requires both ends printed {} block(s): {blocks:?}",
        blocks.len()
    );

    let half = scratch("required-half");
    paste(&half, &blocks[0]);
    let owed = reciprocity_over(&half);
    assert_eq!(
        owed.len(),
        1,
        "the first block alone left no reciprocity finding, so this case proves nothing: {owed:?}"
    );

    let both = scratch("required-both");
    for block in &blocks {
        paste(&both, block);
    }
    let after = reciprocity_over(&both);
    assert!(
        after.is_empty(),
        "pasting what the report printed leaves a corpus the gate refuses: {after:?}"
    );
}

/// The same relation reached under its inverse name.
///
/// `superseded_by` is a name no `relations:` map declares, so the intake
/// resolves it through the inverse and the proposal's `from` sits at the
/// relation's `to` end. The owed name is then the declared one rather than the
/// inverse one, and a printer that reads `relation.inverse` in both directions
/// prints `superseded_by` twice. Five of the seventeen names this repository's
/// own taxonomy resolves are reachable only this way.
#[test]
fn the_same_holds_for_a_proposal_written_under_the_inverse_name() {
    let blocks = blocks_for("superseded_by", "DR-SWP-0001", "DR-SWP-0002");
    assert_eq!(blocks.len(), 2, "the inverse direction printed {blocks:?}");
    assert_eq!(
        blocks[0].relation, "superseded_by",
        "the printed half is not the name the finding wrote: {blocks:?}"
    );
    assert_eq!(
        blocks[1].relation, "supersedes",
        "the owed half is not the declared name: {blocks:?}"
    );

    let half = scratch("inverse-half");
    paste(&half, &blocks[0]);
    assert_eq!(
        reciprocity_over(&half).len(),
        1,
        "the first block alone left no reciprocity finding, so this case proves nothing"
    );

    let both = scratch("inverse-both");
    for block in &blocks {
        paste(&both, block);
    }
    let after = reciprocity_over(&both);
    assert!(
        after.is_empty(),
        "pasting what the report printed leaves a corpus the gate refuses: {after:?}"
    );
}

/// The two relations that owe nothing, which is what stops the second block
/// from being unconditional.
///
/// `conflicts_with` is symmetric and `records` declares no reciprocity. A
/// second block under either one would tell a person to declare an edge their
/// taxonomy never asked for, and the assertion is the count and the absence of
/// the second path rather than the text of the first.
#[test]
fn a_relation_that_requires_one_end_prints_one_block_and_one_path() {
    for relation in ["conflicts_with", "records"] {
        let source = returned_with(
            &[FIRST, SECOND],
            &proposal(relation, "DR-SWP-0001", "DR-SWP-0002"),
        );
        let report = report_of(&source);
        assert_eq!(
            report.verified.len(),
            1,
            "`{relation}` did not carry: {:?}",
            refusals(&report)
        );
        let blocks = blocks_of(&report.render(ColorMode::Plain));
        assert_eq!(
            blocks.len(),
            1,
            "`{relation}` requires one end and printed {blocks:?}"
        );
        assert_eq!(blocks[0].path, FIRST);
        assert!(
            report.verified[0]
                .proposal
                .as_ref()
                .expect("the proposal carried")
                .owed
                .is_none(),
            "`{relation}` requires one end and the intake recorded a second half"
        );
        let rendered = report.render(ColorMode::Plain);
        assert!(
            !rendered.contains(&format!("in the front matter of {SECOND}:")),
            "the report tells a person to write in the far document, and `{relation}` owes it \
             nothing:\n{rendered}"
        );
    }
}

// --- what a control cannot say about a sweep --------------------------------

/// The discharge of
/// [HW-OBL-0114](../../../../docs/obligations/0114-a-control-that-names-a-sweep-marks-its-obligation-verified-with-nothing-run.md),
/// by the same mechanism [#934](https://github.com/headwater-ai/headwater/issues/934)
/// built: [`crate::observation`].
///
/// `sweep.taxonomy.yml` declares one coherence obligation and one control whose
/// mechanism is `sweep:undeclared_conflict`. The engine reads two mechanism
/// prefixes and this is neither, so the register calls the control external.
/// Before #934 that alone discharged the obligation, with no sweep having run
/// and none reachable from a run of the checks. Now the control also needs a
/// committed observation naming it, which nothing here writes, so the
/// obligation reads unobserved rather than verified — the second of the three
/// answers HW-OBL-0114 named.
#[test]
fn a_control_that_names_a_sweep_discharges_nothing_with_no_observation() {
    let root = taxonomy_map();
    let register = Register::read(&root).expect("the register reads");
    let projection = headwater_check::register::Projection::of(
        &register,
        &headwater_check::Observations::empty(),
    );
    let disposed = projection
        .obligations
        .iter()
        .find(|disposed| disposed.id == "OB-SWP-1")
        .expect("the coherence obligation");
    assert!(
        !disposed.discharged(),
        "an external control with no committed observation should discharge nothing"
    );
    assert_eq!(
        disposed.unobserved,
        vec!["CT-SWP-1".to_string()],
        "the sweep control is external and unobserved, not unimplemented"
    );
    assert!(
        disposed.unimplemented.is_empty(),
        "a `sweep:` mechanism is external, not a `check:`/`phase:` name the engine fails to \
         recognize"
    );
}

// --- the governs reading: a document against the code it governs (#2021) -----
//
// `fixtures/governs/` is its own corpus under its own taxonomy, for the reason
// `governs.taxonomy.yml` gives. Four governs edges reach a code file, and one
// of them is suspect: its `verified_revision` is not the digest of the file.
// One of the four is a single anchor over two files. A
// `traces_to` edge reaches a code file too, an `oversees` edge of the
// governance family reaches a document,
// and `src/orphan.txt` is the target of nothing. None of those three is a pair.

const SUSPECT: &str = "src/cache.txt";

fn governs_root() -> PathBuf {
    fixtures_dir().join("governs")
}

fn pairs_over(sample: usize, seed: Option<&str>) -> headwater_sweep::governs::Pairs {
    pairs_in("governs", "", sample, seed)
}

/// The pairs of one fixture corpus under `governs.taxonomy.yml`.
fn pairs_in(
    dir: &str,
    under: &str,
    sample: usize,
    seed: Option<&str>,
) -> headwater_sweep::governs::Pairs {
    let corpus = Corpus::new(fixtures_dir().join(dir), "docs");
    let root = load_map(&fixtures_dir().join("governs.taxonomy.yml"));
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let taken = census::take(&corpus, &taxonomy);
    let declarations = Declarations::read(&root).expect("the declarations read");
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &Config::default(),
    );
    headwater_sweep::governs::Pairs::over(
        &headwater_sweep::governs::Inputs {
            census: &taken,
            graph: &graph,
            config: &Config::default(),
            relations: &declarations,
            lock: LOCK,
        },
        under,
        sample,
        seed,
    )
}

fn targets(pairs: &headwater_sweep::governs::Pairs) -> Vec<String> {
    pairs
        .listed
        .iter()
        .map(|pair| pair.target.clone())
        .collect()
}

/// The decisive case. A budget of one is spent on the edge that went stale,
/// and never on a fresh pair, which is the reading the issue exists to buy.
#[test]
fn a_sample_of_one_lists_the_suspect_edge_and_nothing_else() {
    let pairs = pairs_over(1, None);
    assert_eq!(targets(&pairs), vec![SUSPECT.to_string()]);
    let pair = &pairs.listed[0];
    assert!(pair.suspect, "the one pair listed is the suspect one");
    assert_eq!(pair.document, "docs/0001-the-cache.md");
    assert_eq!(pair.id.as_deref(), Some("GV-SWP-0001"));
    assert_eq!(pair.verified.as_deref(), Some("sha256:0"));
    let current = headwater_graph::anchors::tree_revision(&governs_root(), &[SUSPECT.to_string()]);
    assert!(
        current.is_some(),
        "source-tree states a revision for one file"
    );
    assert_eq!(
        pair.target_revision, current,
        "the current revision is the one source-tree states for the governed bytes"
    );
    assert!(
        pair.document_revision.starts_with("sha256:"),
        "the document revision is the body digest: {}",
        pair.document_revision
    );
    assert_eq!(
        (pairs.suspect, pairs.eligible),
        (1, 3),
        "one suspect pair, three others"
    );
}

#[test]
fn a_sample_of_four_lists_the_suspect_edge_first_and_no_other_target() {
    let pairs = pairs_over(4, None);
    let listed = targets(&pairs);
    assert_eq!(listed.len(), 4, "{listed:?}");
    assert_eq!(listed[0], SUSPECT, "the suspect pair comes first");
    let mut rest = listed[1..].to_vec();
    rest.sort();
    assert_eq!(
        rest,
        vec![
            "src/report.txt",
            "src/report.txt, src/walk.txt",
            "src/walk.txt"
        ],
        "an anchor over two files is named by its patterns, not its encoded identity"
    );
    let text = pairs.render(ColorMode::Plain);
    for absent in ["src/orphan.txt", "src/traced.txt", "governs GV-SWP-0001"] {
        assert!(
            !text.contains(absent),
            "{absent} is not the target of a governs edge to an anchor"
        );
    }
    assert!(pairs.listed[1..].iter().all(|pair| !pair.suspect));
}

#[test]
fn a_sample_smaller_than_the_suspect_pairs_drops_no_suspect_pair() {
    let pairs = pairs_over(0, None);
    assert_eq!(targets(&pairs), vec![SUSPECT.to_string()]);
    let text = pairs.render(ColorMode::Plain);
    assert!(text.contains("1 of the 1 suspect pairs"), "{text}");
    assert!(text.contains("0 of the 3 other pairs"), "{text}");
}

#[test]
fn one_seed_gives_the_same_bytes_and_another_seed_gives_another_order() {
    let first = pairs_over(4, Some("one seed")).render(ColorMode::Plain);
    assert_eq!(
        first,
        pairs_over(4, Some("one seed")).render(ColorMode::Plain)
    );
    assert_eq!(
        pairs_over(4, None).render(ColorMode::Plain),
        pairs_over(4, Some(LOCK)).render(ColorMode::Plain),
        "the seed defaults to the digest of the lock"
    );
    let order = targets(&pairs_over(4, Some("one seed")));
    let other = (0..64)
        .map(|n| format!("seed {n}"))
        .find(|seed| targets(&pairs_over(4, Some(seed))) != order)
        .expect("some seed of 64 orders the three sampled pairs another way");
    let moved = pairs_over(4, Some(&other));
    assert_eq!(
        targets(&moved)[0],
        SUSPECT,
        "a seed never moves a suspect pair"
    );
    assert!(moved
        .render(ColorMode::Plain)
        .contains(&format!("seed: {other}")));
}

#[test]
fn the_governs_briefing_over_the_fixture_corpus_is_recorded() {
    compare(
        &fixtures_dir().join("governs.txt"),
        &pairs_over(4, None).render(ColorMode::Plain),
    );
}

/// `governs-twice/` holds one document that declares one target twice, first
/// with no stamp and then with a stale one. The graph keeps the first edge of a
/// repeated triple and reports the second as a defect of the front matter, so
/// the sweep lists one pair, as fresh as the edge the graph kept. It reads the
/// graph's edge and never the front matter, which is what keeps it in step with
/// `relation.target.suspect`.
#[test]
fn one_target_declared_twice_is_the_one_pair_the_graph_keeps() {
    let pairs = pairs_in("governs-twice", "", 20, None);
    let mut listed = targets(&pairs);
    listed.sort();
    assert_eq!(listed, vec!["src/other.txt", "src/twice.txt"]);
    assert_eq!((pairs.suspect, pairs.eligible), (0, 2));
    assert!(pairs.listed.iter().all(|pair| pair.verified.is_none()));
}

/// `--under` bounds the pairs and every count the briefing states.
#[test]
fn a_slice_under_one_document_lists_its_pairs_and_counts_only_them() {
    let pairs = pairs_in("governs-twice", "docs/0002-other.md", 20, None);
    assert_eq!(targets(&pairs), vec!["src/other.txt".to_string()]);
    assert_eq!((pairs.suspect, pairs.eligible), (0, 1));
    let text = pairs.render(ColorMode::Plain);
    assert!(
        text.contains("1 pairs listed of the 1 governs edges"),
        "{text}"
    );
    assert!(text.contains("slice: docs/0002-other.md"), "{text}");
}

// --- readings: the report half of the governs briefing (#2021, slice 2) -----
//
// Every reading below copies its revisions from the briefing over the same
// tree, as an agent does, so a case differs from a confirmed reading in the
// one field it breaks and in nothing else.

/// The report of one return file over one governs fixture corpus.
fn governs_report_in(dir: &str, source: &str) -> Report {
    let root = load_map(&fixtures_dir().join("governs.taxonomy.yml"));
    governs_report_over(dir, &root, source)
}

fn governs_report_over(dir: &str, root: &Mapping, source: &str) -> Report {
    let root = root.clone();
    let base = fixtures_dir().join(dir);
    let corpus = Corpus::new(base.clone(), "docs");
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let taken = census::take(&corpus, &taxonomy);
    let declarations = Declarations::read(&root).expect("the declarations read");
    let shape = Shape::read(&root).expect("the shape reads");
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &Config::default(),
    );
    let tree = Tree {
        root: &base,
        census: &taken,
        graph: &graph,
        relations: &declarations,
        shape: &shape,
        lock: LOCK,
    };
    Report::read(source, &tree)
}

fn governs_report(source: &str) -> Report {
    governs_report_in("governs", source)
}

/// The listed pair of the governs corpus whose target is `target`.
fn pair_of(target: &str) -> headwater_sweep::governs::Pair {
    pair_in("governs", target)
}

fn pair_in(dir: &str, target: &str) -> headwater_sweep::governs::Pair {
    pairs_in(dir, "", 20, None)
        .listed
        .into_iter()
        .find(|pair| pair.target == target)
        .unwrap_or_else(|| panic!("{target} is a listed pair of {dir}"))
}

/// One reading as YAML, with each field given. `None` leaves a field out.
struct Read<'a> {
    document: Option<&'a str>,
    target: Option<&'a str>,
    document_revision: Option<&'a str>,
    target_revision: Option<&'a str>,
    verdict: Option<&'a str>,
    sentence: Option<&'a str>,
    code: Option<&'a str>,
    owner: Option<&'a str>,
    /// YAML written as it stands under the reading, for a value that a
    /// quoted scalar cannot carry, such as `owner: [a]`.
    raw: Option<&'a str>,
}

impl Read<'_> {
    fn yaml(&self) -> String {
        let mut out = String::new();
        let mut first = true;
        for (key, value) in [
            ("document", self.document),
            ("target", self.target),
            ("document_revision", self.document_revision),
            ("target_revision", self.target_revision),
            ("verdict", self.verdict),
            ("sentence", self.sentence),
            ("code", self.code),
            ("owner", self.owner),
        ] {
            let Some(value) = value else { continue };
            let lead = if first { "  - " } else { "    " };
            first = false;
            out.push_str(&format!("{lead}{key}: \"{value}\"\n"));
        }
        if let Some(raw) = self.raw {
            out.push_str(&format!("    {raw}\n"));
        }
        out
    }
}

/// A well-formed reading of a listed pair, which each case then breaks.
fn read_of<'a>(pair: &'a headwater_sweep::governs::Pair, sentence: &'a str) -> Read<'a> {
    Read {
        document: Some(&pair.document),
        target: Some(&pair.target),
        document_revision: Some(&pair.document_revision),
        target_revision: Some(pair.target_revision.as_deref().unwrap_or("none")),
        verdict: Some("agrees"),
        sentence: Some(sentence),
        code: None,
        owner: None,
        raw: None,
    }
}

fn readings_file(items: &[Read<'_>]) -> String {
    let mut out =
        format!("taxonomy: {LOCK}\nslice: .\nseed: {LOCK}\ndepth: every_claim\nreadings:\n");
    for item in items {
        out.push_str(&item.yaml());
    }
    out
}

const REPORT_DOC: &str = "docs/0002-the-report.md";
const REPORT_SENTENCE: &str = "The report prints one line for each finding.";

fn reading_refusals(report: &Report) -> Vec<String> {
    report
        .readings
        .as_ref()
        .expect("the file carries readings")
        .rejected
        .iter()
        .map(|rejected| rejected.reason.to_string())
        .collect()
}

/// The positive direction. A reading that copies its pair, a sentence of the
/// document and a line of the file is confirmed, and every field reaches the
/// report.
#[test]
fn a_reading_that_copies_its_pair_is_confirmed() {
    let pair = pair_of("src/report.txt");
    let mut read = read_of(&pair, REPORT_SENTENCE);
    read.code = Some("the report prints one line per finding");
    let report = governs_report(&readings_file(&[read]));
    assert!(report.refusal.is_none(), "{:?}", report.refusal);
    let readings = report.readings.as_ref().expect("the file carries readings");
    assert_eq!(reading_refusals(&report), Vec::<String>::new());
    assert_eq!((readings.read, readings.confirmed.len()), (1, 1));
    let confirmed = &readings.confirmed[0];
    assert_eq!(confirmed.document, REPORT_DOC);
    assert_eq!(confirmed.target, "src/report.txt");
    assert_eq!(confirmed.document_revision, pair.document_revision);
    assert_eq!(
        Some(confirmed.target_revision.as_str()),
        pair.target_revision.as_deref()
    );
    assert_eq!(confirmed.verdict, Verdict::Agrees);
    assert_eq!(confirmed.sentence.path, REPORT_DOC);
    assert_eq!(confirmed.sentence.line, 15, "the line the sentence is on");
    let code = confirmed.code.as_ref().expect("the excerpt is located");
    assert_eq!((code.path.as_str(), code.line), ("src/report.txt", 1));
    let text = report.render(ColorMode::Plain);
    assert!(
        text.contains("- docs/0002-the-report.md governs src/report.txt: agrees"),
        "{text}"
    );
    assert!(
        text.contains(
            "1 of 1 readings confirmed: 1 agrees, 0 disagrees, 0 cannot_tell. 0 refused."
        ),
        "{text}"
    );
    assert!(
        !text.contains("carried"),
        "a file of readings alone gets no count of findings: {text}"
    );
}

/// The negative direction, one case per test a reading can fail, each with a
/// named reason. A refused reading never refuses the file.
#[test]
fn each_broken_field_of_a_reading_is_refused_with_its_reason() {
    let report_pair = pair_of("src/report.txt");
    let suspect = pair_of(SUSPECT);
    let cases: Vec<(&str, Read<'_>, &str)> = vec![
        (
            "an edge of another family to a code file",
            Read {
                target: Some("src/traced.txt"),
                ..read_of(&suspect, "The cache keeps one entry for each path.")
            },
            "`docs/0001-the-cache.md` declares no edge of the governance family to the anchor \
             `src/traced.txt`",
        ),
        (
            "a code file this document governs nothing in",
            Read {
                target: Some("src/cache.txt"),
                ..read_of(&report_pair, REPORT_SENTENCE)
            },
            "`docs/0002-the-report.md` declares no edge of the governance family to the anchor \
             `src/cache.txt`",
        ),
        (
            "a governance edge that ends at a document",
            Read {
                target: Some("GV-SWP-0001"),
                ..read_of(&report_pair, REPORT_SENTENCE)
            },
            "to the anchor `GV-SWP-0001`, so the two are not a pair of this graph",
        ),
        (
            "a stale document revision",
            Read {
                document_revision: Some("sha256:0"),
                ..read_of(&report_pair, REPORT_SENTENCE)
            },
            "it was read against the document at sha256:0, and the document is at sha256:",
        ),
        (
            "the recorded revision of a suspect pair in place of the current one",
            Read {
                target_revision: Some("sha256:0"),
                ..read_of(&suspect, "The cache keeps one entry for each path.")
            },
            "it was read against the target at sha256:0, and the target is at sha256:",
        ),
        (
            "a sentence the document does not hold",
            read_of(&report_pair, "The report prints a line for every finding."),
            "`docs/0002-the-report.md` does not hold the quotation \"The report prints a line for \
             every finding.\"",
        ),
        (
            "an unknown verdict",
            Read {
                verdict: Some("mostly_agrees"),
                ..read_of(&report_pair, REPORT_SENTENCE)
            },
            "`mostly_agrees` is not a verdict of a reading. The verdicts are: agrees, disagrees, \
             cannot_tell",
        ),
        (
            "an excerpt copied from a file the target does not cover",
            Read {
                code: Some("the walk skips every excluded path"),
                ..read_of(&report_pair, REPORT_SENTENCE)
            },
            "no file that `src/report.txt` covers holds the excerpt \"the walk skips every \
             excluded path\"",
        ),
        (
            "a missing sentence",
            Read {
                sentence: None,
                ..read_of(&report_pair, REPORT_SENTENCE)
            },
            "it carries no sentence",
        ),
        (
            "a path that is not a classified document",
            Read {
                document: Some("src/report.txt"),
                ..read_of(&report_pair, REPORT_SENTENCE)
            },
            "`src/report.txt` is not a classified document of this corpus",
        ),
    ];
    for (case, read, reason) in cases {
        let report = governs_report(&readings_file(&[read]));
        assert!(report.refusal.is_none(), "{case}: {:?}", report.refusal);
        let refused = reading_refusals(&report);
        assert_eq!(refused.len(), 1, "{case}: {refused:?}");
        assert!(
            refused[0].contains(reason),
            "{case}: {:?} does not say {reason:?}",
            refused[0]
        );
        let text = report.render(ColorMode::Plain);
        assert!(text.contains("reading 1 (line 6): "), "{case}: {text}");
        assert!(text.contains("0 of 1 readings confirmed"), "{case}: {text}");
    }
}

/// An anchor over two files covers both, so an excerpt of either is in the
/// target and the report names the file it is in.
#[test]
fn an_excerpt_of_either_file_of_a_two_file_anchor_is_located_in_its_file() {
    let pair = pair_of("src/report.txt, src/walk.txt");
    let mut read = read_of(&pair, "The walk feeds the report.");
    read.code = Some("the walk skips every excluded path");
    read.verdict = Some("cannot_tell");
    let report = governs_report(&readings_file(&[read]));
    assert_eq!(reading_refusals(&report), Vec::<String>::new());
    let readings = report.readings.as_ref().expect("readings");
    let code = readings.confirmed[0].code.as_ref().expect("located");
    assert_eq!((code.path.as_str(), code.line), ("src/walk.txt", 1));
}

/// A target that names a region covers that region and nothing else of the
/// file: a line of another region, or outside every region, is refused.
#[test]
fn an_excerpt_is_located_in_the_region_the_target_names_and_nowhere_else() {
    let pair = pair_in("governs-shared", "src/regions.txt#one");
    let sentence = "The first region holds one line, and an excerpt from the second region is \
                    not an excerpt of this target.";
    let mut inside = read_of(&pair, sentence);
    inside.code = Some("the first region holds this line");
    let mut other = read_of(&pair, sentence);
    other.code = Some("the second region holds this line");
    let mut outside = read_of(&pair, sentence);
    outside.code = Some("a line outside every region");
    let report = governs_report_in("governs-shared", &readings_file(&[inside, other, outside]));
    let readings = report.readings.as_ref().expect("readings");
    assert_eq!(
        readings.confirmed.len(),
        1,
        "{:?}",
        reading_refusals(&report)
    );
    let code = readings.confirmed[0].code.as_ref().expect("located");
    assert_eq!(
        (code.path.as_str(), code.line),
        ("src/regions.txt", 3),
        "the line in the file, not in the region"
    );
    let refused = reading_refusals(&report);
    assert_eq!(refused.len(), 2, "{refused:?}");
    assert!(refused[0].contains("the second region holds this line"));
    assert!(refused[1].contains("a line outside every region"));
}

/// The gate in its third direction: a file that mixes confirmed and refused
/// readings keeps both, counts by verdict, and states the denominator.
#[test]
fn a_file_of_good_and_bad_readings_confirms_the_good_and_counts_by_verdict() {
    let report_pair = pair_of("src/report.txt");
    let suspect = pair_of(SUSPECT);
    let walk = pair_of("src/walk.txt");
    let mut disagrees = read_of(&suspect, "The cache keeps one entry for each path.");
    disagrees.verdict = Some("disagrees");
    disagrees.owner = Some("the cache team");
    let mut tell = read_of(&walk, "The cache keeps one entry for each path.");
    tell.verdict = Some("cannot_tell");
    let mut bad = read_of(&report_pair, REPORT_SENTENCE);
    bad.verdict = Some("yes");
    let report = governs_report(&readings_file(&[
        read_of(&report_pair, REPORT_SENTENCE),
        bad,
        disagrees,
        tell,
    ]));
    let readings = report.readings.as_ref().expect("readings");
    assert_eq!(
        (
            readings.read,
            readings.confirmed.len(),
            readings.rejected.len()
        ),
        (4, 3, 1)
    );
    assert_eq!(
        Verdict::ALL.map(|verdict| readings.count(verdict)),
        [1, 1, 1]
    );
    assert_eq!(readings.rejected[0].at, 2);
    let text = report.render(ColorMode::Plain);
    assert!(
        text.contains(
            "3 of 4 readings confirmed: 1 agrees, 1 disagrees, 1 cannot_tell. 1 refused."
        ),
        "{text}"
    );
    assert!(text.contains("1 of 4 readings did not reach you"), "{text}");
}

/// What a file must carry. Neither key refuses it whole, a `readings:` that is
/// not a sequence refuses it whole, and a file of findings alone carries no
/// readings part and a `null` readings member.
#[test]
fn a_file_carries_findings_or_readings_or_both_and_never_neither() {
    let neither = governs_report(&format!("taxonomy: {LOCK}\nslice: .\n"));
    assert_eq!(
        neither.refusal.map(|refusal| refusal.to_string()),
        Some("the file carries neither a `findings` key nor a `readings` key".to_string())
    );
    let scalar = governs_report(&format!("taxonomy: {LOCK}\nslice: .\nreadings: 3\n"));
    assert_eq!(
        scalar.refusal.map(|refusal| refusal.to_string()),
        Some("`readings` is not a sequence".to_string())
    );

    let findings = report_of(&returned());
    assert!(findings.readings.is_none());
    assert!(!findings.render(ColorMode::Plain).contains("## Readings"));
    assert!(headwater_sweep::json::render(&findings).contains("\"readings\": null"));

    let pair = pair_of("src/report.txt");
    let both = format!(
        "{}findings: []\n",
        readings_file(&[read_of(&pair, REPORT_SENTENCE)])
    );
    let both = governs_report(&both);
    let text = both.render(ColorMode::Plain);
    assert!(
        text.contains("0 carried, 0 refused, of 0 the file held"),
        "{text}"
    );
    assert!(text.contains("1 of 1 readings confirmed"), "{text}");
    let json = headwater_sweep::json::render(&both);
    assert!(json.contains("\"confirmed\": 1"), "{json}");
    assert!(json.contains("\"verdict\": \"agrees\""), "{json}");
}

/// A reading of the real briefing, recorded whole, in both vocabularies.
#[test]
fn the_report_of_readings_over_the_governs_corpus_is_recorded() {
    let report_pair = pair_of("src/report.txt");
    let suspect = pair_of(SUSPECT);
    let mut agrees = read_of(&report_pair, REPORT_SENTENCE);
    agrees.code = Some("the report prints one line per finding");
    let mut disagrees = read_of(&suspect, "The cache keeps one entry for each path.");
    disagrees.verdict = Some("disagrees");
    disagrees.owner = Some("the cache team");
    let mut stale = read_of(&suspect, "The cache keeps one entry for each path.");
    stale.target_revision = Some("sha256:0");
    let source = readings_file(&[agrees, disagrees, stale]);
    let report = governs_report(&source);
    compare(
        &fixtures_dir().join("governs-report.txt"),
        &report.render(ColorMode::Plain),
    );
    compare(
        &fixtures_dir().join("governs-report.json"),
        &headwater_sweep::json::render(&report),
    );
    assert_eq!(
        report.render(ColorMode::Plain),
        governs_report(&source).render(ColorMode::Plain),
        "one file over one tree is one set of bytes"
    );
}

/// The order key holds the document path. Two documents that govern one file
/// make two pairs with one target, and with the path out of the key their
/// digests would tie for every seed, so the order would never move. Some seed
/// puts each of the two first.
#[test]
fn two_pairs_with_one_target_are_ordered_by_the_seed_and_not_by_the_path() {
    let first_of = |seed: &str| {
        pairs_in("governs-shared", "", 20, Some(seed))
            .listed
            .iter()
            .find(|pair| pair.target == "src/shared.txt")
            .map(|pair| pair.document.clone())
            .expect("a shared pair")
    };
    let firsts: std::collections::BTreeSet<String> =
        (0..64).map(|n| first_of(&format!("seed {n}"))).collect();
    assert_eq!(
        firsts.into_iter().collect::<Vec<_>>(),
        vec!["docs/0001-first.md", "docs/0002-second.md"],
        "each document leads for some seed of 64"
    );
}

/// A seed is any text. One with a line break, a `: ` and text outside ASCII
/// gives one set of bytes each time, keeps the header to one line, and reads
/// back out of the skeleton as the same text, so the file an agent copies
/// still parses.
#[test]
fn a_seed_with_a_line_break_and_text_outside_ascii_reads_back_from_the_skeleton() {
    let seed = "zweite Zeile: \"früh\"\nund 二 \\ #";
    let one = pairs_over(4, Some(seed)).render(ColorMode::Plain);
    assert_eq!(one, pairs_over(4, Some(seed)).render(ColorMode::Plain));
    assert_ne!(
        targets(&pairs_over(4, Some(seed))),
        Vec::<String>::new(),
        "the seed orders the pairs"
    );
    let header = one
        .lines()
        .find(|line| line.starts_with("seed: "))
        .expect("a seed line");
    assert!(header.contains("früh") && header.contains("二"), "{header}");
    let skeleton = one
        .split("```yaml\n")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .expect("a skeleton");
    let loaded = headwater_yaml::load(skeleton).expect("the skeleton parses");
    let map = loaded.value.as_map().expect("a mapping");
    assert_eq!(
        map.get("seed")
            .and_then(|entry| entry.value.as_scalar())
            .map(|scalar| scalar.text.as_str()),
        Some(seed)
    );
    assert_eq!(
        pairs_over(4, None).render(ColorMode::Plain),
        pairs_over(4, Some(LOCK)).render(ColorMode::Plain),
        "a plain seed is written plain"
    );
}

/// An anchor with no revision. A literal that names a directory gets none from
/// `source-tree`, the briefing prints `none`, and a reading that copies `none`
/// as printed is confirmed. A reading that writes any other value for it is
/// read against another revision. On this repository, 3 of 439 pairs are like
/// this, one of them HW-DR-0067 against `.headwater/packages`.
#[test]
fn a_reading_of_an_anchor_with_no_revision_copies_none_and_is_confirmed() {
    let pair = pair_in("governs-shared", "src/sub");
    assert_eq!(pair.target_revision, None, "a directory has no revision");
    let briefing = pairs_in("governs-shared", "", 20, None).render(ColorMode::Plain);
    let listed = briefing
        .split("- docs/0001-first.md governs src/sub\n")
        .nth(1)
        .expect("the directory pair is listed");
    assert!(
        listed
            .lines()
            .take(4)
            .any(|line| line == "    target_revision: none"),
        "{briefing}"
    );

    let sentence = "It also governs the directory `src/sub`, and a directory has no revision, so \
                    the briefing prints `none` for that pair.";
    let copied = read_of(&pair, sentence);
    assert_eq!(copied.target_revision, Some("none"));
    let blank = Read {
        target_revision: Some("sha256:0"),
        ..read_of(&pair, sentence)
    };
    let report = governs_report_in("governs-shared", &readings_file(&[copied, blank]));
    let readings = report.readings.as_ref().expect("readings");
    assert_eq!(
        readings.confirmed.len(),
        1,
        "{:?}",
        reading_refusals(&report)
    );
    assert_eq!(readings.confirmed[0].target_revision, "none");
    assert_eq!(
        reading_refusals(&report),
        vec!["it was read against the target at sha256:0, and the target is at none on this tree"]
    );
}

const CACHE_SENTENCE: &str = "The cache keeps one entry for each path.";

/// The trial's second need (#2021). A confirmed reading that disagrees
/// proposes exactly one obligation record, of the first kind by name that
/// serves the purpose `obligation` and has an identifier scheme, with the
/// owner the reading names, and the text names the edge, both revisions and
/// the sentence.
#[test]
fn a_disagreement_proposes_one_obligation_record_with_its_owner() {
    let pair = pair_of("src/report.txt");
    let mut read = read_of(&pair, REPORT_SENTENCE);
    read.verdict = Some("disagrees");
    read.owner = Some("Ana Diaz");
    read.code = Some("the report prints one line per finding");
    let report = governs_report(&readings_file(&[read]));
    let readings = report.readings.as_ref().expect("readings");
    assert_eq!(reading_refusals(&report), Vec::<String>::new());
    let confirmed = &readings.confirmed[0];
    assert_eq!(confirmed.owner.as_deref(), Some("Ana Diaz"));
    let record = confirmed
        .obligation
        .as_ref()
        .expect("a disagreement proposes a record");
    assert_eq!(record.kind, "debt", "first by name, with a scheme");
    assert_eq!(
        record.title, "GV-SWP-0002 disagrees with the code at src/report.txt",
        "the document is named by its identifier"
    );
    assert_eq!(record.others, vec!["pledge".to_string()]);
    assert_eq!(
        record.choices,
        vec![(
            "waiting".to_string(),
            vec!["ruling".to_string(), "build".to_string()]
        )]
    );
    assert_eq!(
        record.front,
        vec![("owner".to_string(), "Ana Diaz".to_string())]
    );
    let headings: Vec<&str> = record
        .sections
        .iter()
        .map(|(heading, _)| heading.as_str())
        .collect();
    assert_eq!(headings, vec!["Context", "Obligation"]);
    let context = &record.sections[0].1;
    for part in [
        REPORT_DOC,
        "src/report.txt",
        pair.document_revision.as_str(),
        pair.target_revision
            .as_deref()
            .expect("a file has a revision"),
        REPORT_SENTENCE,
        "line 15",
        "the report prints one line per finding",
    ] {
        assert!(context.contains(part), "{part} in {context}");
    }
    assert!(
        record.sections[1].1.contains("Ana Diaz"),
        "{:?}",
        record.sections
    );

    let text = report.render(ColorMode::Plain);
    assert_eq!(
        text.matches("proposes one `debt`").count(),
        1,
        "exactly one record: {text}"
    );
    assert!(text.contains("    owner: Ana Diaz\n"), "{text}");
    assert!(text.contains("      headwater new debt --title "), "{text}");
    assert!(text.contains(" --facet 'waiting=<ruling|build>'"), "{text}");
    assert!(text.contains("        owner: Ana Diaz\n"), "{text}");
    assert!(text.contains("        ## Context\n"), "{text}");
    assert!(text.contains("pledge"), "the other kind is named: {text}");
    assert!(
        !text.contains("a_register"),
        "a kind with no scheme: {text}"
    );

    let json = headwater_sweep::json::render(&report);
    assert!(json.contains("\"owner\": \"Ana Diaz\""), "{json}");
    assert!(json.contains("\"kind\": \"debt\""), "{json}");
}

/// The other direction. A reading that agrees and a reading that cannot tell
/// propose no obligation record, an owner on either is carried and proposes
/// nothing, and the one evidence record lists every confirmed reading and no
/// refused one.
#[test]
fn an_agreement_proposes_no_record_and_the_evidence_record_lists_only_confirmed_readings() {
    let report_pair = pair_of("src/report.txt");
    let suspect = pair_of(SUSPECT);
    let walk = pair_of("src/walk.txt");
    let mut agrees = read_of(&report_pair, REPORT_SENTENCE);
    agrees.owner = Some("Ana Diaz");
    let mut tell = read_of(&walk, CACHE_SENTENCE);
    tell.verdict = Some("cannot_tell");
    // An owner on a reading that cannot tell proposes nothing either: only a
    // disagreement owes a repair.
    tell.owner = Some("Ana Diaz");
    let mut refused = read_of(&suspect, CACHE_SENTENCE);
    refused.target_revision = Some("sha256:0");
    refused.verdict = Some("disagrees");
    refused.owner = Some("Ana Diaz");
    let report = governs_report(&readings_file(&[agrees, tell, refused]));
    let readings = report.readings.as_ref().expect("readings");
    assert_eq!((readings.confirmed.len(), readings.rejected.len()), (2, 1));
    assert!(readings
        .confirmed
        .iter()
        .all(|reading| reading.obligation.is_none()));
    let text = report.render(ColorMode::Plain);
    assert!(!text.contains("proposes one `debt`"), "{text}");

    let evidence = readings.evidence.as_ref().expect("one evidence record");
    assert_eq!(evidence.kind, "audit");
    assert!(evidence.others.is_empty());
    assert_eq!(evidence.sections.len(), 1);
    let (heading, body) = &evidence.sections[0];
    assert_eq!(heading, "Readings");
    let items: Vec<&str> = body.lines().filter(|line| line.starts_with("- ")).collect();
    assert_eq!(items.len(), 2, "{body}");
    assert!(
        items[0].contains(REPORT_DOC) && items[0].contains(": agrees."),
        "{body}"
    );
    assert!(
        items[0].contains(report_pair.document_revision.as_str()),
        "{body}"
    );
    assert!(items[0].contains(REPORT_SENTENCE), "{body}");
    assert!(
        items[1].contains("src/walk.txt") && items[1].contains(": cannot_tell."),
        "{body}"
    );
    assert!(
        !body.contains(SUSPECT),
        "a refused reading is not listed: {body}"
    );
    assert!(text.contains("propose one `audit`"), "{text}");
    assert!(
        text.contains("      headwater new audit --title "),
        "{text}"
    );
    assert!(text.contains("        ## Readings\n"), "{text}");
    let json = headwater_sweep::json::render(&report);
    assert!(json.contains("\"evidence\": {"), "{json}");
    assert!(json.contains("\"obligation\": null"), "{json}");
}

/// One confirmed reading is a pass, and it proposes one evidence record that
/// lists it.
#[test]
fn a_pass_with_one_confirmed_reading_proposes_one_evidence_record() {
    let report_pair = pair_of("src/report.txt");
    let report = governs_report(&readings_file(&[read_of(&report_pair, REPORT_SENTENCE)]));
    let readings = report.readings.as_ref().expect("readings");
    assert_eq!((readings.confirmed.len(), readings.rejected.len()), (1, 0));
    let evidence = readings.evidence.as_ref().expect("one evidence record");
    assert_eq!(evidence.kind, "audit");
    let (_, body) = &evidence.sections[0];
    let items: Vec<&str> = body.lines().filter(|line| line.starts_with("- ")).collect();
    assert_eq!(items.len(), 1, "{body}");
    assert!(
        items[0].contains(REPORT_DOC) && items[0].contains(": agrees."),
        "{body}"
    );
    let text = report.render(ColorMode::Plain);
    assert!(
        text.contains("      headwater new audit --title "),
        "{text}"
    );
}

/// A disagreement owes an owner, and an owner is one line of text. Every other
/// shape is refused with the reason, on a reading that disagrees and on one
/// that agrees, and the file is not.
#[test]
fn a_disagreement_with_no_owner_or_an_owner_of_another_shape_is_refused() {
    let pair = pair_of("src/report.txt");
    let with = |verdict: &'static str, owner: Option<&'static str>, raw: Option<&'static str>| {
        let mut read = read_of(&pair, REPORT_SENTENCE);
        read.verdict = Some(verdict);
        read.owner = owner;
        read.raw = raw;
        read
    };
    let cases: Vec<(&str, Read<'_>, &str)> = vec![
        (
            "a disagreement that names no owner",
            with("disagrees", None, None),
            "it disagrees and names no `owner`, and the obligation record it proposes needs one",
        ),
        (
            "an owner that is a sequence",
            with("disagrees", None, Some("owner: [Ana, Ben]")),
            "its `owner` is a sequence, and an owner is one line of text",
        ),
        (
            "an owner that is a mapping",
            with("disagrees", None, Some("owner: {name: Ana}")),
            "its `owner` is a mapping, and an owner is one line of text",
        ),
        (
            "an owner that is empty",
            with("disagrees", Some("  "), None),
            "its `owner` is blank, and an owner is one line of text",
        ),
        (
            "an owner that is null",
            with("disagrees", None, Some("owner: ~")),
            "its `owner` is blank, and an owner is one line of text",
        ),
        (
            "an owner with a line break",
            with("disagrees", Some("Ana\\nBen"), None),
            "its `owner` holds a line break, and an owner is one line of text",
        ),
        (
            "a sequence owner on an agreement",
            with("agrees", None, Some("owner: [Ana]")),
            "its `owner` is a sequence, and an owner is one line of text",
        ),
    ];
    for (case, read, expected) in cases {
        let report = governs_report(&readings_file(&[read]));
        assert!(report.refusal.is_none(), "{case}: {:?}", report.refusal);
        assert_eq!(reading_refusals(&report), vec![expected], "{case}");
        let readings = report.readings.as_ref().expect("readings");
        assert!(
            readings.evidence.is_none(),
            "{case}: a file with no confirmed reading proposes no evidence record"
        );
        assert!(
            !report.render(ColorMode::Plain).contains("headwater new"),
            "{case}: nothing is proposed"
        );
    }
}

/// Where the lock declares no kind for a purpose, the report says so on one
/// line and proposes nothing, and the reading is still confirmed.
#[test]
fn a_lock_with_no_obligation_kind_and_no_evidence_kind_says_so_on_one_line() {
    let text = std::fs::read_to_string(fixtures_dir().join("governs.taxonomy.yml"))
        .expect("the taxonomy reads");
    let bare = text.replace(
        "purposes:\n  obligation: {intent: say what the corpus owes}\n  evidence: {intent: say what was measured}\n",
        "",
    );
    assert_ne!(bare, text, "the purposes block is removed");
    let loaded = headwater_yaml::load(&bare).expect("the taxonomy parses");
    let root = loaded.value.as_map().expect("a mapping").clone();
    let pair = pair_of(SUSPECT);
    let mut read = read_of(&pair, CACHE_SENTENCE);
    read.verdict = Some("disagrees");
    read.owner = Some("Ana Diaz");
    let report = governs_report_over("governs", &root, &readings_file(&[read]));
    let readings = report.readings.as_ref().expect("readings");
    assert_eq!(
        readings.confirmed.len(),
        1,
        "{:?}",
        reading_refusals(&report)
    );
    assert!(readings.confirmed[0].obligation.is_none());
    assert!(readings.evidence.is_none());
    let text = report.render(ColorMode::Plain);
    assert_eq!(
        text.matches("This taxonomy declares no kind with an identifier scheme that serves the purpose `obligation`")
            .count(),
        1,
        "{text}"
    );
    assert_eq!(
        text.matches("This taxonomy declares no kind with an identifier scheme that serves the purpose `evidence`")
            .count(),
        1,
        "{text}"
    );
}

/// A title, a summary or an owner with a quote in it reaches the command line
/// as one word that a shell reads back as the same text.
#[test]
fn a_command_line_quotes_each_value_so_a_shell_reads_it_back() {
    assert_eq!(
        headwater_sweep::record::shell_word("plain-word_1.2/x"),
        "plain-word_1.2/x"
    );
    assert_eq!(
        headwater_sweep::record::shell_word("two words"),
        "'two words'"
    );
    assert_eq!(headwater_sweep::record::shell_word("it's"), "'it'\\''s'");
    assert_eq!(headwater_sweep::record::shell_word(""), "''");
}
