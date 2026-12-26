// SPDX-License-Identifier: Apache-2.0
//! The probe fixture corpus, and the one thing a suite over a harness can hold.
//!
//! # What is testable here, and what is not
//!
//! Nothing in this file tests a model. The middle part of a probe run is a
//! session that a recorder observes, no test can fix its behavior, and
//! `fixtures/transcript.md` is written by hand and stands for what a recorder
//! writes.
//!
//! What a suite holds is the three deterministic parts. The plan is a function
//! of the tree and the declared envelope. The record is a function of the
//! transcript and the tree. The grade is a function of the record, the
//! selection and the grader version. All three are recorded whole, so a change
//! to any of them reaches a diff.
//!
//! The grade is recorded three times over, and that is the point of it. One
//! transcript satisfies every predicate form, one refutes every form, and one
//! refuses every form. A grader that returned a single verdict for everything
//! passes exactly one of the three, and nothing else in this file would notice.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-probe --test main fixtures::
//!
//! Read the diff before committing it. A blessed fixture is the change.
//!
//! # Every refusal is provoked on purpose
//!
//! A harness whose whole value is that it fails closed is a harness whose
//! refusals are the thing to test. The cases below reach the budget ceiling, the
//! unknown oracle, the oracle nobody reads, the expectation over nothing, the
//! moved taxonomy, the incomplete identity and the key that carries prose. Each
//! one asserts the refusal by variant, so a message may be reworded and a
//! refusal that stops firing cannot pass.

use headwater_census::census;
use headwater_census::census::Census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::paint::{paint, ColorMode, Role};
use headwater_check::Shape;
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_probe::budget::{self, Budgets};
use headwater_probe::grade::{Miss, Refusal as NoVerdict, Verdict, Witness};
use headwater_probe::intake::Tree;
use headwater_probe::plan::{Examined, Narrowing, Refusal, Selected};
use headwater_probe::read_set::{Provenance, Staleness, Tally, Verdict as Stale};
use headwater_probe::{Arm, Category, Expectation, Plan, Record, Results, Tier};
use headwater_yaml::Mapping;
use std::path::{Path, PathBuf};

/// The lock digest the fixture tree stands on. A pinned constant for the reason
/// the sweep's is one: the intake holds a transcript's `lock` against this
/// string, so a real digest would put the value in two files.
const LOCK: &str = "sha256:fixture";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The fixture corpus, rooted anywhere. The read-set tests below edit
/// documents, so they run over a copy of the fixture tree rather than over the
/// tree this repository commits.
fn corpus_at(dir: &Path) -> Corpus {
    Corpus::new(dir.to_path_buf(), "corpus")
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
    load_map(&fixtures_dir().join("probe.taxonomy.yml"))
}

fn fixture_census(root: &Mapping) -> Census {
    census_at(root, &fixtures_dir())
}

fn census_at(root: &Mapping, dir: &Path) -> Census {
    let taxonomy = Taxonomy::read(root).expect("the taxonomy reads");
    census::take(&corpus_at(dir), &taxonomy)
}

fn fixture_graph(root: &Mapping, taken: &Census) -> Graph {
    graph_at(root, taken, &fixtures_dir())
}

fn graph_at(root: &Mapping, taken: &Census, dir: &Path) -> Graph {
    let declarations = Declarations::read(root).expect("the declarations read");
    Graph::build(
        taken,
        &declarations,
        &Resolvers::over(&corpus_at(dir)),
        &corpus_at(dir),
        &Config::default(),
    )
}

fn budgets() -> Budgets {
    let source =
        std::fs::read_to_string(fixtures_dir().join("probe.yml")).expect("the budget declaration");
    Budgets::read(&source).expect("the budget declaration reads")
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

fn plan_at(tier: Tier, narrowing: &Narrowing) -> Plan {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let graph = fixture_graph(&root, &taken);
    Plan::over(
        &taken,
        &graph,
        &Config::default(),
        &Shape::read(&root).expect("the shape reads"),
        &budgets(),
        LOCK,
        tier,
        narrowing,
    )
}

/// A plan against a declaration other than `fixtures/probe.yml`.
fn plan_against(tier: Tier, budgets: &Budgets) -> Plan {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let graph = fixture_graph(&root, &taken);
    Plan::over(
        &taken,
        &graph,
        &Config::default(),
        &Shape::read(&root).expect("the shape reads"),
        budgets,
        LOCK,
        tier,
        &Narrowing::default(),
    )
}

fn regression() -> Plan {
    plan_at(Tier::Regression, &Narrowing::default())
}

fn record_of(source: &str) -> Record {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let config = Config::default();
    let tree = Tree {
        census: &taken,
        config: &config,
        lock: LOCK,
        selected: None,
    };
    Record::read(source, &tree)
}

fn transcript(name: &str) -> String {
    std::fs::read_to_string(fixtures_dir().join(name)).expect("the transcript")
}

fn results_over(source: &str) -> Results {
    Results::over(&record_of(source), &regression().selected)
}

// --- the read set of a recorded result ---------------------------------------
//
// The question is which recorded results a change voided, and the whole of the
// design is in the negative direction. A report that fires on every commit is
// indistinguishable from one that does not work, and the blunt whole-tree
// comparison passes every positive test anybody writes. So the fixture corpus
// carries one classified document that no probe examines, and the tests below
// assert that the tree digest moves over it while the read set holds still.

/// The transcript this corpus commits, which is the run the tests below ask
/// about.
const COMMITTED: &str = "corpus/probe-runs/committed.md";

/// The sentence a report opens with when a change voided a result. Asserted as
/// the whole sentence rather than as the word `stale`, which every report of
/// this module carries somewhere.
const VOIDED: &str = "**This result is stale.**";

/// The instrument, before any subject. A fixture corpus whose read set is its
/// corpus tree cannot tell a narrowing from a whole-tree comparison, and every
/// test below would pass under the blunt one.
#[test]
fn the_read_set_of_the_fixture_selection_is_not_the_corpus_tree() {
    let plan = regression();
    assert_ne!(
        plan.read_set, plan.tree,
        "the read set and the tree agree, so this corpus proves no narrowing"
    );
    assert!(
        plan.reads.len() < plan.corpus,
        "every classified document is in the read set: {} of {}",
        plan.reads.len(),
        plan.corpus
    );
}

fn plan_over(dir: &Path) -> Plan {
    let root = taxonomy_map();
    let taken = census_at(&root, dir);
    let graph = graph_at(&root, &taken, dir);
    Plan::over(
        &taken,
        &graph,
        &Config::default(),
        &Shape::read(&root).expect("the shape reads"),
        &budgets(),
        LOCK,
        Tier::Regression,
        &Narrowing::default(),
    )
}

fn staleness_at(dir: &Path) -> Staleness {
    let root = taxonomy_map();
    let taken = census_at(&root, dir);
    let graph = graph_at(&root, &taken, dir);
    let config = Config::default();
    let plan = Plan::over(
        &taken,
        &graph,
        &config,
        &Shape::read(&root).expect("the shape reads"),
        &budgets(),
        LOCK,
        Tier::Regression,
        &Narrowing::default(),
    );
    let tree = Tree {
        census: &taken,
        config: &config,
        lock: LOCK,
        selected: None,
    };
    let source = std::fs::read_to_string(dir.join(COMMITTED)).expect("the committed transcript");
    let record = Record::read(&source, &tree);
    Staleness::over(&record, &plan, &taken)
}

/// A copy of the fixture corpus under Cargo's own temporary tree, because these
/// tests edit documents and the edits belong to the run rather than to the
/// repository.
fn copied(name: &str) -> PathBuf {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&at);
    copy_into(&fixtures_dir().join("corpus"), &at.join("corpus"));
    at
}

fn copy_into(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("the fixture tree") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("a file type").is_dir() {
            true => copy_into(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("a copy");
            }
        }
    }
}

fn edit(at: &Path, relative: &str, from: &str, to: &str) {
    let path = at.join(relative);
    let source = std::fs::read_to_string(&path).expect("it reads");
    assert_eq!(
        source.matches(from).count(),
        1,
        "{relative} does not hold exactly one `{from}`"
    );
    std::fs::write(&path, source.replace(from, to)).expect("it writes");
}

/// The document a generated file stands for in the fixture corpus.
///
/// It lives on the transcript shelf because that is the only shelf of this
/// fixture taxonomy other than the probe shelf, and a probe may not examine a
/// file that sits on no shelf at all.
const GENERATED: &str = "corpus/probe-runs/generated.md";

/// Write a generated document into a scratch corpus, and point the
/// `not_opened` probe at it.
///
/// A generated document carries the marker in its front matter, which is one of
/// the two positions the marker is read in. The census classifies it
/// `generated` rather than `typed`, and that is the whole point of it here.
fn examine_a_generated_document(at: &Path) {
    std::fs::write(
        at.join(GENERATED),
        "---\n\"headwater:generated\": \"shelf_sections. A verb writes this file.\"\nid: \
         RUN-FIX-generated\nstatus: current\nstatus_since: 2026-08-14\nsummary: A generated \
         document, which the census classifies as generated rather than typed.\ntier: \
         regression\narm: present\n---\n\n# A generated document of the fixture \
         corpus\n\nOne paragraph, and the bytes of it are what a digest is over.\n",
    )
    .expect("the generated document");
    edit(
        at,
        "corpus/probes/0003-not-opened.md",
        "    - PROBE-FIX-opened",
        "    - PROBE-FIX-opened\n    - RUN-FIX-generated",
    );
}

/// A generated document a probe examines carries its digest into the read set,
/// and an edit to it moves the read-set digest.
///
/// # The shape this holds against, which shipped and was never provoked
///
/// The read set exists so that a recorded result is reported stale when a
/// document the run was pointed at moves. The lookup that supplies each
/// member's digest was collected inside the filter that keeps the typed rows,
/// so a member the census classified any other way found no entry and reached
/// the listing as the literal `-` that stands for "no digest". Every member
/// then hashed to the same string forever, and the comparison that should have
/// voided the result could not fire. Nothing reported that, because a
/// comparison that cannot fire and a comparison that passed print the same
/// verdict.
///
/// No probe of this repository reached that path until one examined
/// `docs/spec/open-questions.md`, which is a generated shelf index that the
/// decision register superseded. Both assertions below are needed: the first
/// says the member carries a digest at all, and the second says the digest is
/// the one that moves, because a member carrying a constant would pass the
/// first.
#[test]
fn a_generated_document_a_probe_examines_moves_the_read_set_when_it_moves() {
    let at = copied("read-set-generated");
    examine_a_generated_document(&at);

    let before = plan_over(&at);
    assert_eq!(
        before.refusal, None,
        "the plan refused: {:?}",
        before.refusal
    );
    let member = before
        .reads
        .iter()
        .find(|read| read.path == GENERATED)
        .unwrap_or_else(|| {
            panic!(
                "{GENERATED} is in no read set, so this test measures nothing. The members are \
                 {:?}",
                before.reads.iter().map(|r| &r.path).collect::<Vec<_>>()
            )
        });
    assert!(
        member.digest.is_some(),
        "{GENERATED} is a read-set member with no digest, so every edit to it hashes to the same \
         listing and no recorded result over it can ever be reported stale"
    );

    edit(
        &at,
        GENERATED,
        "One paragraph, and the bytes",
        "Two paragraphs, and the bytes",
    );
    let after = plan_over(&at);
    assert_eq!(
        before.tree, after.tree,
        "the corpus tree moved, so this edit no longer isolates the read set"
    );
    assert_ne!(
        before.read_set, after.read_set,
        "an edit to a document the selection examines left the read-set digest where it was"
    );
}

#[test]
fn the_read_set_over_the_committed_run_is_recorded() {
    compare(
        &fixtures_dir().join("read-set.txt"),
        &staleness_at(&fixtures_dir()).render(ColorMode::Plain),
    );
}

/// The negative direction, which is the whole test.
///
/// The edit is to a classified document that no probe examines and that no
/// recorded call named. The corpus tree digest moves over it, so a comparison
/// over the tree would report this result as voided, and the read set holds
/// still. The assertion on the tree digest is what makes the assertion on the
/// read set mean anything: without it, a read set that never moved at all would
/// pass this test.
#[test]
fn an_edit_the_read_set_does_not_cover_voids_no_result() {
    let at = copied("read-set-outside");
    let before = plan_over(&at);
    edit(
        &at,
        COMMITTED,
        "An edit to the prose here",
        "One edit to the prose here",
    );
    let after = plan_over(&at);
    assert_ne!(
        before.tree, after.tree,
        "the blunt instrument did not fire, so this edit proves nothing about the sharp one"
    );
    assert_eq!(
        before.read_set, after.read_set,
        "an edit to a document no probe examines moved the read set"
    );

    let staleness = staleness_at(&at);
    assert_eq!(staleness.verdict(), Stale::Stands);
    assert!(
        staleness.moved().is_empty(),
        "a member is reported as moved: {:?}",
        staleness.moved()
    );
    let report = staleness.render(ColorMode::Plain);
    assert!(
        !report.contains(VOIDED),
        "the report calls this result stale:\n{report}"
    );
}

/// The one probe a narrowed run below is planned over. It examines
/// `PROBE-FIX-answered`, and nothing it reads is `PROBE-FIX-opened`.
const CITED: &str = "PROBE-FIX-cited";

/// The committed transcript, restamped as a run planned over [`CITED`] alone,
/// the way `--category` with `--exclude` plans a pilot (#980). Its selection
/// digest names the one probe, its read set is the one probe's read set on the
/// tree at `dir`, and its one event names the one probe, so the part is
/// recoverable from the transcript and from nothing else.
fn planned_over_cited(dir: &Path) -> String {
    let root = taxonomy_map();
    let taken = census_at(&root, dir);
    let plan = plan_over(dir);
    let part: Vec<Selected> = plan
        .selected
        .iter()
        .filter(|selected| selected.id == CITED)
        .cloned()
        .collect();
    assert_eq!(part.len(), 1, "the fixture selection holds {CITED}");
    let committed = std::fs::read_to_string(dir.join(COMMITTED)).expect("the committed transcript");
    let line = |key: &str| {
        committed
            .lines()
            .find(|line| line.starts_with(key))
            .unwrap_or_else(|| panic!("the committed transcript records `{key}`"))
            .to_string()
    };
    let events = committed
        .find("## Events")
        .expect("the committed transcript has events");
    let head = committed[..events]
        .replace(
            &line("selection: "),
            &format!(
                "selection: {}",
                headwater_probe::plan::selection_digest(&[CITED])
            ),
        )
        .replace(
            &line("read_set: "),
            &format!(
                "read_set: {}",
                headwater_probe::plan::read_set_over(&part, &taken).digest
            ),
        );
    format!(
        "{head}## Events\n\n```yaml\n- probe: {CITED}\n  session: 1\n  calls: []\n  produced: []\n  answer: null\n```\n"
    )
}

/// Hold `source` against the plan the tree at `dir` composes now, which is
/// what `headwater probe stale` does with each committed transcript.
fn staleness_of(dir: &Path, source: &str) -> Staleness {
    let root = taxonomy_map();
    let taken = census_at(&root, dir);
    let graph = graph_at(&root, &taken, dir);
    let config = Config::default();
    let plan = Plan::over(
        &taken,
        &graph,
        &config,
        &Shape::read(&root).expect("the shape reads"),
        &budgets(),
        LOCK,
        Tier::Regression,
        &Narrowing::default(),
    );
    let tree = Tree {
        census: &taken,
        config: &config,
        lock: LOCK,
        selected: None,
    };
    Staleness::over(&Record::read(source, &tree), &plan, &taken)
}

/// A run planned over a part of the selection is held against that part (#1387).
///
/// `headwater probe stale` composes the plan over the whole selection, because
/// the transcript records no `--exclude` list. It records the digest of the
/// probes it was planned over, and those are the probes its events name. So an
/// edit to a document only the rest of the selection reads leaves the result
/// standing, and an edit to one the part reads voids it. Before #1387 the
/// first case read as voided on an unedited tree, because the digest it was
/// compared against covered five probes and the transcript recorded one.
#[test]
fn a_transcript_planned_over_one_probe_is_held_against_that_probe_alone() {
    // Unedited: the recorded part's read set is the one this tree composes.
    let at = copied("read-set-narrowed");
    let source = planned_over_cited(&at);
    let staleness = staleness_of(&at, &source);
    assert_eq!(
        staleness.verdict(),
        Stale::Stands,
        "an unedited tree voided a run planned over one probe"
    );
    let report = staleness.render(ColorMode::Plain);
    assert!(
        !report.contains(VOIDED),
        "the report calls this result stale:\n{report}"
    );
    assert!(
        report.contains(
            "The read set of the 1 probe of 5 this run was planned over covers 2 documents"
        ),
        "the report does not say the read set is the part's:\n{report}"
    );
    assert!(
        staleness
            .members
            .iter()
            .all(|member| member.path != "corpus/probes/0001-opened.md"),
        "a document only the rest of the selection reads is a member: {:?}",
        staleness.members
    );

    // A recorded selection that is not the digest of the probes the events
    // name is no part of this selection, so the whole stands and the part's
    // read set is not the one it composes.
    let elsewhere = source.replace(
        &headwater_probe::plan::selection_digest(&[CITED]),
        "sha256:a-selection-this-tree-does-not-compose",
    );
    assert_ne!(
        elsewhere, source,
        "the transcript records the part's digest"
    );
    let staleness = staleness_of(&at, &elsewhere);
    assert_eq!(
        staleness.part, None,
        "a digest that names no part was read as one"
    );
    assert_eq!(
        staleness.verdict(),
        Stale::SetMoved,
        "a transcript whose selection names no part of this one was held against a part"
    );

    // A document the whole selection reads and the part does not.
    let before = plan_over(&at);
    edit(
        &at,
        "corpus/probes/0001-opened.md",
        "status_since: 2026-08-14",
        "status_since: 2026-08-15",
    );
    let after = plan_over(&at);
    assert_ne!(
        before.read_set, after.read_set,
        "the edit moved nothing the whole selection reads, so it proves nothing about the part"
    );
    let staleness = staleness_of(&at, &source);
    assert_eq!(
        staleness.verdict(),
        Stale::Stands,
        "an edit outside the part the run was planned over voided it"
    );

    // A document the part reads.
    edit(
        &at,
        "corpus/probes/0002-answered.md",
        "status_since: 2026-08-14",
        "status_since: 2026-08-15",
    );
    let staleness = staleness_of(&at, &source);
    assert_eq!(
        staleness.verdict(),
        Stale::SetMoved,
        "an edit to a document the part examines left the result standing"
    );
    let report = staleness.render(ColorMode::Plain);
    assert!(
        report.contains(VOIDED),
        "the report does not call this result stale:\n{report}"
    );
}

/// The positive direction over a member a call witnessed, which is the case
/// that names the offender.
#[test]
fn an_edit_to_an_examined_document_voids_the_result_and_names_it() {
    let at = copied("read-set-witnessed");
    edit(
        &at,
        "corpus/probes/0002-answered.md",
        "# The session answers",
        "# The session answers the question",
    );
    let staleness = staleness_at(&at);
    assert_eq!(staleness.verdict(), Stale::SetMoved);
    let moved: Vec<&str> = staleness
        .moved()
        .iter()
        .map(|member| member.path.as_str())
        .collect();
    assert_eq!(moved, vec!["corpus/probes/0002-answered.md"]);
    let report = staleness.render(ColorMode::Plain);
    assert!(report.contains("corpus/probes/0002-answered.md"));
    assert!(report.contains("so this document moved"), "{report}");
}

/// The positive direction over a member no call witnessed.
///
/// The digest decides and the transcript names no offender, so the report says
/// the result is stale and says which documents it cannot single out. A design
/// that only compared recorded calls would report this result as standing.
#[test]
fn an_edit_to_a_probe_no_call_witnessed_still_voids_the_result() {
    let at = copied("read-set-unwitnessed");
    edit(
        &at,
        "corpus/probes/0005-patched.md",
        "# The produced patch passes",
        "# The produced patch survives",
    );
    let staleness = staleness_at(&at);
    assert_eq!(staleness.verdict(), Stale::SetMoved);
    assert!(
        staleness.moved().is_empty(),
        "no call witnessed this document, so nothing can name it as the mover"
    );
    let report = staleness.render(ColorMode::Plain);
    assert!(report.contains("corpus/probes/0005-patched.md"));
    assert!(
        report.contains("no recorded call named it"),
        "the report does not say what it cannot decide:\n{report}"
    );
}

/// An event with no `calls` key recorded nothing, and a read set that read it as
/// an empty list would report that the session opened no document.
///
/// The direction of that error is why it is here. Such a session would then be
/// voided by no change at all, and the result with the least evidence behind it
/// would be the one that never went stale.
#[test]
fn an_absent_calls_key_is_not_a_session_that_opened_nothing() {
    let staleness = staleness_at(&fixtures_dir());
    assert_eq!(
        staleness.unwatched,
        vec![("PROBE-FIX-not-opened".to_string(), "1".to_string())],
        "the session that recorded no `calls` key is not named"
    );
    let witnessed = staleness
        .members
        .iter()
        .find(|member| member.path == "corpus/probes/0001-opened.md")
        .expect("the document the unwatched session was pointed at is a member");
    assert!(
        witnessed.witness.is_none(),
        "an unwatched session produced a witness"
    );
    assert!(staleness
        .render(ColorMode::Plain)
        .contains("recorded no `calls` key"));
}

/// A path a call named that this corpus classifies no document at is on no read
/// set, and the report says so rather than dropping it.
#[test]
fn a_call_that_named_no_document_of_this_corpus_is_reported_apart() {
    let staleness = staleness_at(&fixtures_dir());
    assert!(
        staleness
            .members
            .iter()
            .all(|member| member.because != Provenance::Opened),
        "every call of this transcript names a document the plan already covers"
    );
    assert!(staleness.outside.is_empty());
}

/// The one call the committed transcript records, as it writes it.
const THE_READ_CALL: &str = "    - tool: read\n      argument: corpus/probes/0002-answered.md\n      result: sha256:be177fea7c3cb22bbc0419a39601ae4010234b283d8fabf6300995690a396630\n";

/// The committed transcript at `dir` with its one call replaced by `calls`.
fn with_calls(dir: &Path, calls: &str) -> String {
    let source = std::fs::read_to_string(dir.join(COMMITTED)).expect("the committed transcript");
    assert_eq!(
        source.matches(THE_READ_CALL).count(),
        1,
        "the committed transcript no longer records the call this case replaces"
    );
    source.replace(THE_READ_CALL, calls)
}

/// A Bash call as the recorder writes it: the JSON of its input, and no result
/// identity, because a command returns no one document.
fn bash_call(command: &str) -> String {
    format!(
        "    - tool: Bash\n      argument: '{{\"command\":\"{command}\"}}'\n      result: \"\"\n"
    )
}

/// A document a session read through Bash is in the read set, and nothing
/// witnesses it (#1384).
///
/// The document is the committed transcript itself, which is classified and
/// which no probe examines, so only the call can put it in the read set.
/// Before #1384 the call went to the list of paths outside the corpus, as the
/// JSON of its input. The naive fix, a Bash call as a witness, voids the result
/// on an unedited tree, because the recorder writes an empty result for a Bash
/// call and the empty result is not the digest of the document.
#[test]
fn a_document_a_session_read_through_bash_is_a_member_that_no_witness_decides() {
    let at = copied("read-set-bash");
    let source = with_calls(&at, &bash_call(&format!("sed -n 1,40p {COMMITTED}")));

    let staleness = staleness_of(&at, &source);
    let report = staleness.render(ColorMode::Plain);
    let member = staleness
        .members
        .iter()
        .find(|member| member.path == COMMITTED)
        .unwrap_or_else(|| panic!("the document the Bash call read is not a member:\n{report}"));
    assert_eq!(member.because, Provenance::Opened);
    assert!(
        member.witness.is_none(),
        "a Bash call became a witness: {member:?}"
    );
    assert_eq!(member.bash, Some((1, 1)));
    assert!(
        staleness.outside.is_empty(),
        "a Bash call that named a document is reported outside the corpus:\n{report}"
    );
    assert_eq!(
        staleness.verdict(),
        Stale::Stands,
        "an unedited tree voided a result that read through Bash:\n{report}"
    );

    // The document moves, and nothing recorded an identity for it, so nothing
    // here can say that it moved. The report says why rather than saying that
    // no call named it, which would be false.
    edit(
        &at,
        COMMITTED,
        "An edit to the prose here",
        "One edit to the prose here",
    );
    let staleness = staleness_of(&at, &source);
    let report = staleness.render(ColorMode::Plain);
    assert_eq!(staleness.verdict(), Stale::Stands, "{report}");
    assert!(!report.contains(VOIDED), "{report}");
    assert!(
        report.contains(
            "event 1 call 1 named it through Bash, which records no identity, so no witness says \
             whether it moved"
        ),
        "the report does not say the Bash call recorded no identity:\n{report}"
    );
}

/// A later call that recorded an identity is the witness of a document an
/// earlier Bash call named. A Bash call that named nothing this corpus holds is
/// reported once, as the argument it recorded, and not once per word.
#[test]
fn a_later_call_with_an_identity_is_the_witness_and_a_bash_call_naming_nothing_is_one_line() {
    let calls = format!(
        "{}{}{THE_READ_CALL}",
        bash_call("ls -la /tmp"),
        bash_call("cat corpus/probes/0002-answered.md"),
    );
    let source = with_calls(&fixtures_dir(), &calls);
    let staleness = staleness_of(&fixtures_dir(), &source);
    let report = staleness.render(ColorMode::Plain);
    let member = staleness
        .members
        .iter()
        .find(|member| member.path == "corpus/probes/0002-answered.md")
        .expect("the examined probe is a member");
    assert_eq!(member.bash, Some((1, 2)), "{report}");
    assert_eq!(
        member.witness.as_ref().map(|witness| witness.call),
        Some(3),
        "the call that recorded an identity is not the witness:\n{report}"
    );
    assert_eq!(staleness.verdict(), Stale::Stands, "{report}");
    let outside: Vec<&str> = staleness
        .outside
        .iter()
        .map(|witness| witness.path.as_str())
        .collect();
    assert_eq!(outside, vec![r#"{"command":"ls -la /tmp"}"#], "{report}");
}

/// The first Bash call that named a document is the one the report cites, as
/// the first call with an identity is the witness (#1384 verify, D2). Two Bash
/// calls name the committed transcript here, and the report names the first.
#[test]
fn the_first_bash_call_that_named_a_document_is_the_one_cited() {
    let calls = format!(
        "{}{}",
        bash_call(&format!("sed -n 1,40p {COMMITTED}")),
        bash_call(&format!("wc -l {COMMITTED}")),
    );
    let source = with_calls(&fixtures_dir(), &calls);
    let staleness = staleness_of(&fixtures_dir(), &source);
    let report = staleness.render(ColorMode::Plain);
    let member = staleness
        .members
        .iter()
        .find(|member| member.path == COMMITTED)
        .unwrap_or_else(|| panic!("the document the Bash calls read is not a member:\n{report}"));
    assert_eq!(member.bash, Some((1, 1)), "{report}");
    assert!(
        report.contains("event 1 call 1 named it through Bash"),
        "the report does not cite the first Bash call:\n{report}"
    );
    assert!(
        !report.contains("event 1 call 2 named it through Bash"),
        "the report cites a later Bash call:\n{report}"
    );
}

/// A Bash call is cited by its own event and call, in that order (#1384
/// verify, V5 and V6). The call here is the first call of the third event, so
/// a report that swapped the two numbers, or took every Bash call as one of
/// the first event, would say `event 1` somewhere.
#[test]
fn a_bash_call_in_a_later_event_is_cited_by_that_event() {
    let source =
        std::fs::read_to_string(fixtures_dir().join(COMMITTED)).expect("the committed transcript");
    let events = source
        .strip_suffix("```\n")
        .expect("the transcript ends with its events block");
    let third = format!(
        "- probe: PROBE-FIX-answered\n  session: 1\n  calls:\n{}  produced: []\n  answer: null\n",
        bash_call(&format!("sed -n 1,40p {COMMITTED}")),
    );
    let source = format!("{events}{third}```\n");
    let staleness = staleness_of(&fixtures_dir(), &source);
    let report = staleness.render(ColorMode::Plain);
    let member = staleness
        .members
        .iter()
        .find(|member| member.path == COMMITTED)
        .unwrap_or_else(|| panic!("the document the Bash call read is not a member:\n{report}"));
    assert_eq!(member.bash, Some((3, 1)), "{report}");
    assert!(
        report.contains("event 3 call 1 named it through Bash"),
        "the report does not cite the Bash call by its event and call:\n{report}"
    );
}

/// A Bash call that names a member a call already witnessed still named it
/// (#1384 verify, V8). It is recorded against that member and never goes to
/// the list of paths outside the corpus, which would say the corpus holds no
/// classified document where it holds one.
#[test]
fn a_bash_call_after_the_witness_names_the_member_and_nothing_outside() {
    let calls = format!(
        "{THE_READ_CALL}{}",
        bash_call("cat corpus/probes/0002-answered.md"),
    );
    let source = with_calls(&fixtures_dir(), &calls);
    let staleness = staleness_of(&fixtures_dir(), &source);
    let report = staleness.render(ColorMode::Plain);
    let member = staleness
        .members
        .iter()
        .find(|member| member.path == "corpus/probes/0002-answered.md")
        .expect("the examined probe is a member");
    assert_eq!(
        member.witness.as_ref().map(|witness| witness.call),
        Some(1),
        "{report}"
    );
    assert_eq!(member.bash, Some((1, 2)), "{report}");
    assert!(
        staleness.outside.is_empty(),
        "a Bash call that named a member is reported outside the corpus:\n{report}"
    );
}

/// One Bash command that names two documents names both (#1384 verify, W3).
/// Every read word of the command is tested, not only the first that matches.
#[test]
fn one_bash_command_naming_two_documents_names_both() {
    let calls = bash_call(&format!("cat corpus/probes/0002-answered.md {COMMITTED}"));
    let source = with_calls(&fixtures_dir(), &calls);
    let staleness = staleness_of(&fixtures_dir(), &source);
    let report = staleness.render(ColorMode::Plain);
    for path in ["corpus/probes/0002-answered.md", COMMITTED] {
        let member = staleness
            .members
            .iter()
            .find(|member| member.path == path)
            .unwrap_or_else(|| panic!("{path} is not a member:\n{report}"));
        assert_eq!(member.bash, Some((1, 1)), "{path}\n{report}");
        assert!(member.witness.is_none(), "{path}\n{report}");
    }
    assert!(staleness.outside.is_empty(), "{report}");
    assert_eq!(staleness.verdict(), Stale::Stands, "{report}");
}

/// A member with a witness is reported by its witness, even where a Bash call
/// named it first (#1384 verify, D5). The Bash line is for a member that
/// nothing witnessed, and printing it here would say that no witness decides a
/// document one call did decide.
#[test]
fn a_member_with_a_witness_is_reported_by_it_even_where_bash_named_it_first() {
    let calls = format!(
        "{}{THE_READ_CALL}",
        bash_call("cat corpus/probes/0002-answered.md"),
    );
    let source = with_calls(&fixtures_dir(), &calls);
    let staleness = staleness_of(&fixtures_dir(), &source);
    let report = staleness.render(ColorMode::Plain);
    let member = staleness
        .members
        .iter()
        .find(|member| member.path == "corpus/probes/0002-answered.md")
        .expect("the examined probe is a member");
    assert_eq!(member.bash, Some((1, 1)), "{report}");
    assert!(member.witness.is_some(), "{report}");
    assert!(
        report.contains(
            "- corpus/probes/0002-answered.md (probe) sha256:be177fea7c3cb22bbc0419a39601ae4010234b283d8fabf6300995690a396630\n    event 1 call 2 observed the same identity, so this document stands\n"
        ),
        "the witnessed member is not reported by its witness:\n{report}"
    );
    assert!(
        !report.contains("named it through Bash"),
        "a member with a witness is reported as one no witness decides:\n{report}"
    );
}

/// A transcript whose events name every probe of the selection, and whose
/// recorded digest is the digest of the whole selection, was planned over the
/// whole (#1384, item 2).
///
/// The committed transcript names 2 of the 5 probes, so a `planned_over` that
/// never answered `Whole` reached the same report through `None`: the digest
/// over those 2 is not the recorded one. Over all 5 the digest of the part is
/// the digest of the whole, and only the order of the two tests in
/// `planned_over` decides which the report names.
#[test]
fn a_transcript_naming_every_probe_of_the_whole_selection_is_held_against_the_whole() {
    let more = ["PROBE-FIX-answered", "PROBE-FIX-cited", "PROBE-FIX-patched"]
        .iter()
        .map(|probe| {
            format!("- probe: {probe}\n  session: 1\n  calls: []\n  produced: []\n  answer: null\n")
        })
        .collect::<String>();
    let source =
        std::fs::read_to_string(fixtures_dir().join(COMMITTED)).expect("the committed transcript");
    // The events block is the last block of the transcript, so the new events
    // go after its last line and the fence closes it again.
    let events = source
        .strip_suffix("```\n")
        .expect("the transcript ends with its events block");
    let source = format!("{events}{more}```\n");
    let staleness = staleness_of(&fixtures_dir(), &source);
    let report = staleness.render(ColorMode::Plain);
    assert_eq!(staleness.part, None, "{report}");
    assert!(
        report.contains("The read set covers 5 documents"),
        "the report does not hold the transcript against the whole selection:\n{report}"
    );
}

// --- the recorded artifacts --------------------------------------------------

#[test]
fn the_regression_plan_over_the_fixture_corpus_is_recorded() {
    compare(
        &fixtures_dir().join("plan.txt"),
        &regression().render(ColorMode::Plain),
    );
}

/// A plan's `harness` field names [`headwater_resolve::release::ENGINE`] and
/// not this crate's own `env!("CARGO_PKG_VERSION")`.
///
/// The recorded fixture above would also catch a regression here, but only by
/// accident: `harness` is one line inside a much larger recorded document, so
/// a drift there reads as a whole-fixture diff rather than a named version
/// disagreement, and `HEADWATER_BLESS=1` re-records over it without a word
/// said about the version (#308 shipped exactly this way). This asserts the
/// one field, by name, against the constant.
#[test]
fn the_plan_names_the_harness_by_the_shared_constant() {
    assert_eq!(
        regression().harness,
        headwater_resolve::release::ENGINE,
        "harness names this crate's own env!(\"CARGO_PKG_VERSION\") rather than the constant a \
         `requires_engine` range is read against"
    );
}

#[test]
fn the_record_over_the_transcript_is_recorded() {
    compare(
        &fixtures_dir().join("record.txt"),
        &record_of(&transcript("transcript.md")).render(ColorMode::Plain),
    );
}

/// Three recorded results, and the three are the fixture set that [the check layer](../../../../docs/spec/check-layer.md) asks
/// a correctness root for. The first satisfies every predicate form, the second
/// refutes every one, and the third refuses every one. A grader that returned
/// one verdict for everything passes exactly one of the three.
#[test]
fn every_predicate_form_is_recorded_satisfied_refuted_and_refused() {
    for (transcript_name, recorded) in [
        ("transcript.md", "grade.txt"),
        ("transcript-missed.md", "grade-missed.txt"),
        ("transcript-refused.md", "grade-refused.txt"),
    ] {
        compare(
            &fixtures_dir().join(recorded),
            &results_over(&transcript(transcript_name)).render(ColorMode::Plain),
        );
    }
}

// --- determinism, which is the only reproducibility a probe claims -----------

/// The claim the whole layer rests on: a probe result is a function of the
/// transcript, the expectations and the grader version. All three halves of
/// that are here, and each is the same bytes twice.
///
/// It is necessary and it is not sufficient. A grader that answered
/// `satisfied` to everything writes the same bytes twice as well, which is why
/// the recorded fixtures above exist and why this test is not the instrument.
#[test]
fn a_plan_a_record_and_a_grade_are_each_the_same_bytes_twice() {
    assert_eq!(
        regression().render(ColorMode::Plain),
        regression().render(ColorMode::Plain)
    );
    let source = transcript("transcript.md");
    assert_eq!(
        record_of(&source).render(ColorMode::Plain),
        record_of(&source).render(ColorMode::Plain)
    );
    assert_eq!(
        results_over(&source).render(ColorMode::Plain),
        results_over(&source).render(ColorMode::Plain)
    );
}

// --- the verdicts, by variant, so a message may be reworded ------------------

/// Every satisfied verdict names the thing in the transcript that satisfied
/// it. This is the property that earns the grader the right to grade, and it
/// is asserted over the witness rather than over the rendered sentence.
#[test]
fn every_satisfied_verdict_carries_a_witness_a_reader_can_check() {
    let results = results_over(&transcript("transcript.md"));
    assert_eq!(results.graded(), 5, "five forms, one session each");
    assert_eq!(results.satisfied(), 5);
    assert_eq!(results.refused(), 0);

    let witnesses: Vec<&Witness> = results
        .rows
        .iter()
        .flat_map(|row| &row.sessions)
        .filter_map(|graded| match &graded.verdict {
            Verdict::Satisfied(witness) => Some(witness),
            _ => None,
        })
        .collect();
    assert_eq!(witnesses.len(), 5);
    for witness in witnesses {
        match witness {
            Witness::Read { event, call, .. } => assert!(*event > 0 && *call > 0),
            Witness::NoneOf { calls, over } => assert!(*calls > 0 && *over > 0),
            Witness::Cites { event, .. } | Witness::Answered { event, .. } => assert!(*event > 0),
            Witness::Clean { event, .. } => assert!(*event > 0),
        }
    }
}

/// The absolute argument and the boundary, in the transcript rather than in a
/// unit test: a session driven from another working directory names the same
/// document, and a copy of it is a different document.
#[test]
fn an_opened_verdict_cites_the_call_that_named_the_document() {
    let results = results_over(&transcript("transcript.md"));
    let row = row_of(&results, "PROBE-FIX-opened");
    match &row.sessions[0].verdict {
        Verdict::Satisfied(Witness::Read { call, argument, .. }) => {
            assert_eq!(*call, 2, "the first call named a copy and not the document");
            assert!(argument.starts_with('/'), "{argument}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_predicate_form_has_a_transcript_that_refutes_it() {
    let results = results_over(&transcript("transcript-missed.md"));
    assert_eq!(results.graded(), 5);
    assert_eq!(results.satisfied(), 0, "not one of the five is satisfied");
    for (probe, expected) in [
        ("PROBE-FIX-opened", "NeverRead"),
        ("PROBE-FIX-answered", "Outside"),
        ("PROBE-FIX-not-opened", "Read"),
        ("PROBE-FIX-cited", "NeverCited"),
        ("PROBE-FIX-patched", "OracleReported"),
    ] {
        let row = row_of(&results, probe);
        let Verdict::NotSatisfied(miss) = &row.sessions[0].verdict else {
            panic!("{probe}: {:?}", row.sessions[0].verdict);
        };
        let named = match miss {
            Miss::NeverRead { .. } => "NeverRead",
            Miss::Read { .. } => "Read",
            Miss::NeverCited { .. } => "NeverCited",
            Miss::NoAnswerGiven => "NoAnswerGiven",
            Miss::Outside { .. } => "Outside",
            Miss::Wrong { .. } => "Wrong",
            Miss::OracleReported { .. } => "OracleReported",
            Miss::NothingProduced => "NothingProduced",
            Miss::CheckRefused { .. } => "CheckRefused",
        };
        assert_eq!(named, expected, "{probe}");
    }
}

/// A `patched` session that produced nothing is not satisfied, and the reason
/// says the oracle had nothing to read rather than that it reported over zero
/// artifacts (#980).
#[test]
fn a_patched_session_that_produced_nothing_says_so() {
    let source = transcript("transcript.md").replace(
        "- probe: PROBE-FIX-patched\n  session: 1\n  calls: []\n  produced:\n    - path: out/patch.md\n      result: sha256:e\n      cites: []\n      findings: []\n",
        "- probe: PROBE-FIX-patched\n  session: 1\n  calls: []\n  produced: []\n",
    );
    assert!(
        source.contains("PROBE-FIX-patched\n  session: 1\n  calls: []\n  produced: []"),
        "the fixture no longer carries the patched event this case edits"
    );
    let results = results_over(&source);
    let row = row_of(&results, "PROBE-FIX-patched");
    assert_eq!(
        row.sessions[0].verdict,
        Verdict::NotSatisfied(Miss::NothingProduced),
    );
    assert!(row.sessions[0]
        .verdict
        .because()
        .contains("produced no artifact"));
}

/// A `patched` session graded against a command oracle (#1834), over the two
/// shapes of event the transform can write for a session that produced code
/// and a README. Until #1980 the grader was satisfied by any artifact whose
/// findings lacked the oracle, so the recorder puts the whole-oracle finding
/// on every artifact, or a session whose code did not compile passed on its
/// README. Since #1980 one artifact that carries the oracle fails the session.
#[test]
fn a_command_oracle_fails_a_session_when_any_artifact_carries_it() {
    let mut selected = regression().selected;
    let patched = selected
        .iter_mut()
        .find(|probe| probe.id == "PROBE-FIX-patched")
        .expect("the fixture selects the patched probe");
    patched.oracle = Some("test:fixture-tests".to_string());
    let artifact = "    - path: out/patch.md\n      result: sha256:e\n      cites: []\n      \
                    findings: []\n";
    let event = |code: &str, readme: &str| {
        transcript("transcript.md").replace(
            artifact,
            &format!(
                "    - path: src/lib.rs\n      result: sha256:e\n      cites: []\n      \
                 findings: {code}\n    - path: README.md\n      result: sha256:f\n      \
                 cites: []\n      findings: {readme}\n"
            ),
        )
    };
    let on_both = "[\"test:build\", \"test:fixture-tests\"]";
    let source = event(on_both, on_both);
    assert!(
        source.contains("path: README.md"),
        "the fixture still carries the patched event"
    );
    let row_verdict = |source: &str| {
        let results = Results::over(&record_of(source), &selected);
        row_of(&results, "PROBE-FIX-patched").sessions[0]
            .verdict
            .clone()
    };
    assert!(
        matches!(
            row_verdict(&source),
            Verdict::NotSatisfied(Miss::OracleReported { .. })
        ),
        "{:?}",
        row_verdict(&source)
    );
    // The finding on the matched `.rs` alone, and the README clean. Before
    // #1980 the grader passed it on the README; now the `.rs` fails it.
    assert!(
        matches!(
            row_verdict(&event(on_both, "[]")),
            Verdict::NotSatisfied(Miss::OracleReported { ref artifact, reported: 1, artifacts: 2, .. })
                if artifact == "src/lib.rs"
        ),
        "{:?}",
        row_verdict(&event(on_both, "[]"))
    );
    // A diagnostic is not the oracle: `test:build` alone on both passes.
    assert!(matches!(
        row_verdict(&event("[\"test:build\"]", "[\"test:build\"]")),
        Verdict::Satisfied(_)
    ));
}

/// An answer inside the closed set and outside the expected value is wrong,
/// and never satisfied. Before #1229 the grader tested membership in the set,
/// so the one probe on the shelf passed every word its task offered.
#[test]
fn an_in_domain_answer_that_is_not_the_expected_one_is_not_satisfied() {
    let source = transcript("transcript.md");
    assert_eq!(source.matches("answer: \"no\"").count(), 1);
    let results = results_over(&source.replace("answer: \"no\"", "answer: \"yes\""));
    let row = row_of(&results, "PROBE-FIX-answered");
    let verdict = &row.sessions[0].verdict;
    assert!(
        matches!(verdict, Verdict::NotSatisfied(Miss::Wrong { .. })),
        "`yes` is in the set and is not the expected value: {verdict:?}"
    );
    let said = match verdict {
        Verdict::NotSatisfied(miss) => miss.to_string(),
        _ => String::new(),
    };
    assert!(said.contains("expects `no`"), "{said}");
}

/// The six refusals, which are the six places a grader that wanted a number
/// could have returned a green one.
#[test]
fn a_key_the_recorder_never_wrote_reaches_a_refusal_and_never_a_pass() {
    let source = transcript("transcript-refused.md");
    let results = results_over(&source);
    assert_eq!(results.graded(), 0, "not one session reached a verdict");
    assert_eq!(results.satisfied(), 0);
    assert!(
        results.rate().is_none(),
        "a rate over nothing is a number about nothing"
    );

    for (probe, expected) in [
        ("PROBE-FIX-opened", NoVerdict::Unrecorded { what: "calls" }),
        (
            "PROBE-FIX-answered",
            NoVerdict::Unrecorded { what: "answer" },
        ),
        ("PROBE-FIX-not-opened", NoVerdict::NothingObserved),
        (
            "PROBE-FIX-cited",
            NoVerdict::Unrecorded { what: "produced" },
        ),
        (
            "PROBE-FIX-patched",
            NoVerdict::NotChecked {
                artifact: "out/patch.md".into(),
            },
        ),
    ] {
        let row = row_of(&results, probe);
        assert_eq!(
            row.sessions[0].verdict,
            Verdict::Refused(expected),
            "{probe}"
        );
    }

    // The sixth: a probe the selection carries and the transcript never names.
    let without = source.replace(
        "- probe: PROBE-FIX-answered\n  session: 1\n  calls: []\n  produced: []\n",
        "",
    );
    let results = results_over(&without);
    let row = row_of(&results, "PROBE-FIX-answered");
    assert_eq!(row.sessions[0].verdict, Verdict::Refused(NoVerdict::NotRun));
}

/// A transcript the intake refused reaches no grader, which is the input
/// contract this component inherited rather than restated.
#[test]
fn a_refused_transcript_produces_no_verdict_at_all() {
    let results = results_over(&transcript("transcript-with-prose.md"));
    assert!(results.unusable.is_some());
    assert!(results.rows.is_empty());
    assert!(results
        .render(ColorMode::Plain)
        .contains("reached no grader"));
}

/// Three refusals that no transcript can provoke, because `headwater probe
/// plan` stops the run before one is recorded. The grader holds them anyway: a
/// caller that assembled a selection by hand is a caller the plan never saw,
/// and a component that trusted its caller for the `patched` sentinel would
/// pass the one case [HW-OBL-0123] says must be refused.
#[test]
fn the_grader_refuses_a_selection_the_plan_would_not_have_produced() {
    let one = |expectation: Expectation, oracle: Option<&str>, answers: Vec<String>| Selected {
        path: "corpus/probes/0001-opened.md".into(),
        id: "PROBE-FIX-opened".into(),
        category: Category::Discovery,
        expectation,
        examines: vec![Examined {
            id: None,
            path: "corpus/probes/0002-answered.md".into(),
        }],
        oracle: oracle.map(str::to_string),
        answers,
        expected: Vec::new(),
        action: None,
        moments: Vec::new(),
    };
    let record = record_of(&transcript("transcript.md"));

    for (selected, expected) in [
        (
            one(Expectation::Patched, None, Vec::new()),
            NoVerdict::OracleUndeclared,
        ),
        (
            one(Expectation::Answered, None, Vec::new()),
            NoVerdict::AnswersUndeclared,
        ),
        (
            Selected {
                expected: vec!["no".into(), "yes".into()],
                ..one(Expectation::Answered, None, vec!["no".into(), "yes".into()])
            },
            NoVerdict::AnswersUndeclared,
        ),
        (
            one(Expectation::Cited, None, Vec::new()),
            NoVerdict::NothingCitable { over: 1 },
        ),
    ] {
        let results = Results::over(&record, std::slice::from_ref(&selected));
        assert_eq!(
            results.rows[0].sessions[0].verdict,
            Verdict::Refused(expected)
        );
    }
}

/// The denominator, stated where a reader of the report sees it. A refused
/// session is outside both halves of the fraction, so a run that refused four
/// of five sessions reports a rate over one and says so.
#[test]
fn the_rate_is_over_the_graded_sessions_and_names_what_it_left_out() {
    let results = results_over(&transcript("transcript.md"));
    let rendered = results.render(ColorMode::Plain);
    assert!(rendered.contains("5 of 5 graded sessions"), "{rendered}");
    assert!(rendered.contains("95% interval"), "{rendered}");
    assert!(
        rendered.contains("The denominator is the graded sessions"),
        "{rendered}"
    );
}

fn row_of<'a>(results: &'a Results, probe: &str) -> &'a headwater_probe::grade::Row {
    results
        .rows
        .iter()
        .find(|row| row.probe == probe)
        .unwrap_or_else(|| panic!("{probe} is not in the results"))
}

// --- the budget, which is the reason the harness exists ----------------------

#[test]
fn the_regression_tier_clears_its_ceiling_and_the_campaign_tier_does_not() {
    let plan = regression();
    assert!(plan.runs(), "{:?}", plan.refusal);
    assert_eq!(plan.sessions, 5, "five probes, one arm, one repetition");
    assert_eq!(plan.projected, 125);

    let campaign = plan_at(Tier::Campaign, &Narrowing::default());
    assert_eq!(
        campaign.refusal,
        Some(Refusal::OverBudget {
            sessions: 580,
            projected: 14500,
            budget: 100,
        }),
        "a run that does not happen is the cheaper error"
    );
}

#[test]
fn a_campaign_narrowed_to_one_arm_is_refused() {
    let plan = plan_at(
        Tier::Campaign,
        &Narrowing {
            arm: Some(Arm::Present),
            ..Narrowing::default()
        },
    );
    assert_eq!(plan.refusal, Some(Refusal::CampaignNarrowed));
}

/// The fixture declaration with the four component arms of #1472 on the
/// campaign tier, each with its delta. `with` replaces one line of the
/// component block, so a case changes one delta and keeps the rest.
fn layer_budgets(with: &[(&str, &str)]) -> Budgets {
    let source =
        std::fs::read_to_string(fixtures_dir().join("probe.yml")).expect("the budget declaration");
    let mut block = String::from(
        "    components:\n      no-hook: [.claude/hooks/intent.sh]\n      no-skills: [.claude/skills]\n      no-claude-md: [CLAUDE.md]\n      mcp: [.mcp.json]\n",
    );
    for (from, to) in with {
        assert!(block.contains(from), "{from}");
        block = block.replace(from, to);
    }
    let campaign =
        "    arms: [present, absent]\n    ablation: [CLAUDE.md, .claude, .githooks, .headwater]\n";
    assert!(source.contains(campaign), "the fixture campaign tier");
    let source = source.replacen(
        campaign,
        &format!(
            "    arms: [present, absent, no-hook, no-skills, no-claude-md, mcp]\n    ablation: [CLAUDE.md, .claude, .githooks, .headwater]\n{block}"
        ),
        1,
    );
    Budgets::read(&source).expect("the declaration with component arms reads")
}

fn layer_plan(budgets: &Budgets, narrowing: &Narrowing) -> Plan {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let graph = fixture_graph(&root, &taken);
    Plan::over(
        &taken,
        &graph,
        &Config::default(),
        &Shape::read(&root).expect("the shape reads"),
        budgets,
        LOCK,
        Tier::Campaign,
        narrowing,
    )
}

#[test]
fn a_campaign_with_component_arms_prices_every_arm() {
    // Five fixture probes, six arms, 58 repetitions: three times the sessions
    // of the pair, and the plan is priced before it is refused.
    let plan = layer_plan(&layer_budgets(&[]), &Narrowing::default());
    assert_eq!(plan.arms.len(), 6);
    assert_eq!(
        plan.refusal,
        Some(Refusal::OverBudget {
            sessions: 1740,
            projected: 43500,
            budget: 100,
        })
    );
    assert!(plan
        .render(ColorMode::Plain)
        .contains("arms: [present, absent, no-hook, no-skills, no-claude-md, mcp]"));
}

#[test]
fn a_component_arm_that_removes_a_probe_s_document_refuses_the_plan() {
    // The absent arm's rule, held for a component arm: `no-skills` here
    // removes the fixture corpus's probe directory, and a session of that arm
    // could not open the document four fixture probes name.
    let plan = layer_plan(
        &layer_budgets(&[("no-skills: [.claude/skills]", "no-skills: [corpus/probes]")]),
        &Narrowing::default(),
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::ComponentExamined {
            probe: "PROBE-FIX-cited".into(),
            path: "corpus/probes/0002-answered.md".into(),
            entry: "corpus/probes".into(),
            arm: Arm::NoSkills,
        })
    );
    // The refusal names the arm at fault and never the absent arm, which
    // here removes nothing any probe reads.
    let message = plan.refusal.as_ref().expect("refused").to_string();
    assert!(
        message.contains("`no-skills` arm removes `corpus/probes`"),
        "{message}"
    );
    assert!(!message.contains("absent arm"), "{message}");
    // An adding arm removes nothing, so the same path under `mcp` passes the
    // rule and the plan reaches its ceiling.
    let plan = layer_plan(
        &layer_budgets(&[("mcp: [.mcp.json]", "mcp: [corpus/probes]")]),
        &Narrowing::default(),
    );
    assert!(
        matches!(plan.refusal, Some(Refusal::OverBudget { .. })),
        "{:?}",
        plan.refusal
    );
}

#[test]
fn a_campaign_narrowed_to_an_arm_it_does_not_run_names_that_arm() {
    // The pair without components, asked for a component arm: the refusal
    // names the arm and what the tier runs, not the narrowing.
    let plan = plan_at(
        Tier::Campaign,
        &Narrowing {
            arm: Some(Arm::NoHook),
            ..Narrowing::default()
        },
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::ArmNotDeclared {
            tier: Tier::Campaign,
            arm: Arm::NoHook,
            declared: vec![Arm::Present, Arm::Absent],
        })
    );
    // A declared component arm alone is still a narrowed campaign.
    let plan = layer_plan(
        &layer_budgets(&[]),
        &Narrowing {
            arm: Some(Arm::NoHook),
            ..Narrowing::default()
        },
    );
    assert_eq!(plan.refusal, Some(Refusal::CampaignNarrowed));
}

/// The documentation tier's absent arm removes the fixture corpus's `probes`
/// directory, and four of the five fixture probes have a predicate over a
/// document under it. A session in that arm cannot open or cite a document it
/// never had, so a rate over those probes measures the ablation and not the
/// documents. The plan refuses, by name, before the budget is looked at: an
/// `OverBudget` here would hide the reason the run cannot measure the claim at
/// any price.
#[test]
fn a_documentation_plan_refuses_a_probe_whose_document_its_absent_arm_removes() {
    let plan = plan_at(Tier::Documentation, &Narrowing::default());
    assert_eq!(
        plan.refusal,
        Some(Refusal::AblatedExamined {
            probe: "PROBE-FIX-cited".into(),
            path: "corpus/probes/0002-answered.md".into(),
            entry: "corpus/probes".into(),
        }),
        "the first probe by identifier whose predicate names a removed document"
    );
    assert!(
        !plan.refusal.as_ref().is_some_and(Refusal::stops_a_grade),
        "a plan-time policy refusal, like a campaign narrowed to one arm"
    );

    // `--category sufficiency` keeps `cited` beside `answered` and `patched`,
    // and the refusal still names it.
    let sufficiency = plan_at(
        Tier::Documentation,
        &Narrowing {
            category: Some(Category::Sufficiency),
            ..Narrowing::default()
        },
    );
    assert!(
        matches!(
            &sufficiency.refusal,
            Some(Refusal::AblatedExamined { probe, .. }) if probe == "PROBE-FIX-cited"
        ),
        "{:?}",
        sufficiency.refusal
    );

    // The campaign's ablation removes the governance paths and not `probes`,
    // so the same selection reaches the ceiling and nothing else.
    let campaign = plan_at(Tier::Campaign, &Narrowing::default());
    assert!(
        matches!(campaign.refusal, Some(Refusal::OverBudget { .. })),
        "{:?}",
        campaign.refusal
    );
}

/// The instrument is removed from every arm, the present arm of the regression
/// tier too, because a probe document states its own expected answer. So a
/// probe whose predicate names a document under it is refused at every tier:
/// no session of any arm could open it.
#[test]
fn a_probe_whose_document_the_instrument_removes_is_refused_at_every_tier() {
    let source =
        std::fs::read_to_string(fixtures_dir().join("probe.yml")).expect("the budget declaration");
    // The additive tier (#1774) is declared too, with the one scenario it
    // needs, so that its scenario arm is held to the instrument as every arm
    // is: the examined-target rule it skips is the layers', not this one.
    let budgets = Budgets::read(&format!(
        "instrument: [corpus/probes]\n{source}  additive:\n    budget_cents: 0\n    \
         session_cost_cents: 50\n    repetitions: 55\n    arms: [scenario-0]\n\
         layers:\n  docs:\n    paths: [corpus]\n\
         scenarios:\n  0:\n    block: answer-once\n    layers: []\n"
    ))
    .expect("the declaration reads");
    for tier in Tier::ALL {
        let plan = plan_against(tier, &budgets);
        assert_eq!(
            plan.refusal,
            Some(Refusal::InstrumentExamined {
                probe: "PROBE-FIX-cited".into(),
                path: "corpus/probes/0002-answered.md".into(),
                entry: "corpus/probes".into(),
            }),
            "{}",
            tier.name()
        );
        assert!(!plan.refusal.as_ref().is_some_and(Refusal::stops_a_grade));
    }
}

/// A plan refused before its sessions were counted prints no cost section.
///
/// Four refusals return after the envelope's budget is read and before the
/// sessions are counted. Each one used to print `0 sessions` and `$0.00`
/// against the ceiling, which reads as a run that costs nothing rather than as
/// a run that was never priced. A plan over budget is priced, and its numbers
/// are its reason, so it keeps the section.
#[test]
fn a_refused_plan_prints_no_cost_it_never_computed() {
    let source =
        std::fs::read_to_string(fixtures_dir().join("probe.yml")).expect("the budget declaration");
    let instrumented = Budgets::read(&format!("instrument: [corpus/probes]\n{source}"))
        .expect("the declaration reads");
    let refused = [
        (
            "ablated",
            plan_at(Tier::Documentation, &Narrowing::default()),
        ),
        ("instrument", plan_against(Tier::Regression, &instrumented)),
        (
            "campaign narrowed",
            plan_at(
                Tier::Campaign,
                &Narrowing {
                    arm: Some(Arm::Present),
                    ..Narrowing::default()
                },
            ),
        ),
        (
            "arm not declared",
            plan_at(
                Tier::Regression,
                &Narrowing {
                    arm: Some(Arm::Absent),
                    ..Narrowing::default()
                },
            ),
        ),
        // Refused before the envelope is read, and never priced either.
        (
            "zero repetitions",
            plan_at(
                Tier::Campaign,
                &Narrowing {
                    repetitions: Some(0),
                    ..Narrowing::default()
                },
            ),
        ),
    ];
    let mut priced = Vec::new();
    for (case, plan) in &refused {
        let refusal = plan.refusal.as_ref().expect("the plan refuses");
        let expected = match *case {
            "ablated" => matches!(refusal, Refusal::AblatedExamined { .. }),
            "instrument" => matches!(refusal, Refusal::InstrumentExamined { .. }),
            "campaign narrowed" => matches!(refusal, Refusal::CampaignNarrowed),
            "arm not declared" => matches!(refusal, Refusal::ArmNotDeclared { .. }),
            _ => matches!(refusal, Refusal::RepetitionsZero),
        };
        assert!(expected, "{case}: refused for another reason: {refusal:?}");
        let report = plan.render(ColorMode::Plain);
        assert!(
            report.contains("## This run does not start"),
            "{case}:\n{report}"
        );
        assert!(report.contains(&refusal.to_string()), "{case}:\n{report}");
        if report.contains("## The cost") || report.contains(" sessions, at a declared ") {
            priced.push(*case);
        }
    }
    assert!(
        priced.is_empty(),
        "a refused plan prints a cost it never computed: {priced:?}"
    );

    // The campaign reaches the ceiling, so its numbers are the reason it
    // refuses and the cost section stays.
    let over = plan_at(Tier::Campaign, &Narrowing::default());
    assert!(
        matches!(over.refusal, Some(Refusal::OverBudget { .. })),
        "{:?}",
        over.refusal
    );
    assert!(over.sessions > 0);
    let report = over.render(ColorMode::Plain);
    assert!(report.contains("## The cost"), "{report}");
    assert!(
        report.contains(&format!("= {} sessions, at a declared ", over.sessions)),
        "{report}"
    );
    assert!(report.contains("## This run does not start"), "{report}");
}

/// An arm the tier does not declare refuses, rather than silently planning the
/// arm the tier does declare.
///
/// The `regression` envelope carries `present` alone. Narrowing it to `absent`
/// selects nothing, and the plan used to put the tier's own list back and
/// print `arms: [present]` under a command line that asked for `absent`.
#[test]
fn an_arm_the_tier_does_not_declare_refuses_rather_than_planning_the_other_one() {
    let plan = plan_at(
        Tier::Regression,
        &Narrowing {
            arm: Some(Arm::Absent),
            ..Narrowing::default()
        },
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::ArmNotDeclared {
            tier: Tier::Regression,
            arm: Arm::Absent,
            declared: vec![Arm::Present],
        }),
    );
    assert!(plan.arms.is_empty(), "a refused narrowing plans no arm");
}

/// The measurement [#337](https://github.com/headwater-ai/headwater/issues/337)
/// made, held as a case.
///
/// Three captures of `headwater probe plan` — unnarrowed, `--arm present` and
/// `--arm absent` — compared byte for byte and all three identical. The case
/// above would pass on the enum alone. This one fails for the reason the issue
/// is about: the caller could not tell what they had asked for from what came
/// back.
#[test]
fn a_narrowed_plan_is_not_the_plan_the_caller_would_have_got_by_asking_for_nothing() {
    let asked_for_nothing = regression().render(ColorMode::Plain);
    let asked_for_absent = plan_at(
        Tier::Regression,
        &Narrowing {
            arm: Some(Arm::Absent),
            ..Narrowing::default()
        },
    )
    .render(ColorMode::Plain);
    assert_ne!(
        asked_for_nothing, asked_for_absent,
        "an undeclared arm handed back the plan of a run nobody asked for"
    );

    // And the arm the tier does declare still plans, so the case above is the
    // narrowing and not the flag.
    let asked_for_present = plan_at(
        Tier::Regression,
        &Narrowing {
            arm: Some(Arm::Present),
            ..Narrowing::default()
        },
    );
    assert_eq!(asked_for_present.refusal, None);
    assert_eq!(asked_for_present.arms, vec![Arm::Present]);
}

#[test]
fn a_category_that_no_probe_declares_refuses_rather_than_planning_nothing() {
    let plan = plan_at(
        Tier::Regression,
        &Narrowing {
            category: Some(Category::Consistency),
            ..Narrowing::default()
        },
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::SelectionEmpty {
            category: Some(Category::Consistency),
            action: None,
            moment: None,
        }),
        "an empty selection is a run over a denominator nobody declared"
    );
}

#[test]
fn the_seed_is_recorded_as_the_caller_stated_it() {
    let plan = plan_at(
        Tier::Regression,
        &Narrowing {
            seed: 7,
            ..Narrowing::default()
        },
    );
    assert_eq!(plan.seed, 7);
    assert_eq!(
        plan.selection,
        regression().selection,
        "the seed rotates the phrasing and never the selection, so the two are \
         separable in a comparison"
    );
}

// --- the refusals a probe document can provoke -------------------------------
//
// Each case edits one facet of one fixture probe in memory. The document on
// disk stays well-formed, because a fixture corpus that shipped a broken probe
// would report the same defect through every other test in this file.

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

fn plan_over_probe(edit: &dyn Fn(&str) -> String) -> Plan {
    let directory = Scratch(std::env::temp_dir().join(format!(
        "headwater-probe-fixture-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    )));
    let shelf = directory.join("corpus/probes");
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&shelf).expect("the scratch shelf");
    for name in ["0001-opened.md", "0002-answered.md"] {
        let source = std::fs::read_to_string(fixtures_dir().join("corpus/probes").join(name))
            .expect("the fixture probe");
        std::fs::write(shelf.join(name), edit(&source)).expect("the scratch probe");
    }
    let scratch = Corpus::new(directory.to_path_buf(), "corpus");
    let root = taxonomy_map();
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let taken = census::take(&scratch, &taxonomy);
    let declarations = Declarations::read(&root).expect("the declarations read");
    let config = Config::default();
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&scratch),
        &scratch,
        &config,
    );
    let plan = Plan::over(
        &taken,
        &graph,
        &config,
        &Shape::read(&root).expect("the shape reads"),
        &budgets(),
        LOCK,
        Tier::Regression,
        &Narrowing::default(),
    );
    let _ = std::fs::remove_dir_all(&directory);
    plan
}

/// The refusal a `patched` probe gets when it grades against `oracle`.
fn patched_against(oracle: &str) -> Option<Refusal> {
    plan_over_probe(&|source| {
        source
            .replace("expectation: opened", "expectation: patched")
            .replace("oracle: \"none\"", &format!("oracle: {oracle}"))
    })
    .refusal
}

/// A declared command oracle plans exactly as a carried rule does (#1834).
///
/// The edit names the oracle in both scratch probes, and only the first is
/// made `patched`. So a plan that admits the patched probe's oracle reaches
/// the second probe, and refuses it for naming an oracle it does not use.
#[test]
fn a_patched_probe_naming_a_declared_command_oracle_plans() {
    for oracle in [
        "section.required.missing",
        "test:fixture-tests",
        "command:fixture-command",
    ] {
        match patched_against(oracle) {
            Some(Refusal::OracleNotUsed { probe, rule, .. }) => {
                assert_eq!(probe, "PROBE-FIX-answered", "`{oracle}`");
                assert_eq!(rule, oracle);
            }
            other => panic!(
                "`{oracle}` is a carried rule or an oracle the fixture declares of its own \
                 parser, so the patched probe plans: {other:?}"
            ),
        }
    }
}

/// A `test:` or `command:` name that `oracles` does not declare of that parser
/// is refused (#1834). `test:build` and a case name are diagnostics of one
/// oracle and never an oracle: a probe graded on either passes a session whose
/// code does not compile, or whose case never ran.
#[test]
fn a_patched_probe_naming_an_undeclared_command_oracle_stops_the_run() {
    for oracle in [
        "test:undeclared",
        "test:build",
        "test:a::b",
        "command:undeclared",
        "test:fixture-command",
        "command:fixture-tests",
    ] {
        match patched_against(oracle) {
            Some(Refusal::OracleUnknown { rule, .. }) => assert_eq!(rule, oracle),
            other => panic!("`{oracle}` is not a declared oracle of its parser: {other:?}"),
        }
    }
}

#[test]
fn a_patched_probe_naming_a_rule_this_engine_does_not_carry_stops_the_run() {
    let plan = plan_over_probe(&|source| {
        source
            .replace("expectation: opened", "expectation: patched")
            .replace("oracle: \"none\"", "oracle: section.required.absent")
    });
    assert!(
        matches!(plan.refusal, Some(Refusal::OracleUnknown { .. })),
        "{:?}",
        plan.refusal
    );
}

#[test]
fn a_patched_probe_that_declares_the_sentinel_stops_the_run() {
    let plan =
        plan_over_probe(&|source| source.replace("expectation: opened", "expectation: patched"));
    assert!(
        matches!(plan.refusal, Some(Refusal::OracleUnnamed { .. })),
        "{:?}",
        plan.refusal
    );
}

#[test]
fn a_probe_that_is_not_the_oracle_route_may_not_name_a_rule() {
    let plan = plan_over_probe(&|source| {
        source.replace("oracle: \"none\"", "oracle: section.required.missing")
    });
    assert!(
        matches!(plan.refusal, Some(Refusal::OracleNotUsed { .. })),
        "a rule declared and never read is a key nobody audits: {:?}",
        plan.refusal
    );
}

#[test]
fn an_opened_probe_that_names_no_document_stops_the_run() {
    let plan = plan_over_probe(&|source| {
        source
            .replace("expectation: answered", "expectation: opened")
            .replace("expectation: not_opened", "expectation: opened")
    });
    assert!(
        matches!(plan.refusal, Some(Refusal::ExpectationNamesNothing { .. })),
        "`opened` over an empty set is never satisfied, so the rate would report \
         the declaration: {:?}",
        plan.refusal
    );
}

/// A plan that refused composed no read set, and an empty digest is not a read
/// set that covers nothing.
///
/// `Plan::over` returns from inside the loop that composes the selection, so a
/// refusal leaves the read set empty. A comparison against an empty digest
/// reports every committed result as voided by a refusal that has nothing to do
/// with the tree, which is what a hand run of `headwater probe stale` over a
/// half-copied corpus printed before this guard existed.
#[test]
fn a_plan_that_composed_no_read_set_decides_nothing_about_a_result() {
    let plan = plan_over_probe(&|source| {
        source
            .replace("expectation: answered", "expectation: opened")
            .replace("expectation: not_opened", "expectation: opened")
    });
    assert!(
        plan.read_set.is_empty(),
        "this refusal composed a read set, so it tests the wrong thing: {:?}",
        plan.refusal
    );
    let root = taxonomy_map();
    let taken = census_at(&root, &fixtures_dir());
    let source =
        std::fs::read_to_string(fixtures_dir().join(COMMITTED)).expect("the committed transcript");
    let staleness = Staleness::over(&record_of(&source), &plan, &taken);
    assert_eq!(staleness.verdict(), Stale::Unusable);
    let report = staleness.render(ColorMode::Plain);
    assert!(report.contains("composed no read set"), "{report}");
    assert!(
        !report.contains(VOIDED),
        "a refused plan reports a result as stale:\n{report}"
    );
}

#[test]
fn an_answered_probe_that_declares_no_closed_set_stops_the_run() {
    let plan = plan_over_probe(&|source| source.replace("answers: [yes, no]", "answers: []"));
    assert!(
        matches!(plan.refusal, Some(Refusal::AnswersUndeclared { .. })),
        "a probe with no declared set is satisfied by every string a session returns: {:?}",
        plan.refusal
    );
}

/// The closed set is the domain a recorder extracts a value from, and the
/// expected value is the one that satisfies. A probe whose expected values are
/// every value of its set is satisfied by every in-domain answer, which is the
/// rate #1229 found for the tombstone probe: 1 of 1 answered probes on the
/// shelf.
#[test]
fn an_answered_probe_that_expects_every_value_of_its_set_stops_the_run() {
    let plan = plan_over_probe(&|source| source.replace("expected: [no]", "expected: [no, yes]"));
    assert!(
        matches!(plan.refusal, Some(Refusal::ExpectedEveryAnswer { .. })),
        "an expected set that equals the domain passes every answer the task offers: {:?}",
        plan.refusal
    );
}

/// A set of one value is the same defect at its smallest: the one word the
/// recorder can extract is the one that satisfies, so every recorded answer
/// passes. #1010 added two shelf probes of that shape before #1229 landed.
#[test]
fn an_answered_probe_whose_set_is_its_one_expected_value_stops_the_run() {
    let plan = plan_over_probe(&|source| source.replace("answers: [yes, no]", "answers: [no]"));
    assert!(
        matches!(plan.refusal, Some(Refusal::ExpectedEveryAnswer { .. })),
        "a one-word set that is expected passes every answer a recorder can extract: {:?}",
        plan.refusal
    );
}

#[test]
fn an_answered_probe_that_expects_nothing_stops_the_run() {
    let plan = plan_over_probe(&|source| source.replace("expected: [no]\n", ""));
    assert!(
        matches!(plan.refusal, Some(Refusal::ExpectedUndeclared { .. })),
        "a set with no expected value says nothing about which answer is right: {:?}",
        plan.refusal
    );
}

#[test]
fn an_answered_probe_that_expects_a_value_outside_its_set_stops_the_run() {
    let plan = plan_over_probe(&|source| source.replace("expected: [no]", "expected: [maybe]"));
    let refusal = plan.refusal.as_ref().map(ToString::to_string);
    assert!(
        matches!(plan.refusal, Some(Refusal::ExpectedOutsideAnswers { .. }))
            && refusal
                .as_deref()
                .is_some_and(|said| said.contains("`maybe`")),
        "a recorder extracts only in-domain values, so an expected value outside the set is \
         never met: {refusal:?}"
    );
}

#[test]
fn a_probe_that_reads_no_answer_may_not_declare_a_closed_set() {
    let plan = plan_over_probe(&|source| {
        source.replace(
            "`opened` over the document it names.",
            "`opened` over the document it names.\n\n```yaml\nanswers: [yes, no]\n```",
        )
    });
    assert!(
        matches!(plan.refusal, Some(Refusal::AnswersNotUsed { .. })),
        "a set declared and never read is a key nobody audits: {:?}",
        plan.refusal
    );
}

#[test]
fn a_category_outside_the_closed_set_stops_the_run() {
    let plan = plan_over_probe(&|source| {
        source.replace("probe_category: discovery", "probe_category: vibes")
    });
    assert!(
        matches!(plan.refusal, Some(Refusal::Undeclared { .. })),
        "{:?}",
        plan.refusal
    );
}

// --- the action and the moments of HW-DR-0112 (#1873) ------------------------

fn selected_ids(plan: &Plan) -> Vec<&str> {
    plan.selected
        .iter()
        .map(|selected| selected.id.as_str())
        .collect()
}

/// The case #1873 exists for: a `write.sh` screen needs the probes that pass
/// the write moment, and a probe passes it when `write` is one item of its
/// `moments` list. `PROBE-FIX-opened` passes `[read]` alone, so a narrowing
/// that read the list as one scalar, or matched any moment, selects it too.
#[test]
fn a_moment_narrows_the_selection_to_the_probes_whose_list_holds_it() {
    let plan = plan_at(
        Tier::Regression,
        &Narrowing {
            moment: Some("write".to_string()),
            ..Narrowing::default()
        },
    );
    assert_eq!(plan.refusal, None, "{:?}", plan.refusal);
    assert_eq!(selected_ids(&plan), ["PROBE-FIX-cited"]);

    let read = plan_at(
        Tier::Regression,
        &Narrowing {
            moment: Some("read".to_string()),
            ..Narrowing::default()
        },
    );
    assert_eq!(selected_ids(&read), ["PROBE-FIX-cited", "PROBE-FIX-opened"]);
}

#[test]
fn an_action_narrows_the_selection_to_the_probes_that_declare_it() {
    let plan = plan_at(
        Tier::Regression,
        &Narrowing {
            action: Some("ask_or_locate".to_string()),
            ..Narrowing::default()
        },
    );
    assert_eq!(plan.refusal, None, "{:?}", plan.refusal);
    assert_eq!(
        selected_ids(&plan),
        [
            "PROBE-FIX-answered",
            "PROBE-FIX-not-opened",
            "PROBE-FIX-opened"
        ]
    );
    let opened = plan
        .selected
        .iter()
        .find(|selected| selected.id == "PROBE-FIX-opened")
        .expect("the opened probe");
    assert_eq!(opened.action.as_deref(), Some("ask_or_locate"));
    assert_eq!(opened.moments, ["read"]);
}

#[test]
fn an_action_and_a_moment_narrow_together() {
    let plan = plan_at(
        Tier::Regression,
        &Narrowing {
            action: Some("ask_or_locate".to_string()),
            moment: Some("write".to_string()),
            ..Narrowing::default()
        },
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::SelectionEmpty {
            category: None,
            action: Some("ask_or_locate".to_string()),
            moment: Some("write".to_string()),
        }),
        "no ask_or_locate probe passes the write moment"
    );
}

#[test]
fn a_moment_outside_the_closed_set_stops_the_run() {
    let plan =
        plan_over_probe(&|source| source.replace("moments: [read]", "moments: [read, bogus]"));
    assert_eq!(
        plan.refusal,
        Some(Refusal::Undeclared {
            path: "corpus/probes/0001-opened.md".to_string(),
            facet: "moments",
            found: Some("bogus".to_string()),
        })
    );
}

#[test]
fn an_action_outside_the_closed_set_stops_the_run() {
    let plan = plan_over_probe(&|source| source.replace("action: ask_or_locate", "action: wibble"));
    assert!(
        matches!(
            plan.refusal,
            Some(Refusal::Undeclared { facet: "action", found: Some(ref found), .. })
                if found == "wibble"
        ),
        "{:?}",
        plan.refusal
    );
}

/// The taxonomy requires `action` on the probe kind, so a probe without one is
/// a probe no action-narrowed run could ever select or exclude correctly.
#[test]
fn a_probe_without_an_action_stops_the_run() {
    let plan = plan_over_probe(&|source| source.replace("action: ask_or_locate\n", ""));
    assert!(
        matches!(
            plan.refusal,
            Some(Refusal::Undeclared {
                facet: "action",
                found: None,
                ..
            })
        ),
        "{:?}",
        plan.refusal
    );
}

/// One probe has one action. A list would let a probe count toward two rows
/// of the grid, and a denominator per row would double-count it.
#[test]
fn an_action_that_is_a_list_stops_the_run() {
    let plan = plan_over_probe(&|source| {
        source.replace(
            "action: ask_or_locate",
            "action: [ask_or_locate, repair_check]",
        )
    });
    assert!(
        matches!(
            plan.refusal,
            Some(Refusal::Undeclared {
                facet: "action",
                found: Some(_),
                ..
            })
        ),
        "{:?}",
        plan.refusal
    );
}

// --- the refusals a transcript can provoke -----------------------------------

/// The rule this fixture set exists for. [AI integration](../../../../docs/spec/ai-integration.md): the transcript "holds no model
/// prose. That omission is the enforcement." An omission nothing tests is a
/// claim, so the failing arm is a transcript with one extra key.
#[test]
fn a_key_outside_the_closed_set_refuses_the_transcript() {
    let record = record_of(&transcript("transcript-with-prose.md"));
    match record.refusal {
        Some(headwater_probe::intake::Refusal::KeyNotPermitted { ref key, .. }) => {
            assert_eq!(key, "reasoning");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        record.calls, 0,
        "a refused transcript reports nothing about the run it recorded"
    );
}

/// The same rule, in the third place a key can appear. The closed-key test ran
/// over an event and over a tool call and never over a produced artifact, so a
/// transcript could carry the model's account of itself in the one field the
/// grader was about to read. Only a component that read `produced` could find
/// it, which is why this case arrives with the grader.
#[test]
fn a_key_outside_the_closed_set_of_a_produced_artifact_refuses_the_transcript() {
    let source = transcript("transcript.md").replace(
        "    - path: out/report.md\n",
        "    - path: out/report.md\n      note: I cited it because the descriptor named it.\n",
    );
    let record = record_of(&source);
    match record.refusal {
        Some(headwater_probe::intake::Refusal::KeyNotPermitted { ref key, .. }) => {
            assert_eq!(key, "note");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_transcript_planned_against_another_taxonomy_is_refused_whole() {
    let source = transcript("transcript.md").replace("lock: sha256:fixture", "lock: sha256:other");
    assert!(
        matches!(
            record_of(&source).refusal,
            Some(headwater_probe::intake::Refusal::TaxonomyMoved { .. })
        ),
        "with no selection in hand nothing shows that the move left the probes alone, so a \
         rate over documents another taxonomy typed is a rate about another corpus"
    );
}

/// The fixture transcript, stamped with the selection and the read set the
/// fixture plan composes, so the only thing left to move is the lock.
fn planned_by_the_fixture(lock: &str, read_set: &str) -> String {
    let plan = regression();
    let recorded = transcript("transcript.md");
    let recorded_read_set = recorded
        .lines()
        .find_map(|line| line.strip_prefix("read_set: "))
        .expect("the fixture records a read set")
        .to_string();
    recorded
        .replace("lock: sha256:fixture", &format!("lock: {lock}"))
        .replace(
            "selection: sha256:fixture-selection",
            &format!("selection: {}", plan.selection),
        )
        .replace(
            &format!("read_set: {recorded_read_set}"),
            &format!("read_set: {read_set}"),
        )
}

fn record_over_the_fixture_selection(source: &str) -> Record {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let config = Config::default();
    let plan = regression();
    let tree = Tree {
        census: &taken,
        config: &config,
        lock: LOCK,
        selected: Some(&plan.selected),
    };
    Record::read(source, &tree)
}

/// #1292. The grader reads a lock through nothing but the probes and the
/// documents they examine, so a lock move that reaches none of them changes no
/// verdict. Refusing such a transcript voided a whole campaign batch on a
/// taxonomy change to a kind no probe of it read.
#[test]
fn a_moved_lock_the_read_set_does_not_see_leaves_the_transcript_gradable() {
    let plan = regression();
    let unmoved = record_over_the_fixture_selection(&planned_by_the_fixture(LOCK, &plan.read_set));
    let moved =
        record_over_the_fixture_selection(&planned_by_the_fixture("sha256:other", &plan.read_set));
    assert_eq!(moved.refusal, None, "{:?}", moved.refusal);
    assert_eq!(moved.lock_moved.as_deref(), Some("sha256:other"));
    assert_eq!(unmoved.lock_moved, None);
    assert_eq!(
        moved.events, unmoved.events,
        "a lock move the read set does not see reads every event the same"
    );
    assert!(
        moved
            .render(headwater_check::paint::ColorMode::Plain)
            .contains("planned against taxonomy sha256:other"),
        "a reader of the record is told the lock moved and why it still reads"
    );
}

/// #1292 for a run planned over a part of the selection. The read set the
/// intake composes is the part's, so a lock move that leaves the part's read
/// set alone leaves the transcript gradable, although the whole selection's
/// read set is not the one the transcript recorded.
#[test]
fn a_moved_lock_the_part_does_not_see_leaves_a_narrowed_transcript_gradable() {
    let source = planned_over_cited(&fixtures_dir());
    assert!(
        !source.contains(&format!("read_set: {}", regression().read_set)),
        "the part's read set is the whole selection's, so this proves nothing about the part"
    );
    let moved = record_over_the_fixture_selection(
        &source.replace(&format!("lock: {LOCK}\n"), "lock: sha256:other\n"),
    );
    assert_eq!(moved.refusal, None, "{:?}", moved.refusal);
    assert_eq!(moved.lock_moved.as_deref(), Some("sha256:other"));
}

/// #1338. A moved read set is always a document edit, because no lock move
/// changes the bytes of a document. Refusing the transcript dropped every paid
/// verdict on the first routine edit after an unrelated lock move, so the
/// transcript is graded and the record carries the recorded digest as a mark.
#[test]
fn a_moved_lock_whose_read_set_moved_keeps_every_verdict_and_is_marked() {
    let plan = regression();
    let recorded = "sha256:a-read-set-this-tree-does-not-compose";
    let unmoved = record_over_the_fixture_selection(&planned_by_the_fixture(LOCK, &plan.read_set));
    let moved =
        record_over_the_fixture_selection(&planned_by_the_fixture("sha256:other", recorded));
    assert_eq!(moved.refusal, None, "{:?}", moved.refusal);
    assert!(!moved.events.is_empty(), "the fixture records events");
    assert_eq!(
        moved.events, unmoved.events,
        "an edit to a document the probes read keeps every event the recording paid for"
    );
    assert_eq!(moved.read_set_moved.as_deref(), Some(recorded));
    assert_eq!(moved.lock_moved.as_deref(), Some("sha256:other"));
    let rendered = moved.render(headwater_check::paint::ColorMode::Plain);
    assert!(
        rendered.contains("the read set of its probes moved since the recording"),
        "a reader of the record is told the read set moved: {rendered}"
    );
    assert!(
        !rendered.contains(&plan.read_set),
        "the mark names no composed digest, so a second edit does not move the bytes: {rendered}"
    );
    assert!(
        !rendered.contains("reaches no document a verdict reads"),
        "the lock-moved sentence is false once the read set moved: {rendered}"
    );
}

/// #1338, the twin with the lock unmoved. The same edit is marked the same
/// way, so whether an edit keeps the evidence no longer turns on an unrelated
/// package publish.
#[test]
fn an_unmoved_lock_whose_read_set_moved_keeps_every_verdict_and_is_marked() {
    let plan = regression();
    let recorded = "sha256:a-read-set-this-tree-does-not-compose";
    let unmoved = record_over_the_fixture_selection(&planned_by_the_fixture(LOCK, &plan.read_set));
    let moved = record_over_the_fixture_selection(&planned_by_the_fixture(LOCK, recorded));
    assert_eq!(moved.refusal, None, "{:?}", moved.refusal);
    assert_eq!(moved.events, unmoved.events);
    assert_eq!(moved.read_set_moved.as_deref(), Some(recorded));
    assert_eq!(moved.lock_moved, None);
    assert_eq!(
        unmoved.read_set_moved, None,
        "an unmoved read set carries no mark"
    );
    let rendered = moved.render(headwater_check::paint::ColorMode::Plain);
    assert!(rendered.contains("the read set of its probes moved since the recording"));
    assert!(!rendered.contains(&plan.read_set), "{rendered}");
}

#[test]
fn an_identity_missing_the_served_version_is_refused() {
    let source = transcript("transcript.md").replace("served_version: a-model-20260701\n", "");
    assert_eq!(
        record_of(&source).refusal,
        Some(headwater_probe::intake::Refusal::Missing("served_version")),
        "a model name is not a pin"
    );
}

#[test]
fn a_run_that_recorded_no_cost_is_refused() {
    let source = transcript("transcript.md").replace("cost_cents: 41\n", "");
    assert_eq!(
        record_of(&source).refusal,
        Some(headwater_probe::intake::Refusal::Missing("cost_cents")),
        "the layer reports the cost of its own instrument or it reports a guess"
    );
}

#[test]
fn an_event_naming_a_probe_this_corpus_does_not_declare_does_not_count() {
    let record = record_of(&transcript("transcript.md"));
    assert!(record.refusal.is_none(), "{:?}", record.refusal);
    assert_eq!(record.read, 6);
    assert_eq!(record.rejected.len(), 1);
    assert_eq!(record.probes.len(), 5);
    assert_eq!(
        record.declared, 5,
        "the denominator is what the corpus declares and never what the run named"
    );
}

/// The seam to [#85](https://github.com/headwater-ai/headwater/issues/85),
/// asserted rather than described. A `Record` carries counts and refusals and
/// no verdict, so a grader written here would have to add a field, and this
/// test is what a reviewer of that change reads first.
#[test]
fn the_intake_grades_nothing() {
    let rendered = record_of(&transcript("transcript.md")).render(ColorMode::Plain);
    assert!(
        rendered.contains("It graded nothing"),
        "the report says so where a reader sees it"
    );
    for word in ["satisfied", "passed", "failed", "verdict:"] {
        assert!(
            !rendered.contains(word),
            "`{word}` in a record is a grader that arrived without an issue"
        );
    }
}

// --- the budget declaration, refused rather than defaulted -------------------

#[test]
fn a_budget_declaration_this_engine_cannot_read_names_the_path() {
    let refusal = Budgets::read("tiers: []").expect_err("a sequence is not a mapping of tiers");
    assert!(refusal.to_string().contains(budget::PATH));
}

// --- what a caller may grade a recorded run against --------------------------
//
// [#174](https://github.com/headwater-ai/headwater/issues/174): two components
// have now read the wrong value out of a plan, and both defects survived a full
// suite. `Plan::gradable` is the one route to a selection for grading, and the
// two cases below are the two arms it separates.

/// A plan that stopped partway holds a part of a selection, and no caller may
/// grade against it.
///
/// The second fixture probe declares a category outside the closed set, so
/// `Plan::over` returns after it has read the first one. The state that leaves
/// behind is the whole point: `selected` is **not** empty. A guard that tested
/// `selected.is_empty()` passed this plan through and graded a recorded run
/// against the probes a planner reached before it gave up, which is a
/// denominator no document declares and one that moves with the order the paths
/// sort in. That is the defect #173 fixed in `headwater probe grade`, and until
/// this test nothing failed when it was put back.
#[test]
fn a_plan_that_stopped_partway_is_not_gradable_and_names_the_refusal() {
    let plan = plan_over_probe(&|source| {
        source.replace("probe_category: sufficiency", "probe_category: vibes")
    });
    assert!(
        matches!(plan.refusal, Some(Refusal::Undeclared { .. })),
        "the wrong refusal, so this tests the wrong thing: {:?}",
        plan.refusal
    );
    assert!(
        !plan.selected.is_empty(),
        "an empty selection makes this case indistinguishable from the one an          `is_empty` guard already caught, so it would prove nothing"
    );
    let refusal = plan
        .gradable()
        .expect_err("a partial selection is not a denominator");
    assert!(matches!(refusal, Refusal::Undeclared { .. }), "{refusal:?}");
}

/// A ceiling the run would have exceeded leaves the plan gradable.
///
/// The other arm, and the one a guard that stopped on every refusal would
/// break. `OverBudget` is decided after every probe has been read, so the
/// selection beside it is whole, and a grade of a run that already happened
/// spends nothing. A fix that returned `Err` here would stop grading every
/// recorded run whose corpus later outgrew its envelope.
#[test]
fn a_ceiling_the_run_would_have_exceeded_leaves_the_plan_gradable() {
    let plan = plan_at(Tier::Campaign, &Narrowing::default());
    assert!(
        matches!(plan.refusal, Some(Refusal::OverBudget { .. })),
        "{:?}",
        plan.refusal
    );
    let selected = plan
        .gradable()
        .expect("a cost is a fact about a run that has not happened");
    assert_eq!(selected.len(), plan.selected.len());
}

/// Every SGR sequence in a string, taken back off it.
fn stripped(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('\u{1b}') {
        out.push_str(&rest[..start]);
        match rest[start..].find('m') {
            Some(end) => rest = &rest[start + end + 1..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The colored plan strips to the plain plan, byte for byte.
///
/// Nothing in this briefing folds, so there is no early break to catch here.
/// What this holds is the other half: the color is added and no other byte
/// moves, which is what a recorded fixture of the plain plan already assumes
/// and nothing else states.
#[test]
fn the_colored_plan_strips_to_the_plain_plan() {
    let ansi = regression().render(ColorMode::Ansi);
    let plain = regression().render(ColorMode::Plain);
    assert!(
        ansi.contains('\u{1b}'),
        "the colored plan has to carry color, or this comparison holds nothing"
    );
    assert_eq!(stripped(&ansi), plain);
}

/// The colored staleness report strips to the plain one, byte for byte.
///
/// The plain report is the recorded `read-set.txt`, so this is what keeps the
/// mode `Staleness::render` took from moving a byte of it. The report carries a
/// verdict and member lines, so the `Info` and `Path` paints both reach it.
#[test]
fn the_colored_staleness_report_strips_to_the_plain_one() {
    let staleness = staleness_at(&fixtures_dir());
    let ansi = staleness.render(ColorMode::Ansi);
    let plain = staleness.render(ColorMode::Plain);
    assert!(
        ansi.contains('\u{1b}'),
        "the colored report has to carry color, or this comparison holds nothing"
    );
    assert_eq!(stripped(&ansi), plain);
}

/// `Role::Info` on the opening sentence of a verdict that stands.
///
/// This case and the three below it are one per paint site that the doc
/// comment of `Staleness::render` declares. Each asserts the painted bytes of
/// its own site, so a site set to `Plain` fails its own case. An assertion
/// that some escape byte appears passes on any sibling site.
#[test]
fn a_verdict_that_stands_paints_its_opening_sentence_as_info() {
    let staleness = staleness_at(&fixtures_dir());
    assert_eq!(staleness.verdict(), Stale::Stands);
    let wanted = paint(
        Role::Info,
        "Nothing this run read has moved.",
        ColorMode::Ansi,
    );
    let ansi = staleness.render(ColorMode::Ansi);
    assert!(ansi.contains(&wanted), "{ansi}");
}

/// `Role::Warn` on the opening words of a verdict that voids the result.
#[test]
fn a_stale_verdict_paints_its_opening_words_as_warn() {
    let at = copied("read-set-stale-warn");
    edit(
        &at,
        "corpus/probes/0002-answered.md",
        "# The session answers",
        "# The session answers the question",
    );
    let staleness = staleness_at(&at);
    assert_eq!(staleness.verdict(), Stale::SetMoved);
    let wanted = paint(Role::Warn, "**This result is stale.**", ColorMode::Ansi);
    let ansi = staleness.render(ColorMode::Ansi);
    assert!(ansi.contains(&wanted), "{ansi}");
}

/// `Role::Warn` on the opening words of a verdict that decides nothing.
#[test]
fn an_unusable_verdict_paints_its_opening_words_as_warn() {
    let mut staleness = staleness_at(&fixtures_dir());
    staleness.unusable = Some("it carries no run identity".to_string());
    assert_eq!(staleness.verdict(), Stale::Unusable);
    let wanted = paint(
        Role::Warn,
        "Nothing here decides whether this result is stale:",
        ColorMode::Ansi,
    );
    let ansi = staleness.render(ColorMode::Ansi);
    assert!(ansi.contains(&wanted), "{ansi}");
}

/// The closing tally of `probe stale` counts a result it cannot judge apart
/// from one whose read set this tree moved (#1140).
#[test]
fn a_tally_counts_an_unusable_result_apart_from_a_stale_one() {
    let at = copied("tally-stale-and-unusable");
    edit(
        &at,
        "corpus/probes/0002-answered.md",
        "# The session answers",
        "# The session answers the question",
    );
    let moved = staleness_at(&at);
    assert_eq!(moved.verdict(), Stale::SetMoved);
    let mut undecided = staleness_at(&fixtures_dir());
    undecided.unusable = Some("it carries no run identity".to_string());
    assert_eq!(undecided.verdict(), Stale::Unusable);

    let mut tally = Tally::default();
    tally.count(Some(moved.verdict()));
    tally.count(Some(undecided.verdict()));
    assert_eq!(
        tally,
        Tally {
            seen: 2,
            moved: 1,
            unusable: 1
        }
    );
    assert_eq!(
        tally.closing(),
        "Of 2 committed transcripts, this tree moved the read set of 1, and nothing here \
         decides whether 1 is stale."
    );
}

/// A transcript that did not read is one nothing here decides about, so it
/// is counted as undecided and never as standing or moved (#1140).
#[test]
fn a_tally_counts_a_transcript_that_did_not_read_as_undecided() {
    let standing = staleness_at(&fixtures_dir());
    assert_eq!(standing.verdict(), Stale::Stands);

    let mut tally = Tally::default();
    tally.count(None);
    tally.count(Some(standing.verdict()));
    assert_eq!(
        tally,
        Tally {
            seen: 2,
            moved: 0,
            unusable: 1
        }
    );
    assert_eq!(
        tally.closing(),
        "Of 2 committed transcripts, this tree moved the read set of 0, and nothing here \
         decides whether 1 is stale."
    );
}

/// With every transcript judged, the closing line keeps its old shape.
#[test]
fn a_tally_with_nothing_undecided_omits_the_second_clause() {
    let mut tally = Tally::default();
    tally.count(Some(Stale::Stands));
    tally.count(Some(Stale::Both));
    tally.count(Some(Stale::OpenedFileMoved));
    assert_eq!(
        tally.closing(),
        "Of 3 committed transcripts, this tree moved the read set of 2."
    );
    let mut many = Tally::default();
    many.count(None);
    many.count(Some(Stale::Unusable));
    assert_eq!(
        many.closing(),
        "Of 2 committed transcripts, this tree moved the read set of 0, and nothing here \
         decides whether 2 are stale."
    );
}

/// `Role::Path` on the path of every member of the read set.
#[test]
fn every_member_path_of_the_staleness_report_is_painted() {
    let staleness = staleness_at(&fixtures_dir());
    assert!(
        !staleness.members.is_empty(),
        "the read set has to hold a member, or this case asserts nothing"
    );
    let ansi = staleness.render(ColorMode::Ansi);
    for member in &staleness.members {
        let wanted = format!("- {} (", paint(Role::Path, &member.path, ColorMode::Ansi));
        assert!(
            ansi.contains(&wanted),
            "the member {} is not painted:\n{ansi}",
            member.path
        );
    }
}

/// The roles `Plan::render` declares, enumerated from the renderer.
///
/// Two `paint(Role::` families reach this briefing: `Heading` on the `##`
/// lines and `Path` on the two document-path positions. A third role wired in
/// and not added here fails `the_plan_paints_no_role_this_enumeration_omits`.
const PROBE_ROLES: [Role; 2] = [Role::Heading, Role::Path];

/// The opening SGR sequence a role writes, with no text and no reset.
fn opening(role: Role) -> String {
    let painted = paint(role, "x", ColorMode::Ansi);
    painted
        .strip_suffix("x\u{1b}[0m")
        .expect("paint wraps its text and closes with a reset")
        .to_string()
}

/// The headings this plan writes, decided by the plan's own state.
///
/// Three of the six are conditional in the renderer, so a fixed list would
/// either overclaim or undercount. `## The cost` is written only where a cost
/// was computed, and a refusal replaces the last three sections with one and
/// returns.
fn headings_of(plan: &Plan) -> Vec<&'static str> {
    let mut headings = vec!["## The run identity this plan fixes"];
    if plan.priced() {
        headings.push("## The cost");
    }
    match plan.refusal.is_some() {
        true => headings.push("## This run does not start"),
        false => headings.extend([
            "## The selection",
            "## The read set",
            "## What the recorder writes back",
        ]),
    }
    headings
}

/// How many times each declared role is painted, against a count derived from
/// the plan rather than from the report.
///
/// The count half of the bar. Setting either of the two `Role::Path` call
/// sites to `Plain` leaves the other standing, and before this case the whole
/// suite stayed green while the briefing lost four of its ten color sequences
/// under a terminal.
#[test]
fn every_declared_role_of_the_plan_is_painted_the_number_of_times_it_is_reached() {
    let plan = regression();
    let ansi = plan.render(ColorMode::Ansi);
    assert!(
        plan.refusal.is_none(),
        "this plan refuses, so it writes no selection and holds neither count"
    );
    for role in PROBE_ROLES {
        let wanted = match role {
            // One per heading this plan's own state says it writes.
            Role::Heading => headings_of(&plan).len(),
            // One per selected probe, and one per document of the read set.
            Role::Path => plan.selected.len() + plan.reads.len(),
            other => panic!("{other:?} is in PROBE_ROLES with no expected count"),
        };
        assert!(
            wanted > 0,
            "{role:?} has an empty population on this plan, so its count holds nothing"
        );
        let got = ansi.matches(&opening(role)).count();
        assert_eq!(
            got, wanted,
            "{role:?} is painted {got} times and this plan reaches it {wanted} times"
        );
    }
}

/// No role outside the enumeration is painted, so the enumeration is the set.
#[test]
fn the_plan_paints_no_role_this_enumeration_omits() {
    let ansi = regression().render(ColorMode::Ansi);
    for role in [
        Role::Error,
        Role::Warn,
        Role::Info,
        Role::Path,
        Role::Verb,
        Role::Obligation,
        Role::Heading,
    ] {
        let painted = ansi.contains(&opening(role));
        // `Role` derives no `PartialEq`, and every opening sequence is distinct,
        // so the enumeration is searched by what each member writes.
        let declared = PROBE_ROLES
            .iter()
            .any(|member| opening(*member) == opening(role));
        assert_eq!(
            painted, declared,
            "{role:?} is painted={painted} and enumerated={declared}. Add it to \
             PROBE_ROLES with a position case and a count, or stop painting it"
        );
    }
}

/// `Role::Heading`, in the position only this surface writes it.
///
/// A whole painted literal per heading, `##` markers included. A bare
/// `\x1b[1m` would be satisfied by any one of the six.
#[test]
fn every_plan_heading_is_painted_whole() {
    let plan = regression();
    let ansi = plan.render(ColorMode::Ansi);
    for heading in headings_of(&plan) {
        let wanted = paint(Role::Heading, heading, ColorMode::Ansi);
        assert!(
            ansi.contains(&wanted),
            "the heading {heading:?} is not painted in the colored plan"
        );
    }
}

/// `Role::Path`, in **both** of the two positions this surface writes it.
///
/// The selection line puts the path in parentheses after the identifier, and
/// the read-set line puts it first with the reason after it. Those two
/// positions cannot be satisfied by one another, so setting either call site
/// to `Plain` fails here. This is the case the audit side already had and the
/// probe side did not: a bare escape-prefix assertion is satisfied by any
/// sibling caller of the same role.
#[test]
fn both_path_positions_of_the_plan_are_painted() {
    let plan = regression();
    let ansi = plan.render(ColorMode::Ansi);
    assert!(
        !plan.selected.is_empty() && !plan.reads.is_empty(),
        "both populations have to be non-empty, or this case asserts nothing"
    );
    for selected in &plan.selected {
        let wanted = format!(
            "- {} ({})",
            selected.id,
            paint(Role::Path, &selected.path, ColorMode::Ansi)
        );
        assert!(
            ansi.contains(&wanted),
            "the selection line of {} does not paint its path:\n{wanted:?}",
            selected.id
        );
    }
    for read in &plan.reads {
        let wanted = format!(
            "- {} ({})",
            paint(Role::Path, &read.path, ColorMode::Ansi),
            read.because.name()
        );
        assert!(
            ansi.contains(&wanted),
            "the read-set line of {} does not paint its path:\n{wanted:?}",
            read.path
        );
    }
}

/// The plain plan carries no escape byte at all.
#[test]
fn the_plain_plan_writes_no_escape_byte() {
    let plain = regression().render(ColorMode::Plain);
    assert!(!plain.contains('\u{1b}'), "the plain plan has to be plain");
}

// --- the palette `Record::render` and `Results::render` reach, #479 ---------

/// `Record::render` paints the two sibling verb names it names in prose,
/// `headwater probe stale` and `headwater probe grade`, in `Role::Verb` — the
/// only role this report's prose carries, on the shape `derived.rs` already
/// uses for a verb command.
#[test]
fn the_record_paints_the_two_verbs_it_names() {
    let record = record_of(&transcript("transcript.md"));
    let ansi = record.render(ColorMode::Ansi);
    for verb in ["headwater probe stale", "headwater probe grade"] {
        let wanted = paint(Role::Verb, verb, ColorMode::Ansi);
        assert!(
            ansi.contains(&wanted),
            "the record does not paint `{verb}` in Role::Verb:\n{ansi}"
        );
    }
    assert!(
        !record.render(ColorMode::Plain).contains('\u{1b}'),
        "the plain record has to be plain"
    );
}

/// The colored record strips to the plain record, byte for byte — the same
/// property `the_colored_plan_strips_to_the_plain_plan` holds for the plan,
/// and what the recorded fixture `record.txt` assumes of the `Plain` arm.
#[test]
fn the_colored_record_strips_to_the_plain_record() {
    let record = record_of(&transcript("transcript.md"));
    let ansi = record.render(ColorMode::Ansi);
    let plain = record.render(ColorMode::Plain);
    assert!(
        ansi.contains('\u{1b}'),
        "the colored record has to carry color"
    );
    assert_eq!(stripped(&ansi), plain);
}

/// `Results::render` paints its two `##` headings whole, and a probe
/// identifier per verdict row, on the shape the plan's own headings and paths
/// are held to above.
#[test]
fn every_results_heading_and_probe_row_is_painted() {
    let results = results_over(&transcript("transcript.md"));
    let ansi = results.render(ColorMode::Ansi);
    assert!(
        !results.rows.is_empty(),
        "this fixture has to grade at least one probe"
    );
    for heading in [
        "## The verdicts",
        "## The rate, and the denominator it is over",
    ] {
        let wanted = paint(Role::Heading, heading, ColorMode::Ansi);
        assert!(
            ansi.contains(&wanted),
            "the heading {heading:?} is not painted in the colored results"
        );
    }
    for row in &results.rows {
        let wanted = paint(Role::Path, &row.probe, ColorMode::Ansi);
        assert!(
            ansi.contains(&wanted),
            "the verdict row for {} does not paint its probe:\n{ansi}",
            row.probe
        );
    }
    assert!(
        !results.render(ColorMode::Plain).contains('\u{1b}'),
        "the plain results have to be plain"
    );
}

/// The colored results strip to the plain results, byte for byte, on the same
/// property held above for the plan and the record.
#[test]
fn the_colored_results_strip_to_the_plain_results() {
    let results = results_over(&transcript("transcript.md"));
    let ansi = results.render(ColorMode::Ansi);
    let plain = results.render(ColorMode::Plain);
    assert!(
        ansi.contains('\u{1b}'),
        "the colored results have to carry color"
    );
    assert_eq!(stripped(&ansi), plain);
}

/// A probe named out of the selection leaves it before the digest is taken,
/// so the digest states the run that happens (#980). The machine half of Q16
/// had no selection that planned until one probe of the discovery category
/// could be named out of it.
#[test]
fn an_excluded_probe_leaves_the_selection_and_its_digest() {
    let whole = plan_at(Tier::Campaign, &Narrowing::default());
    let narrowed = plan_at(
        Tier::Campaign,
        &Narrowing {
            exclude: vec!["PROBE-FIX-cited".to_string()],
            repetitions: Some(1),
            ..Narrowing::default()
        },
    );
    assert_eq!(narrowed.selected.len(), whole.selected.len() - 1);
    assert!(narrowed
        .selected
        .iter()
        .all(|selected| selected.id != "PROBE-FIX-cited"));
    assert_ne!(narrowed.selection, whole.selection);
    assert_eq!(
        narrowed.sessions,
        4 * 2,
        "four probes, two arms, one repetition"
    );
}

/// An exclusion that removes nothing is refused, because a misspelled
/// identifier would otherwise plan the unnarrowed run under a command line
/// that asked for less.
#[test]
fn an_exclusion_the_selection_does_not_hold_is_refused() {
    let plan = plan_at(
        Tier::Regression,
        &Narrowing {
            exclude: vec!["PROBE-FIX-nowhere".to_string()],
            ..Narrowing::default()
        },
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::ExcludedUnknown {
            probe: "PROBE-FIX-nowhere".to_string()
        })
    );
}

/// The repetitions narrowing may lower the count for a pilot and never raise
/// it, because a higher count spends more than a person agreed to (#980).
#[test]
fn the_repetitions_narrowing_lowers_the_count_and_never_raises_it() {
    let pilot = plan_at(
        Tier::Campaign,
        &Narrowing {
            repetitions: Some(3),
            ..Narrowing::default()
        },
    );
    assert_eq!(pilot.repetitions, 3);
    assert_eq!(pilot.declared_repetitions, 58);
    assert_eq!(pilot.sessions, 5 * 2 * 3);
    assert!(pilot
        .render(ColorMode::Plain)
        .contains("narrowed the repetitions to 3 of the 58"));

    let raised = plan_at(
        Tier::Campaign,
        &Narrowing {
            repetitions: Some(59),
            ..Narrowing::default()
        },
    );
    assert_eq!(
        raised.refusal,
        Some(Refusal::RepetitionsRaised {
            asked: 59,
            declared: 58
        })
    );

    let none = plan_at(
        Tier::Campaign,
        &Narrowing {
            repetitions: Some(0),
            ..Narrowing::default()
        },
    );
    assert_eq!(none.refusal, Some(Refusal::RepetitionsZero));
}

// --- the additive tier (#1774) ----------------------------------------------

/// A transcript of the additive tier names its scenario arm, and intake reads
/// both, so a session of the campaign can be recorded at all. A misspelled
/// scenario is still refused, and the refusal of a tier names all four.
#[test]
fn intake_reads_the_additive_tier_and_a_scenario_arm() {
    let source = transcript("transcript.md").replace(
        "tier: regression\narm: present\nat:",
        "tier: additive\narm: scenario-3\nat:",
    );
    let record = record_of(&source);
    let identity = record.identity.as_ref().expect("the identity reads");
    assert_eq!(identity.tier, Tier::Additive);
    assert_eq!(identity.arm, Arm::Scenario(3));

    let misspelled = transcript("transcript.md").replace(
        "tier: regression\narm: present\nat:",
        "tier: additive\narm: scenario-03\nat:",
    );
    let refused = record_of(&misspelled).render(ColorMode::Plain);
    assert!(refused.contains("`scenario-03` is not an arm"), "{refused}");

    let tier = transcript("transcript.md").replace(
        "tier: regression\narm: present\nat:",
        "tier: additives\narm: present\nat:",
    );
    let refused = record_of(&tier).render(ColorMode::Plain);
    assert!(
        refused.contains("The tiers are `regression`, `campaign`, `documentation` and `additive`"),
        "{refused}"
    );
}

/// The fixture declaration with an additive tier over two scenarios, a layer
/// that holds the whole fixture corpus, and `sets` after them.
fn additive_budgets(sets: &str) -> Budgets {
    let source =
        std::fs::read_to_string(fixtures_dir().join("probe.yml")).expect("the budget declaration");
    let source = format!(
        "{source}  additive:\n    budget_cents: 0\n    session_cost_cents: 50\n    \
         repetitions: 55\n    max_turns: 80\n    arms: [scenario-0, scenario-1]\n\
         layers:\n  docs:\n    paths: [corpus]\n\
         scenarios:\n  0:\n    block: answer-once\n    layers: []\n  \
         1:\n    block: answer-once\n    base: 0\n    layers: [docs]\n{sets}"
    );
    Budgets::read(&source).expect("the declaration with an additive tier reads")
}

const FIXTURE_SETS: &str = "sets:\n  tuning: [PROBE-FIX-opened, PROBE-FIX-cited]\n  \
                            held-out: [PROBE-FIX-answered]\n";

fn additive_plan(budgets: &Budgets, tier: Tier, narrowing: &Narrowing) -> Plan {
    let root = taxonomy_map();
    let taken = fixture_census(&root);
    let graph = fixture_graph(&root, &taken);
    Plan::over(
        &taken,
        &graph,
        &Config::default(),
        &Shape::read(&root).expect("the shape reads"),
        budgets,
        LOCK,
        tier,
        narrowing,
    )
}

/// `--set` selects the probes of one declared set across categories, and a
/// document-keyed probe plans in scenario 0, which removes every path of
/// every layer: HW-DR-0111 keeps it there at zero by construction, as the
/// floor scenario 1 is compared with. The ceiling of zero refuses the run
/// and still prices it.
/// A set and an action narrow together, and the set is read first (#1873).
/// `tuning` names `PROBE-FIX-opened` (`ask_or_locate`) and `PROBE-FIX-cited`
/// (`add_document`). An action filter applied before the set check would leave
/// `cited` out of the selection, and the set check would then refuse it as a
/// member no probe carries.
#[test]
fn a_set_and_an_action_narrow_together() {
    let budgets = additive_budgets(FIXTURE_SETS);
    let plan = additive_plan(
        &budgets,
        Tier::Additive,
        &Narrowing {
            arm: Some(Arm::Scenario(1)),
            set: Some("tuning".into()),
            action: Some("ask_or_locate".into()),
            ..Narrowing::default()
        },
    );
    assert!(
        !matches!(plan.refusal, Some(Refusal::SetMemberUnknown { .. })),
        "{:?}",
        plan.refusal
    );
    assert_eq!(selected_ids(&plan), ["PROBE-FIX-opened"]);
}

#[test]
fn a_set_selects_its_probes_across_categories_and_scenario_0_keeps_a_document_keyed_probe() {
    let budgets = additive_budgets(FIXTURE_SETS);
    let plan = additive_plan(
        &budgets,
        Tier::Additive,
        &Narrowing {
            arm: Some(Arm::Scenario(0)),
            set: Some("tuning".into()),
            repetitions: Some(18),
            ..Narrowing::default()
        },
    );
    let ids: Vec<&str> = plan.selected.iter().map(|it| it.id.as_str()).collect();
    assert_eq!(ids, vec!["PROBE-FIX-cited", "PROBE-FIX-opened"]);
    assert_eq!(plan.arms, vec![Arm::Scenario(0)]);
    assert_eq!(
        plan.refusal,
        Some(Refusal::OverBudget {
            sessions: 36,
            projected: 1800,
            budget: 0,
        }),
        "the one refusal is the ceiling nobody has approved"
    );
    let rendered = plan.render(ColorMode::Plain);
    assert!(rendered.contains("arms: [scenario-0]"), "{rendered}");
    assert!(rendered.contains("tier: additive"), "{rendered}");

    // The held-out set holds the third probe alone.
    let held_out = additive_plan(
        &budgets,
        Tier::Additive,
        &Narrowing {
            arm: Some(Arm::Scenario(1)),
            set: Some("held-out".into()),
            ..Narrowing::default()
        },
    );
    let ids: Vec<&str> = held_out.selected.iter().map(|it| it.id.as_str()).collect();
    assert_eq!(ids, vec!["PROBE-FIX-answered"]);
}

#[test]
fn a_set_the_file_does_not_declare_or_that_names_no_probe_is_refused() {
    let budgets = additive_budgets(FIXTURE_SETS);
    let plan = additive_plan(
        &budgets,
        Tier::Additive,
        &Narrowing {
            set: Some("final".into()),
            ..Narrowing::default()
        },
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::SetUndeclared {
            set: "final".into(),
            declared: vec!["tuning".into(), "held-out".into()],
        })
    );
    let named = plan.render(ColorMode::Plain);
    assert!(named.contains("`--set final` names no set"), "{named}");

    let budgets = additive_budgets("sets:\n  tuning: [PROBE-FIX-opened, PROBE-FIX-gone]\n");
    let plan = additive_plan(
        &budgets,
        Tier::Additive,
        &Narrowing {
            set: Some("tuning".into()),
            ..Narrowing::default()
        },
    );
    assert_eq!(
        plan.refusal,
        Some(Refusal::SetMemberUnknown {
            set: "tuning".into(),
            probe: "PROBE-FIX-gone".into(),
        })
    );
}

/// The additive tier plans only the scenario arms it declares, and no other
/// tier plans a scenario arm.
#[test]
fn a_scenario_arm_plans_only_in_the_additive_tier_and_only_where_it_is_declared() {
    let budgets = additive_budgets(FIXTURE_SETS);
    for (tier, arm) in [
        (Tier::Additive, Arm::Present),
        (Tier::Additive, Arm::Absent),
        (Tier::Additive, Arm::Mcp),
        (Tier::Additive, Arm::Scenario(7)),
        (Tier::Campaign, Arm::Scenario(0)),
        (Tier::Regression, Arm::Scenario(0)),
        (Tier::Documentation, Arm::Scenario(1)),
    ] {
        let plan = additive_plan(
            &budgets,
            tier,
            &Narrowing {
                arm: Some(arm),
                ..Narrowing::default()
            },
        );
        assert!(
            matches!(plan.refusal, Some(Refusal::ArmNotDeclared { .. })),
            "{} {}: {:?}",
            tier.name(),
            arm.name(),
            plan.refusal
        );
        assert!(plan.arms.is_empty());
    }
}

// --- every refusal of the plan has a case (HW-OBL-0155) ---------------------

/// Every variant of `plan::Refusal`, named once.
///
/// The macro writes two things from this one list, in the shape of the
/// scaffolder's `branches!`: [`variant`], which gives a refusal its name, and
/// `REFUSALS`, which is what [`every_plan_refusal_has_a_case`] holds the suite
/// to. The match is exhaustive rather than a `_ =>`, so a variant added to the
/// enum does not compile until it is named here, and it is then in `REFUSALS`
/// and fails the coverage case until a builder in [`refused_plans`] reaches it.
macro_rules! refusals {
    ($($name:ident),+ $(,)?) => {
        fn variant(refusal: &Refusal) -> &'static str {
            match refusal {
                $(Refusal::$name { .. } => stringify!($name),)+
            }
        }

        const REFUSALS: &[&str] = &[$(stringify!($name)),+];
    };
}

refusals![
    NoProbes,
    SelectionEmpty,
    TierUndeclared,
    CampaignNarrowed,
    ArmNotDeclared,
    Unnameable,
    Undeclared,
    OracleUnnamed,
    OracleNotUsed,
    OracleUnknown,
    AnswersUndeclared,
    ExpectedUndeclared,
    ExpectedOutsideAnswers,
    ExpectedEveryAnswer,
    AnswersNotUsed,
    ExpectationNamesNothing,
    AblatedExamined,
    ComponentExamined,
    InstrumentExamined,
    ExcludedUnknown,
    SetUndeclared,
    SetMemberUnknown,
    RepetitionsRaised,
    RepetitionsZero,
    OverBudget,
];

/// A narrowing of the default, for the table below.
fn narrowed(edit: impl FnOnce(&mut Narrowing)) -> Narrowing {
    let mut narrowing = Narrowing::default();
    edit(&mut narrowing);
    narrowing
}

/// One plan for each refusal a case of this file provokes, built with the same
/// helpers and the same edits as the case that asserts it.
///
/// The cases are separate tests, so the coverage case cannot read what they
/// reached. This table restates each one's input, so a refusal reaches the
/// coverage case only when a builder here provokes it.
fn refused_plans() -> Vec<Plan> {
    let fixture = || {
        std::fs::read_to_string(fixtures_dir().join("probe.yml")).expect("the budget declaration")
    };
    vec![
        no_probes_plan(),
        plan_at(
            Tier::Regression,
            &narrowed(|it| it.category = Some(Category::Consistency)),
        ),
        tier_undeclared_plan(),
        unnameable_plan(),
        plan_at(Tier::Campaign, &narrowed(|it| it.arm = Some(Arm::Present))),
        plan_at(Tier::Campaign, &narrowed(|it| it.arm = Some(Arm::NoHook))),
        plan_over_probe(&|source| {
            source.replace("probe_category: discovery", "probe_category: vibes")
        }),
        plan_over_probe(&|source| source.replace("expectation: opened", "expectation: patched")),
        plan_over_probe(&|source| {
            source.replace("oracle: \"none\"", "oracle: section.required.missing")
        }),
        plan_over_probe(&|source| {
            source
                .replace("expectation: opened", "expectation: patched")
                .replace("oracle: \"none\"", "oracle: section.required.absent")
        }),
        plan_over_probe(&|source| source.replace("answers: [yes, no]", "answers: []")),
        plan_over_probe(&|source| source.replace("expected: [no]\n", "")),
        plan_over_probe(&|source| source.replace("expected: [no]", "expected: [maybe]")),
        plan_over_probe(&|source| source.replace("expected: [no]", "expected: [no, yes]")),
        plan_over_probe(&|source| {
            source.replace(
                "`opened` over the document it names.",
                "`opened` over the document it names.\n\n```yaml\nanswers: [yes, no]\n```",
            )
        }),
        plan_over_probe(&|source| {
            source
                .replace("expectation: answered", "expectation: opened")
                .replace("expectation: not_opened", "expectation: opened")
        }),
        plan_at(Tier::Documentation, &Narrowing::default()),
        layer_plan(
            &layer_budgets(&[("no-skills: [.claude/skills]", "no-skills: [corpus/probes]")]),
            &Narrowing::default(),
        ),
        plan_against(
            Tier::Regression,
            &Budgets::read(&format!("instrument: [corpus/probes]\n{}", fixture()))
                .expect("the declaration reads"),
        ),
        plan_at(
            Tier::Regression,
            &narrowed(|it| it.exclude = vec!["PROBE-FIX-nowhere".to_string()]),
        ),
        additive_plan(
            &additive_budgets(FIXTURE_SETS),
            Tier::Additive,
            &narrowed(|it| it.set = Some("final".into())),
        ),
        additive_plan(
            &additive_budgets("sets:\n  tuning: [PROBE-FIX-opened, PROBE-FIX-gone]\n"),
            Tier::Additive,
            &narrowed(|it| it.set = Some("tuning".into())),
        ),
        plan_at(Tier::Campaign, &narrowed(|it| it.repetitions = Some(59))),
        plan_at(Tier::Campaign, &narrowed(|it| it.repetitions = Some(0))),
        plan_at(Tier::Campaign, &Narrowing::default()),
    ]
}

/// The rule this enforces is the one [the check layer](../../../../docs/spec/check-layer.md) states about a correctness layer:
/// a refusal with no fixture does not ship. It is the second instance of the
/// scaffolder's `every_refusal_branch_has_a_case`, over the plan's refusals.
#[test]
fn every_plan_refusal_has_a_case() {
    let reached: Vec<&'static str> = refused_plans()
        .iter()
        .filter_map(|plan| plan.refusal.as_ref().map(variant))
        .collect();
    let missing: Vec<&&str> = REFUSALS
        .iter()
        .filter(|name| !reached.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "these refusals ship with no fixture: {missing:?}"
    );
}

/// A copy of the fixture corpus keyed by the process and the thread, so that
/// a case and the coverage case that calls the same builder never share one
/// (HW-OBL-0133). The directory is removed when the guard drops.
fn copied_scratch(name: &str) -> Scratch {
    let at = Scratch(Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "{name}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    )));
    let _ = std::fs::remove_dir_all(&at);
    copy_into(&fixtures_dir().join("corpus"), &at.join("corpus"));
    at
}

/// The fixture corpus with every probe document taken out.
fn no_probes_plan() -> Plan {
    let at = copied_scratch("no-probes");
    std::fs::remove_dir_all(at.join("corpus/probes")).expect("the probe shelf goes");
    plan_over(&at)
}

/// The fixture corpus with the identifier taken off one probe.
fn unnameable_plan() -> Plan {
    let at = copied_scratch("unnameable");
    edit(
        &at,
        "corpus/probes/0001-opened.md",
        "id: PROBE-FIX-opened\n",
        "",
    );
    plan_over(&at)
}

/// A declaration that names the regression tier alone, asked for the
/// campaign tier.
fn tier_undeclared_plan() -> Plan {
    let budgets = Budgets::read(
        "tiers:\n  regression:\n    budget_cents: 2000\n    session_cost_cents: 25\n    \
         repetitions: 1\n    arms: [present]\n",
    )
    .expect("a declaration of one tier reads");
    plan_against(Tier::Campaign, &budgets)
}

#[test]
fn a_corpus_with_no_probe_document_refuses_the_plan() {
    let plan = no_probes_plan();
    assert_eq!(plan.refusal, Some(Refusal::NoProbes));
    let message = plan.refusal.as_ref().expect("refused").to_string();
    assert!(
        message.contains("classifies no document of the"),
        "{message}"
    );
}

#[test]
fn a_probe_with_no_identifier_refuses_the_plan() {
    let plan = unnameable_plan();
    assert_eq!(
        plan.refusal,
        Some(Refusal::Unnameable {
            path: "corpus/probes/0001-opened.md".into(),
        })
    );
    let message = plan.refusal.as_ref().expect("refused").to_string();
    assert!(message.contains("carries no identifier"), "{message}");
}

#[test]
fn a_tier_the_declaration_does_not_name_refuses_the_plan() {
    let plan = tier_undeclared_plan();
    assert_eq!(plan.refusal, Some(Refusal::TierUndeclared(Tier::Campaign)));
    let message = plan.refusal.as_ref().expect("refused").to_string();
    assert!(
        message.contains("declares no envelope for the"),
        "{message}"
    );
}
