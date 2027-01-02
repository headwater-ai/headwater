// SPDX-License-Identifier: Apache-2.0
//! The adapters, held to a corpus that carries all three classes of finding.
//!
//! # The corpus is the check crate's, and copying it would have been worse
//!
//! `engine/crates/check/fixtures/check` already breaks enough rules to produce
//! findings at two severities, and it carries a directive that hides one. This
//! suite reads that tree rather than growing a second one beside it. A second
//! corpus would be a second thing to keep true, and the first symptom of its
//! drifting would be an adapter test passing over a tree the runner no longer
//! agrees with.
//!
//! The third class is injected here. An adoption payload over one
//! `(document, rule)` pair the tree already fails gives the run a
//! `migration-pending` finding, which is the same technique the runner's own
//! precedence test uses. [`the_run_carries_all_three_classes`] is what stops
//! this file from becoming a comparison of one empty set with another.
//!
//! # What pins the reading of SARIF
//!
//! Nothing in this repository. `tests/sarif-schema-2.1.0.json` is the OASIS
//! Standard schema, errata 01, and
//! [`the_vendored_schema_is_the_published_copy`] records its digest so that a
//! reader can hold the file against the published one without trusting a
//! comment. `tests/sarif_oracle.py` beside it validates with the `jsonschema`
//! package and imports nothing this project wrote.
//!
//! The oracle does a second thing that validation cannot.
//! [`the_stock_reader_finds_the_same_findings_the_run_did`] holds the finding
//! set it reads back out of the document against the finding set the run
//! started from, in both directions. A dropped finding and an invented one are
//! both valid SARIF, so no schema catches either.
//!
//! Absent Python, the two tests that need it report the skip and the rest of
//! the suite runs, because the pinned build container carries no Python. Set
//! `HEADWATER_SARIF_VALIDATOR` and the skip becomes a failure. Continuous
//! integration sets it.
//!
//! # Blessing
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-adapter --test main fixtures::
//!
//! Read the diff before committing it. A blessed record is the change.

use headwater_adapter::{
    every_run, reported, Carrier, Escape, Format, Loss, OnFinding, OnRun, Place, Subject,
};
use headwater_census::census::{self, Census};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::change::{Change, Unbound, FORMAT};
use headwater_check::coverage::Document;
use headwater_check::{
    Cache, Context, Coverage, Date, Declared, Grain, Input, Instance, Register, Run, Severity,
    Shape,
};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_yaml::json::Json;
use headwater_yaml::Mapping;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The clock the runner's own fixtures are pinned at. One date, so a
/// participation window decides the same way in both suites.
const PINNED: &str = "2026-08-12";

/// The published digest of the vendored schema.
///
/// Both of these URLs serve these bytes, and they are the same bytes:
///
/// - <https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json>
/// - <https://raw.githubusercontent.com/oasis-tcs/sarif-spec/main/sarif-2.1/schema/sarif-schema-2.1.0.json>
const SCHEMA_DIGEST: &str = "c3b4bb2d6093897483348925aaa73af03b3e3f4bd4ca38cef26dcb4212a2682e";

/// The check crate's fixture tree, from here.
fn check_fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../check/fixtures")
        .canonicalize()
        .expect("the check crate's fixtures")
}

fn tests_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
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

fn lock_digest() -> String {
    let source = std::fs::read_to_string(check_fixtures().join("check.taxonomy.yml"))
        .expect("the fixture taxonomy");
    headwater_hash::hex(source.as_bytes())
}

/// One run of the fixture tree, with the two structures it was held against.
///
/// The census and the graph are here because the text format writes both, and
/// `headwater_adapter::render` therefore takes both. A test that rebuilt them
/// beside the run would be holding one artifact against a second walk.
struct Ran {
    run: Run,
    census: Census,
    graph: Graph,
}

/// One run over the fixture tree, with a payload that holds one pair.
///
/// The pair is read off a run of the same tree rather than written here, so
/// this follows the fixture tree when its content changes instead of pinning a
/// path and a rule that a later edit moves.
fn fixture_run() -> Ran {
    ran(Scoping::Corpus)
}

/// The same tree and the same payload, over one change.
///
/// Every recorded artifact of this crate was a full-corpus run until #230, so
/// no fixture here would have moved if the block that states the scoping were
/// added and then removed again. These two are that fixture.
fn scoped_run() -> Ran {
    ran(Scoping::Change)
}

/// The same tree, narrowed after the run by a `check --path` filter of two
/// patterns: one that admits the first nine numbered pages, and one that
/// matches nothing (#2101).
///
/// The filter is applied to a finished run, as the verb applies it, so these
/// fixtures hold the shape every format writes for it and nothing else moves.
fn filtered_run() -> Ran {
    let mut ran = fixture_run();
    let paths: Vec<String> = ran.census.rows.iter().map(|row| row.path.clone()).collect();
    ran.run = headwater_check::filter::narrow(
        ran.run,
        &[
            "check/spec/0*.md".to_string(),
            "check/nowhere/**".to_string(),
        ],
        paths.iter().map(String::as_str),
    );
    ran
}

/// The same tree, over a change that named no document at all.
///
/// Not the corpus. #178 opens by naming this pair: a count over a change that
/// was never described is zero, and so is a count over a change that genuinely
/// carried nothing, and a consumer that reads the two as one artifact reads a
/// run nobody took as a run that found nothing.
fn named_nothing_run() -> Ran {
    ran(Scoping::Nothing)
}

/// What one run of the fixture tree is about.
#[derive(Clone, Copy)]
enum Scoping {
    /// The whole corpus.
    Corpus,
    /// One change, as [`manifest_over`] describes it.
    Change,
    /// One change that named nothing.
    Nothing,
    /// One change whose one `verified` line sits beside a `prior` line for the
    /// same document, so `verified` is 1 and `verified_alone` is 0.
    VerifiedBeside,
}

/// The name a prior version is written under in the manifests below.
///
/// The source of a prior version is a path the caller owns and this engine
/// opens through the closure it is handed, so a test supplies a tree no
/// filesystem holds. Reading the current document and adding a paragraph is a
/// document whose prose moved and whose front matter did not, which is the
/// change that carries a prior version and moves no state.
const PRIOR: &str = "the prior version of ";

/// The manifest the scoped fixtures are recorded from, and the four states one
/// line of a manifest can reach.
///
/// `Held` has four arms and three of them are reachable in no recorded artifact
/// of this crate: a document the change adds, one whose prior version this run
/// read, and one whose prior version it could not. The fourth is a path that
/// binds to no row of the corpus, and four lines reach it here, because a real
/// change carries files that are no document of anything, a mistyped path looks
/// exactly the same from inside the engine, and `./` in front of a real path is
/// a spelling this module refuses to normalize.
///
/// **The counts are pairwise distinct, and that is the point of the line
/// counts below rather than an accident of them.** Reaching all four states is
/// not what a recorded artifact pins. An earlier version of this manifest
/// reached all four and produced `added: 1, carried: 1, unreadable: 1`, so an
/// emitter that wrote any one of those three where it meant another moved no
/// recorded byte and failed no test. [`no_two_counts_of_the_scoped_fixture_are_equal`]
/// is what holds the property now.
///
/// The real paths are read off the census in walk order rather than written
/// here, for the reason the adoption pair above is: a fixture that pinned a
/// name would stop describing the tree the day somebody renamed a document.
fn manifest_over(taken: &Census) -> Change {
    let paths: Vec<&str> = taken.rows.iter().map(|row| row.path.as_str()).collect();
    let (added, carried, unreadable) = (&paths[0..2], paths[2], &paths[3..6]);
    let mut manifest = String::from(FORMAT);
    manifest.push('\n');
    for path in added {
        manifest.push_str(&format!("added\t{path}\n"));
    }
    manifest.push_str(&format!("prior\t{carried}\t{PRIOR}{carried}\n"));
    for path in unreadable {
        manifest.push_str(&format!(
            "prior\t{path}\ta prior version that no tree holds\n"
        ));
    }
    // Four paths that bind to nothing. The last two name a prior version that
    // does read, because `Unbound::read` opens it before `Unbound::bind` ever
    // holds the path against the corpus, and the state a line ends in is the
    // binding rather than the read.
    manifest.push_str(&format!(
        "added\tREADME.md\n\
         added\tengine/crates/check/src/change.rs\n\
         prior\tcheck/spec/00-both-halves.markdown\t{PRIOR}{carried}\n\
         prior\t./{carried}\t{PRIOR}{carried}\n"
    ));
    // Five documents that only a `verified` line names, one `verified` line
    // beside the `prior` line of the carried document, and one on a path that
    // binds to nothing and that an `added` line above already names. So the
    // verified lines reach all three states one can, and five and six are
    // counts that no other member of the block holds (#1398).
    for path in &paths[6..11] {
        manifest.push_str(&format!("verified\t{path}\n"));
    }
    manifest.push_str(&format!("verified\t{carried}\nverified\tREADME.md\n"));
    bound(&manifest, taken)
}

/// One manifest, read and then held against the corpus this run walked.
fn bound(manifest: &str, taken: &Census) -> Change {
    let unbound = Unbound::read(manifest, |source| {
        match source.to_str().and_then(|name| name.strip_prefix(PRIOR)) {
            Some(path) => {
                let mut bytes = std::fs::read(check_fixtures().join(path))?;
                bytes.extend_from_slice(b"\nOne paragraph that this change removed.\n");
                Ok(bytes)
            }
            // A stated message rather than the operating system's, because the
            // count of unreadable prior versions is recorded and the reason a
            // host gives for a missing file is not the same string everywhere.
            None => Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no prior version stands at this name",
            )),
        }
    })
    .expect("the manifest reads");
    unbound.bind(|path| taken.rows.iter().any(|row| row.path == path))
}

/// One run of the fixture tree, at the stated scoping, with the payload that
/// holds one pair.
///
/// Every scoping carries that payload, so all three classes of finding are in
/// every artifact this file records. The pair is read off a run of the same
/// tree rather than written here, so it follows the fixture tree when its
/// content changes instead of pinning a path and a rule that a later edit
/// moves.
fn ran(scoping: Scoping) -> Ran {
    let bare = run_at(None).run;
    let applied = bare
        .suppressions
        .suppressions
        .iter()
        .find(|suppression| !suppression.hid.is_empty())
        .expect("the fixture tree suppresses something");
    let held = bare
        .findings
        .iter()
        .find(|finding| finding.rule != applied.rule || finding.path != applied.path)
        .expect("the fixture tree reports something");
    // A pair the directive does *not* cover, so the two inventories both end up
    // with something in them. The runner applies the payload first, so naming
    // the suppressed pair would empty the suppression inventory instead.
    let payload = headwater_yaml::load(&format!(
        "\
tasks:
  - id: AD-1
    statement: one pair, so that a run carries a migration-pending finding
    owner: the fixture tree
    until: 2027-01-01
    pairs:
      - {{path: {}, rule: {}}}
",
        held.path, held.rule
    ))
    .expect("the payload loads");
    let payload = payload.value.as_map().expect("a mapping").clone();
    scoped_at(Some(&payload), scoping)
}

fn run_at(adoption: Option<&Mapping>) -> Ran {
    scoped_at(adoption, Scoping::Corpus)
}

fn scoped_at(adoption: Option<&Mapping>, scoping: Scoping) -> Ran {
    let corpus = Corpus::new(check_fixtures(), "check");
    let root = load_map(&check_fixtures().join("check.taxonomy.yml"));
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let declarations = Declarations::read(&root).expect("the declarations read");
    let mut register = Register::read(&root).expect("the register reads");
    // Both texts of `control.mechanism.unimplemented` stand in the recorded
    // files (#2228): CT-FIX-15 as a control the vendored package declares,
    // and CT-FIX-17 as one whose mechanism the overlay writes. The engine
    // version is a fixed string and never `ENGINE`, so a release bump moves
    // no fixture.
    register.provenance = Some(headwater_check::register::Provenance {
        engine: "0.0.0-fixture".to_string(),
        package: "acme/fixture".to_string(),
        version: Some("1.0.0".to_string()),
        requires_engine: Some(">=0.0.0-fixture <1".to_string()),
        overlay: ["CT-FIX-17".to_string()].into_iter().collect(),
        manifest: None,
    });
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
    let lock = lock_digest();
    let at = Context::at(Date::parse(PINNED).expect("the pinned date"));
    // The one constructor that produces a change-scoped run, so the answer to
    // "was this run scoped" is the presence of the value and never a flag
    // beside it. The manifest is bound against this walk rather than another,
    // which is what `bind` asks its caller for.
    let ctx = match scoping {
        Scoping::Corpus => at,
        Scoping::Change => at.scoped_to(manifest_over(&taken)),
        Scoping::Nothing => at.scoped_to(bound(&format!("{FORMAT}\n"), &taken)),
        Scoping::VerifiedBeside => {
            let path = taken.rows[2].path.as_str();
            at.scoped_to(bound(
                &format!("{FORMAT}\nprior\t{path}\t{PRIOR}{path}\nverified\t{path}\n"),
                &taken,
            ))
        }
    };
    let run = headwater_check::run(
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
            adoption,
            source: "engine/crates/check/fixtures/check.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &ctx,
        &mut Cache::disabled(),
    );
    Ran {
        run: with_an_edge_scoped_skip(run, &taken),
        census: taken,
        graph,
    }
}

/// The reason the injected edge-scoped skip is recorded under.
///
/// The wording `crate::dependency` writes when the document at one end of an
/// edge declares no value for the state facet, with an identifier this fixture
/// tree does not otherwise carry, so the class is legible as what it is.
const EDGE_SKIP: &str = "the document at the target end, `FIX-REG-open-questions`, declares no \
                         value for the state facet, so there is no state to read there";

/// One edge-scoped skipped instance, added to a run before it is recorded.
///
/// Injected here for the reason the adoption payload above is injected: the
/// state does not occur in this fixture tree and the recorded artifacts are
/// worth nothing without it. An edge-scoped rule that skips has to meet a corpus
/// that declares the relation and an endpoint that is missing the facet, and
/// `headwater_check::dependency` over `HW-REG-open-questions` in this
/// repository's own corpus is the only place it happens.
///
/// It is what makes the coverage block's three numbers distinguishable. An
/// edge-scoped instance is routed to both of its endpoints, so it is one
/// instance and two routings, and every class of every recorded artifact of this
/// crate summed to `instances` exactly until this instance existed. A suite
/// where the true relation and the false one agree on every case is a suite that
/// holds neither.
fn with_an_edge_scoped_skip(mut run: Run, taken: &Census) -> Run {
    let ends: Vec<&str> = taken
        .rows
        .iter()
        .map(|row| row.path.as_str())
        .take(2)
        .collect();
    run.instances.push(Instance::skipped(
        headwater_check::dependency::RULE,
        Grain::Edge,
        ends.iter()
            .map(|path| Input {
                path: (*path).to_string(),
                digest: None,
            })
            .collect(),
        EDGE_SKIP,
    ));
    // The runner's own accounting, recomputed over the record this function
    // extended. The findings are the runner's and are not touched: a skipped
    // instance reaches none.
    run.coverage = Coverage::of(taken, &run.instances);
    run
}

fn subject(lock: &str) -> Subject<'_> {
    Subject {
        package: "headwater/fixture",
        version: "1.0.0",
        lock,
        now: PINNED,
    }
}

fn rendered(format: Format) -> String {
    render(&fixture_run(), format)
}

fn render(ran: &Ran, format: Format) -> String {
    let lock = lock_digest();
    headwater_adapter::render(&ran.run, &ran.census, &ran.graph, &subject(&lock), format)
}

/// The report at a width, under `--verbose`: the whole account, which is what
/// `fixture.text` records and what every reader of the read-set block cuts.
fn render_at(ran: &Ran, format: Format, width: usize) -> String {
    render_as(ran, format, width, true)
}

fn render_as(ran: &Ran, format: Format, width: usize, verbose: bool) -> String {
    let lock = lock_digest();
    headwater_adapter::render_at(
        &ran.run,
        &ran.census,
        &ran.graph,
        &subject(&lock),
        format,
        width,
        headwater_check::paint::ColorMode::Plain,
        verbose,
    )
}

/// One text with every whitespace run reduced to one space.
///
/// The text report is laid out at a width by `headwater_check::fill`, so a
/// sentence this engine composed as one line reaches a reader over two or three
/// of them. A case asking whether the report *states* something is asking about
/// the words and not about where they were broken, and this is the form that
/// question is asked in. A case that asked about the line as well would be
/// re-recording the layout, which is what `fixture.text` is for.
fn flowed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<&str>>().join(" ")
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
        "\nthe artifact no longer matches {}",
        recorded.display()
    );
}

/// The tree has to break something in each of the three ways.
///
/// An adapter that marked nothing would pass every assertion below over a run
/// with no escaped finding in it, which is the vacuous test the differential
/// suite of the export emitters has its own guard against.
#[test]
fn the_run_carries_all_three_classes() {
    let run = fixture_run().run;
    let all = reported(&run);
    let count = |escape: Option<Escape>| all.iter().filter(|entry| entry.escape == escape).count();
    assert!(count(None) > 0, "the tree reports live findings");
    assert_eq!(
        count(Some(Escape::MigrationPending)),
        1,
        "the injected payload holds exactly one"
    );
    assert!(
        count(Some(Escape::Suppression)) > 0,
        "the tree suppresses something"
    );
    // And two severities, so that the level mapping below has two cases.
    let severities: BTreeSet<&str> = all
        .iter()
        .map(|entry| headwater_adapter::severity(entry.finding.severity))
        .collect();
    assert!(
        severities.len() > 1,
        "the tree reports more than one severity: {severities:?}"
    );
}

/// Every finding of the run reaches every format, or the format said why not.
///
/// The audit of the loss-set claim, in the shape [distribution and federation](../../../../docs/spec/distribution-and-federation.md) fixes for the graph
/// emitters. It reads the rendered bytes rather than the emitter. All four
/// formats are held to it at the same denominator: every finding the run
/// reported, escaped ones included. `text` used to be held to the live subset
/// alone, which is the exemption `#651` removed.
///
/// Both scopings, because a scoped run is a run whose artifact carries a block
/// the other does not, and an emitter that dropped a finding while writing it
/// would pass this over the full-corpus run alone.
#[test]
fn every_finding_reaches_every_format() {
    for ran in [fixture_run(), scoped_run()] {
        for format in Format::ALL {
            let artifact = render(&ran, format);
            let audited = headwater_adapter::census(&ran.run, format, &artifact);
            assert!(
                !audited.is_defective(),
                "the {} adapter dropped {:?}",
                format.name(),
                audited.unaccounted
            );
            assert_eq!(audited.carried, audited.findings);
            assert!(audited.findings > 0);
        }
    }
}

/// The file name of #1970: a line feed that opens a forged workflow command,
/// and an escape sequence that turns a terminal red.
const HOSTILE_PATH: &str = "docs/decisions/0003-x\n::error ::forged-name\u{1b}[31m.md";

/// The identifier of #1970, which clears a terminal and turns it red.
const HOSTILE_ID: &str = "\u{1b}[2J\u{1b}[31m";

/// Every scalar of a parsed artifact, at any depth.
fn scalars(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::Scalar(found) => into.push(headwater_yaml::core_schema::as_str(found).to_string()),
        Value::Seq(items) => items.iter().for_each(|item| scalars(&item.value, into)),
        Value::Map(map) => map
            .iter()
            .for_each(|entry| scalars(&entry.value.value, into)),
    }
}

/// A file name or an identifier that a document supplies reaches no format
/// with a control character intact, forges no line, and costs no finding
/// (#1970).
///
/// Text and Markdown write each control character as a visible backslash form,
/// and JSON and SARIF write it with their own string escape, so a parser gives
/// back the exact value. The census of each artifact still carries every
/// finding, which is the third clause of the issue: before the fix, the line
/// feed split the text record and the Markdown row, and the audit read the
/// path as `docs/decisions/0003-x`.
#[test]
fn a_control_character_from_a_document_reaches_no_format_intact() {
    let mut ran = fixture_run();
    assert!(ran.run.findings.len() > 1, "two findings to make hostile");
    ran.run.findings[0].path = HOSTILE_PATH.to_string();
    for finding in ran.run.findings.iter_mut().take(2) {
        finding.message.push_str(HOSTILE_ID);
        finding.remediation.push_str(HOSTILE_ID);
    }
    // The read set lists every file a run read, so the hostile file is in it
    // too, and the text report prints it.
    for digest in [None, Some("sha256:0".to_string())] {
        ran.run.read_set.inputs.push(Input {
            path: HOSTILE_PATH.to_string(),
            digest,
        });
    }
    // An obligation identifier and an adoption task's id and owner come from
    // the taxonomy and the lock, which an adopter writes, and the text report
    // prints all three.
    ran.run.findings[0].obligation = Some(format!("OB-\n::error ::x{HOSTILE_ID}"));
    assert!(
        ran.run
            .adoption
            .tasks
            .iter()
            .any(|task| ran.run.adoption.pending.iter().any(|finding| task
                .pairs
                .iter()
                .any(|pair| pair.rule == finding.rule && pair.path == finding.path))),
        "the fixture run holds a pending finding under a task"
    );
    for task in &mut ran.run.adoption.tasks {
        task.id = format!("task\n::error ::id{HOSTILE_ID}");
        task.owner = format!("owner\n::error ::owner{HOSTILE_ID}");
        task.statement = format!("a statement\n::error ::statement{HOSTILE_ID}");
    }
    // A task the engine refuses and a key it does not read are named in the
    // ledger with the reason, and the adopter wrote both names in the lock.
    ran.run
        .adoption
        .refused
        .push(headwater_check::adoption::Refused {
            task: format!("refused\n::error ::task{HOSTILE_ID}"),
            why: format!("a reason\n::error ::why{HOSTILE_ID}"),
        });
    ran.run
        .adoption
        .unread
        .push(headwater_check::adoption::Unread {
            key: format!("key\n::error ::key{HOSTILE_ID}"),
            why: format!("a reason\n::error ::unread{HOSTILE_ID}"),
        });
    // A blocking control over the hostile finding's rule, so the text report
    // lists that finding by its path in the block of what `--strict` fails on.
    let rule = ran.run.findings[0].rule;
    let control = ran
        .run
        .register
        .controls
        .first_mut()
        .expect("the fixture register declares a control");
    control.posture = Some(headwater_check::register::Posture::Blocking);
    control.mechanism = headwater_check::register::Mechanism::Rule(rule.to_string());
    // A suppression directive's note is prose an author wrote, and the reason
    // an escaped finding is not reported quotes it.
    assert!(
        !ran.run.suppressions.suppressions.is_empty(),
        "the fixture run carries a suppression"
    );
    for suppression in &mut ran.run.suppressions.suppressions {
        suppression.note = format!("a note\n::error ::forged{HOSTILE_ID}");
        // The directive's own path is a file name too, and the reason an
        // escaped finding is not reported names it.
        suppression.path = format!("{}{HOSTILE_ID}", suppression.path);
    }
    // The census lists the rows it did not type in the text report, so one of
    // them takes the hostile name as well, and an exclusion pattern and reason
    // that the overlay supplies carry the hostile identifier.
    let untyped = ran
        .census
        .rows
        .iter_mut()
        .find(|row| !matches!(row.outcome, census::Outcome::Typed { .. }))
        .expect("the fixture tree holds a row the census does not type");
    untyped.path = HOSTILE_PATH.to_string();
    untyped.outcome = census::Outcome::Excluded {
        pattern: format!("docs/**{HOSTILE_ID}"),
        reason: format!("excluded\n::error ::forged{HOSTILE_ID}"),
    };
    hostile_graph(&mut ran.graph);
    let escaped_path = "docs/decisions/0003-x\\n::error ::forged-name\\x1b[31m.md";
    // Both layouts, because `--verbose` adds the rule scopes and the read set
    // to the text report (#1990), and the read set names every file.
    let layouts = Format::ALL
        .into_iter()
        .flat_map(|format| [(format, false), (format, true)]);
    for (format, verbose) in layouts {
        let artifact = render_as(&ran, format, headwater_check::fill::WIDTH, verbose);
        let name = format!("{} (verbose {verbose})", format.name());
        let raw = artifact
            .bytes()
            .find(|byte| (*byte < 0x20 && *byte != b'\n') || *byte == 0x7f);
        assert_eq!(raw, None, "{name} writes a raw control byte");
        let forged: Vec<&str> = artifact
            .lines()
            .filter(|line| line.trim_start().starts_with("::"))
            .collect();
        assert!(forged.is_empty(), "{name} writes a forged line: {forged:?}");
        let audited = headwater_adapter::census(&ran.run, format, &artifact);
        assert!(
            !audited.is_defective(),
            "the {name} adapter dropped {:?}",
            audited.unaccounted
        );
        assert_eq!(audited.carried, audited.findings, "{name}");
        // The complaint a caller prints on standard error names each dropped
        // finding by its path, so an artifact that carries nothing makes it
        // name the hostile one too.
        let complaint = headwater_adapter::census(&ran.run, format, "").complaint(format);
        assert!(complaint.contains("forged-name"), "{name}: {complaint}");
        assert!(
            !complaint
                .bytes()
                .any(|byte| (byte < 0x20 && byte != b'\n') || byte == 0x7f),
            "{name} complains with a raw control byte: {complaint:?}"
        );
        assert!(
            !complaint
                .lines()
                .any(|line| line.trim_start().starts_with("::")),
            "{name} complains with a forged line: {complaint}"
        );
        match format {
            Format::Text | Format::Markdown => assert!(
                artifact.contains(escaped_path),
                "{name} does not write the escaped path"
            ),
            Format::Json | Format::Sarif => {
                let mut found = Vec::new();
                scalars(&parse(&artifact), &mut found);
                assert!(
                    found.iter().any(|one| one == HOSTILE_PATH),
                    "{name} does not give back the exact path"
                );
                assert!(
                    found.iter().any(|one| one.ends_with(HOSTILE_ID)),
                    "{name} does not give back the exact message"
                );
            }
        }
        // Text is the one format that writes the graph section, and it writes
        // each value a document or the taxonomy supplies there escaped, not
        // left out.
        if matches!(format, Format::Text) {
            let flowed = flowed(&artifact);
            for label in GRAPH_LABELS {
                assert!(
                    flowed.contains(&escaped(label)),
                    "{name} does not write the graph's {label} escaped"
                );
            }
        }
    }
}

/// The file names of #2070: a path past the width that holds single spaces and
/// one double space, a pipe, a backtick inside, a backtick at the end, a
/// backslash before a pipe, and a space before the first character.
const SPACED_PATHS: [&str; 6] = [
    "docs/decisions/0003-a path that is long enough to wrap  past the width of a report.md",
    "docs/a|b.md",
    "docs/a`b.md",
    "docs/b`",
    "docs/c\\|d.md",
    " lead/x.md",
];

/// The cells of one Markdown table row, split as a GFM table splits it: on a
/// `|` that no backslash comes straight before. The edges count, so a row of
/// four columns is six pieces.
fn gfm_cells(row: &str) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut previous = None;
    for char in row.chars() {
        match char == '|' && previous != Some('\\') {
            true => cells.push(String::new()),
            false => cells.last_mut().expect("one cell").push(char),
        }
        previous = Some(char);
    }
    cells
}

/// The text of `cell` where CommonMark reads all of it as one code span, and
/// `None` where it does not: the closing fence is a run of backticks exactly as
/// long as the opening one, no run of that length is inside, and one space is
/// taken from each side where both sides hold one. A `\|` is a GFM table's
/// pipe, read before the span.
fn one_code_span(cell: &str) -> Option<String> {
    let cell = cell.trim().replace("\\|", "|");
    let fence = cell.len() - cell.trim_start_matches('`').len();
    let closing = cell.len() - cell.trim_end_matches('`').len();
    if fence == 0 || closing != fence || cell.len() < 2 * fence {
        return None;
    }
    let inner = &cell[fence..cell.len() - fence];
    let runs = inner
        .split(|char| char != '`')
        .any(|run| run.len() == fence);
    if runs || inner.starts_with('`') || inner.ends_with('`') {
        return None;
    }
    match inner.starts_with(' ') && inner.ends_with(' ') && !inner.trim().is_empty() {
        true => Some(inner[1..inner.len() - 1].to_string()),
        false => Some(inner.to_string()),
    }
}

/// A legal file name costs no finding in any format, and a run that names one
/// does not fail on its own report (#2070).
///
/// Before the fix, the text report wrapped the location line of the long path
/// at a space inside it, so the census read its first word as the path and
/// `check` exited 1 for a reason that was not in the corpus. The Markdown table
/// ended a cell at the pipe and a code span at the backtick, and the reader
/// split on every pipe.
#[test]
fn a_path_with_a_space_a_pipe_or_a_backtick_reaches_every_format_whole() {
    let mut ran = fixture_run();
    assert!(
        ran.run.findings.len() >= SPACED_PATHS.len(),
        "six findings to rename"
    );
    for (finding, path) in ran.run.findings.iter_mut().zip(SPACED_PATHS) {
        finding.path = path.to_string();
        // A location that closes on a backtick is one the code span has to
        // pad, and a line number would close it on a digit instead.
        if path.ends_with('`') {
            finding.line = 0;
        }
    }
    let layouts = Format::ALL
        .into_iter()
        .flat_map(|format| [(format, false), (format, true)]);
    for (format, verbose) in layouts {
        let artifact = render_as(&ran, format, headwater_check::fill::WIDTH, verbose);
        let name = format!("{} (verbose {verbose})", format.name());
        let audited = headwater_adapter::census(&ran.run, format, &artifact);
        assert!(
            !audited.is_defective(),
            "the {name} adapter dropped {:?}",
            audited.unaccounted
        );
        assert_eq!(audited.carried, audited.findings, "{name}");
        match format {
            Format::Text => {
                assert!(
                    artifact.lines().any(|line| line.contains(SPACED_PATHS[0])),
                    "{name} breaks the long path across lines"
                );
                assert!(
                    artifact
                        .lines()
                        .any(|line| line.starts_with("   lead/x.md:")),
                    "{name} does not write the leading space of a path"
                );
            }
            Format::Markdown => {
                let rows: Vec<&str> = artifact
                    .lines()
                    .filter(|line| {
                        line.starts_with("| ") && (line.contains("docs/") || line.contains("lead/"))
                    })
                    .collect();
                assert!(!rows.is_empty(), "{name} writes no finding row");
                let mut locations = Vec::new();
                for row in rows {
                    let cells = gfm_cells(row);
                    assert_eq!(cells.len(), 6, "{name} splits a row: {row}");
                    let location = one_code_span(&cells[2]);
                    assert!(location.is_some(), "{name} breaks a code span: {row}");
                    locations.extend(location);
                }
                for path in SPACED_PATHS {
                    assert!(
                        locations
                            .iter()
                            .any(|one| one == path || one.starts_with(&format!("{path}:"))),
                        "{name} does not write {path} as one code span: {locations:?}"
                    );
                }
            }
            Format::Json | Format::Sarif => {
                let mut found = Vec::new();
                scalars(&parse(&artifact), &mut found);
                for path in SPACED_PATHS {
                    assert!(found.iter().any(|one| one == path), "{name} loses {path}");
                }
            }
        }
    }
}

/// A backtick in a `check --path` pattern, and in the path it admits, leaves
/// every code span of the Markdown report whole (#2070). The patterns are in
/// the sentence that opens the report and the one that matched nothing is in a
/// list under it, and both wrote a fence of one backtick before the fix.
#[test]
fn a_backtick_in_a_filter_pattern_or_its_path_keeps_each_code_span_whole() {
    const ADMITTED: &str = "check/spec/0`1.md";
    const NOWHERE: &str = "check/`nowhere/**";
    let mut ran = fixture_run();
    ran.run.findings[0].path = ADMITTED.to_string();
    let paths: Vec<String> = ran
        .census
        .rows
        .iter()
        .map(|row| row.path.clone())
        .chain([ADMITTED.to_string()])
        .collect();
    ran.run = headwater_check::filter::narrow(
        ran.run,
        &[ADMITTED.to_string(), NOWHERE.to_string()],
        paths.iter().map(String::as_str),
    );
    let artifact = render_as(&ran, Format::Markdown, headwater_check::fill::WIDTH, false);
    let audited = headwater_adapter::census(&ran.run, Format::Markdown, &artifact);
    assert!(!audited.is_defective(), "{:?}", audited.unaccounted);
    assert_eq!(audited.carried, audited.findings);
    let sentence = artifact
        .lines()
        .find(|line| line.contains("Narrowed by a path filter"))
        .expect("the report states the filter");
    for span in ["``check/spec/0`1.md``", "``check/`nowhere/**``"] {
        assert!(
            sentence.contains(span),
            "{span} is not one code span: {sentence}"
        );
    }
    let listed: Vec<String> = artifact
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .filter_map(one_code_span)
        .collect();
    assert!(
        listed.iter().any(|one| one == NOWHERE),
        "the unmatched pattern is not one code span: {listed:?}"
    );

    // The change block lists the paths it could not match and the `verified`
    // pairs that named no edge, and each one is a file name too.
    let mut scoped = scoped_run();
    let change = scoped
        .run
        .change
        .as_mut()
        .expect("the scoped run has a change");
    change.unmatched.push("docs/x`y.md".to_string());
    // The outside list is held to the same escaping (#2112).
    change.outside.push("docs/o`p.md".to_string());
    change
        .unstated
        .push(("docs/a`b.md".to_string(), "docs/c`d.md".to_string()));
    let artifact = render_as(
        &scoped,
        Format::Markdown,
        headwater_check::fill::WIDTH,
        false,
    );
    let listed: Vec<String> = artifact
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .flat_map(|item| item.split(" onto "))
        .filter_map(one_code_span)
        .collect();
    for path in ["docs/x`y.md", "docs/o`p.md", "docs/a`b.md", "docs/c`d.md"] {
        assert!(
            listed.iter().any(|one| one == path),
            "{path} is not one code span: {listed:?}"
        );
    }
}

/// One label for each value the graph section prints that a document or the
/// taxonomy supplies. Each one is made hostile by [`hostile`], and the text
/// report must write each one as [`escaped`] text.
const GRAPH_LABELS: [&str; 22] = [
    "dup-path",
    "dup-other",
    "dup-id",
    "no-id-kind",
    "problem-path",
    "relation-name",
    "triple-relation",
    "triple-target",
    "edge-path",
    "edge-name",
    "edge-target",
    "not-typed-path",
    "not-typed-detail",
    "unresolved-kind",
    "unresolved-why",
    "link-path",
    "link-destination",
    "link-missing",
    "anchor-kind",
    "anchor-resolver",
    "anchor-pattern",
    "anchor-excluded",
];

/// A value that forges a workflow command on a line of its own and turns a
/// terminal red, named by its label so that a test can find it.
fn hostile(label: &str) -> String {
    format!("{label}\n::error ::{label}\u{1b}[31m")
}

/// The form a text report writes [`hostile`] in.
fn escaped(label: &str) -> String {
    format!("{label}\\n::error ::{label}\\x1b[31m")
}

/// Puts a hostile value into each fact of the graph section of the text report
/// (#1970): the identifier defects, the relation problems, the unbound edges,
/// the broken links and the anchors. The graph builds none of these from a
/// clean fixture tree, so each is written here, with an edge and a link cloned
/// from the fixture graph for the fields this test does not name.
fn hostile_graph(graph: &mut Graph) {
    use headwater_graph::anchors::Revision;
    use headwater_graph::edges::{PatternMember, Problem, Reported as Problemed};
    use headwater_graph::index::{Defect, Reported as Defective};
    use headwater_graph::links::Binding;
    use headwater_graph::{Target, Unbound};
    graph.index.defects.push(Defective {
        path: hostile("dup-path"),
        span: None,
        defect: Defect::Duplicate {
            id: format!("{}{HOSTILE_ID}", hostile("dup-id")),
            other: hostile("dup-other"),
            other_span: None,
            former: false,
        },
    });
    graph.index.defects.push(Defective {
        path: HOSTILE_PATH.to_string(),
        span: None,
        defect: Defect::NoIdentifier {
            kind: hostile("no-id-kind"),
        },
    });
    graph.problems.push(Problemed {
        path: hostile("problem-path"),
        span: None,
        problem: Problem::UnknownRelation {
            name: hostile("relation-name"),
        },
    });
    graph.problems.push(Problemed {
        path: HOSTILE_PATH.to_string(),
        span: None,
        problem: Problem::RepeatedTriple {
            relation: hostile("triple-relation"),
            target: hostile("triple-target"),
            raws: vec![hostile("triple-target")],
        },
    });
    let edge = graph
        .edges
        .first()
        .cloned()
        .expect("the fixture graph holds an edge");
    let mut not_typed = edge.clone();
    not_typed.source.path = hostile("edge-path");
    not_typed.name = hostile("edge-name");
    not_typed.raw_target = hostile("edge-target");
    not_typed.target = Target::Unbound(Unbound::NotTyped {
        path: hostile("not-typed-path"),
        class: "untyped",
        detail: hostile("not-typed-detail"),
        by_path: Some(hostile("not-typed-id")),
    });
    let mut unresolved = edge.clone();
    unresolved.source.path = HOSTILE_PATH.to_string();
    unresolved.target = Target::Unbound(Unbound::AnchorUnresolved {
        anchor_kind: hostile("unresolved-kind"),
        why: hostile("unresolved-why"),
    });
    let mut anchor = edge;
    anchor.target = Target::Anchor {
        anchor_kind: hostile("anchor-kind"),
        resolver: hostile("anchor-resolver"),
        normalized: hostile("anchor-pattern"),
        excluded_by: Some(hostile("anchor-excluded")),
        revision: Revision::known(None),
        patterns: vec![PatternMember {
            pattern: hostile("anchor-pattern"),
            region: None,
            consumer: false,
            matched: Vec::new(),
            revision: Revision::known(None),
        }],
    };
    graph.edges.extend([not_typed, unresolved, anchor]);
    let mut link = graph
        .links
        .first()
        .cloned()
        .expect("the fixture graph holds a prose link");
    link.source_path = hostile("link-path");
    link.destination = hostile("link-destination");
    link.binding = Binding::Missing {
        path: hostile("link-missing"),
    };
    graph.links.push(link);
}

/// A path that a change manifest names reaches no format with a control
/// character intact either (#1970).
///
/// A manifest is a file an author or a hook writes, so the paths it names that
/// bind to no row, and the `verified` lines that name no edge, are as hostile
/// as a file name.
#[test]
fn a_control_character_from_a_change_manifest_reaches_no_format_intact() {
    let mut ran = scoped_run();
    let change = ran
        .run
        .change
        .as_mut()
        .expect("the scoped run reads a change");
    change.unmatched.push(HOSTILE_PATH.to_string());
    // The outside list is a second place a manifest path is written (#2112).
    change.outside.push(HOSTILE_PATH.to_string());
    change
        .unstated
        .push((HOSTILE_PATH.to_string(), format!("HW-DR-{HOSTILE_ID}")));
    // Both layouts, because `--verbose` adds the rule scopes and the read set
    // to the text report (#1990), and the read set names every file.
    let layouts = Format::ALL
        .into_iter()
        .flat_map(|format| [(format, false), (format, true)]);
    for (format, verbose) in layouts {
        let artifact = render_as(&ran, format, headwater_check::fill::WIDTH, verbose);
        let name = format!("{} (verbose {verbose})", format.name());
        let raw = artifact
            .bytes()
            .find(|byte| (*byte < 0x20 && *byte != b'\n') || *byte == 0x7f);
        assert_eq!(raw, None, "{name} writes a raw control byte");
        assert!(
            !artifact
                .lines()
                .any(|line| line.trim_start().starts_with("::")),
            "{name} writes a forged line"
        );
        assert!(artifact.contains("forged-name"), "{name} names the path");
    }
}

/// Every entry of every loss set reaches one of the three outcomes, and the
/// three sum to the entries declared.
///
/// The tripwire under every other assertion here. An entry that fell out of all
/// three would be an entry the audit walked past, which is the whole defect this
/// half of the census was written for.
#[test]
fn every_entry_of_every_loss_set_is_accounted_for() {
    for ran in [fixture_run(), scoped_run()] {
        for format in Format::ALL {
            let artifact = render(&ran, format);
            let audited = headwater_adapter::census(&ran.run, format, &artifact);
            assert!(
                audited.accounts(),
                "{}: {} entries, {} held, {} adrift, {} unaudited",
                format.name(),
                audited.entries,
                audited.held,
                audited.adrift.len(),
                audited.unaudited
            );
            assert_eq!(audited.entries, format.loss().len());
            assert!(audited.adrift.is_empty(), "{:?}", audited.adrift);
        }
    }
}

/// What each format's loss set is held to, entry by entry.
///
/// The counts rather than the verdict. `is_defective` is false over a format
/// that audited nothing and over one that audited everything, so a suite that
/// asserted the verdict alone could not tell the two apart. Six of SARIF's
/// eight entries name a member of the document and two name nowhere. All five of
/// Markdown's name nowhere in it, because that artifact is prose, and so do the
/// three entries `text` declares and the one `json` declares.
#[test]
fn the_audited_and_the_unaudited_are_counted_apart() {
    for ran in [fixture_run(), scoped_run(), filtered_run()] {
        for (format, entries, held, unaudited) in [
            (Format::Text, 3, 0, 3),
            (Format::Json, 1, 0, 1),
            (Format::Sarif, 8, 7, 1),
            (Format::Markdown, 5, 0, 5),
        ] {
            let artifact = render(&ran, format);
            let audited = headwater_adapter::census(&ran.run, format, &artifact);
            assert_eq!(
                (audited.entries, audited.held, audited.unaudited),
                (entries, held, unaudited),
                "{}",
                format.name()
            );
        }
    }
}

/// One place, at the lifetime a declaration has.
///
/// A loss set is `const` data in the crate it belongs to, so a place lives for
/// the program. A place this suite composes at run time does not, and leaking
/// one is what gives a test the same lifetime a declaration has. A handful of
/// single-element arrays for the life of one test binary.
fn place(at: &'static [&'static str], members: &'static [&'static str]) -> &'static [Place] {
    Box::leak(Box::new([Place { at, members }]))
}

/// One place in a SARIF run object, named by a test rather than by a format.
fn run_place(at: &'static [&'static str], members: &'static [&'static str], when: OnRun) -> Loss {
    Loss {
        field: "a field this test invented",
        reason: "so that a declaration this suite wrote can be held to an artifact",
        carrier: Carrier::Run {
            places: place(at, members),
            when,
        },
    }
}

/// One place in every result of a SARIF run.
fn finding_place(
    at: &'static [&'static str],
    members: &'static [&'static str],
    when: OnFinding,
) -> Loss {
    Loss {
        field: "a field this test invented",
        reason: "so that a declaration this suite wrote can be held to an artifact",
        carrier: Carrier::PerFinding {
            places: place(at, members),
            when,
        },
    }
}

fn no_run(_: &Run) -> bool {
    false
}

fn no_finding(_: &headwater_adapter::Reported<'_>, _: &Run) -> bool {
    false
}

/// A loss entry that is false fails the audit, and a true one passes it.
///
/// The test this half of the census exists for, at both grains. Before this
/// branch the audit reached neither: it walked the finding set, so a run-level
/// entry and a record-level entry were both claims that only a recorded artifact
/// held. "It passed" and "it was never asked" were one result.
///
/// The declaration is what varies and the artifact is fixed, because a format's
/// loss set is a `const`: a probe that could only doctor the artifact would
/// measure the emitter, and the instrument is what is on trial here.
#[test]
fn a_carrier_that_is_wrong_is_adrift_and_one_that_is_right_is_held() {
    let ran = fixture_run();
    let artifact = render(&ran, Format::Sarif);

    for (name, entry, adrift) in [
        (
            "a run-level member that is there",
            run_place(&["properties", "headwater", "shape"], &[], every_run),
            false,
        ),
        (
            "a run-level member that is not",
            run_place(&["properties", "headwater", "covrage"], &[], every_run),
            true,
        ),
        (
            // `coverage` is a map of eight named values, and an entry that
            // stops at the bag has named none of them. This row used to be the
            // one above it, and it read as "a member that is there".
            "a run-level bag, named with none of its members",
            run_place(&["properties", "headwater", "coverage"], &[], every_run),
            true,
        ),
        (
            // A list is the shape the rule above must not reach. `loss_set` is
            // a sequence, so there are no member names an honest entry could
            // have listed, and the whole of what was carried is the value at
            // the path.
            "a run-level list, which has no members to name",
            run_place(&["properties", "headwater", "loss_set"], &[], every_run),
            false,
        ),
        (
            "a record-level member that is there",
            finding_place(
                &["properties", "headwater", "escape"],
                &[],
                headwater_adapter::every_finding,
            ),
            false,
        ),
        (
            "a record-level member that is not",
            finding_place(
                &["properties", "headwater", "escapee"],
                &[],
                headwater_adapter::every_finding,
            ),
            true,
        ),
    ] {
        let loss = [entry];
        let audited = headwater_adapter::census_with(&ran.run, Format::Sarif, &artifact, &loss);
        assert!(audited.accounts(), "{name}");
        assert_eq!(audited.entries, 1, "{name}");
        assert_eq!(audited.unaudited, 0, "{name}");
        assert_eq!(!audited.adrift.is_empty(), adrift, "{name}: {audited:?}");
        assert_eq!(audited.held, usize::from(!adrift), "{name}");
        assert_eq!(audited.is_defective(), adrift, "{name}");
    }
}

/// A block that is there and empty of the values the entry claims is adrift.
///
/// The injectivity question, over the case that produced #233. `coverage` named
/// a property bag while three of the seven values it reports went nowhere, and a
/// carrier that stopped at the bag reported that entry as held. The members are
/// what the entry names now, and a member that is not under the block fails
/// while the block itself resolves.
///
/// The first of the three readings below is the one #521 flipped. It asserted
/// that the bag alone resolves and that the census holds it, which is the
/// vaguer carrier passing: an entry could be walked up one level at any time
/// and nothing but a recorded artifact would say so. It now asserts the
/// opposite, and the doc sentence it rests on is the one checks and cache
/// rules, "an entry names its members, so a bag that resolves is not an
/// answer".
#[test]
fn a_carrier_that_names_the_block_and_not_the_values_is_adrift() {
    let ran = fixture_run();
    let artifact = render(&ran, Format::Sarif);
    let at: &[&str] = &["properties", "headwater", "coverage"];

    let block = [run_place(at, &[], every_run)];
    let audited = headwater_adapter::census_with(&ran.run, Format::Sarif, &artifact, &block);
    assert_eq!(audited.held, 0, "the bag alone is not an answer");
    assert!(
        audited.adrift[0].contains("properties.headwater.coverage"),
        "the fault names the path: {audited:?}"
    );
    assert!(
        audited.adrift[0].contains("bag"),
        "and says why the path is not enough: {audited:?}"
    );

    let values = [run_place(at, &["seen", "skips", "unaccounted"], every_run)];
    let audited = headwater_adapter::census_with(&ran.run, Format::Sarif, &artifact, &values);
    assert_eq!(audited.held, 1, "and so do the values it carries");

    let missing = [run_place(
        at,
        &["seen", "the_document_each_skip_fell_on"],
        every_run,
    )];
    let audited = headwater_adapter::census_with(&ran.run, Format::Sarif, &artifact, &missing);
    assert!(
        !audited.adrift.is_empty(),
        "a value the block does not hold is adrift while the block resolves"
    );
    assert!(audited.adrift[0].contains("the_document_each_skip_fell_on"));
}

/// The same at the record grain: the bag above the member is not the member.
///
/// The decisive case of #521. Every per-finding entry of the SARIF loss set
/// names a member under `properties.headwater` of a result, and every one of
/// them could be walked up to the bag itself with no census reporting it: the
/// bag is on every result, so the path resolves for every finding and the
/// entry is held. The vaguer carrier is the one an emitter change makes true
/// again for free, which is why it has to fail rather than pass.
#[test]
fn a_record_level_bag_named_with_none_of_its_members_is_adrift() {
    let ran = fixture_run();
    let artifact = render(&ran, Format::Sarif);

    let bag = [finding_place(
        &["properties", "headwater"],
        &[],
        headwater_adapter::every_finding,
    )];
    let audited = headwater_adapter::census_with(&ran.run, Format::Sarif, &artifact, &bag);
    assert!(audited.accounts());
    assert_eq!(audited.entries, 1);
    assert_eq!(audited.unaudited, 0);
    assert_eq!(
        audited.held, 0,
        "the bag above the member is not the member"
    );
    assert!(
        audited.adrift[0].contains("properties.headwater"),
        "the fault names the path: {audited:?}"
    );

    // And the member under it still holds, so the rule cuts between the two
    // grains rather than refusing an empty `members` list outright.
    let member = [finding_place(
        &["properties", "headwater", "escape"],
        &[],
        headwater_adapter::every_finding,
    )];
    let audited = headwater_adapter::census_with(&ran.run, Format::Sarif, &artifact, &member);
    assert_eq!(audited.held, 1, "a scalar is the whole of what was carried");
}

/// An emitter that stops writing a conditional member is reported adrift.
///
/// **Read what this does and does not hold before citing it.** It holds that
/// the census reports an emitter that has stopped writing a member its loss
/// set claims, end to end through a real render. It does **not** hold the
/// coupling #521 closed, and it was green before that change as well as after:
/// the old predicate was `obligation_severity(entry, run).is_some()`, and this
/// mutation moves the emitter's grading while leaving that function alone, so
/// the old predicate read the register through it and reported the same fault.
///
/// The coupling is only observable when `obligation_severity` itself moves,
/// and Rust cannot stub a free function from a test, so no test can reach it.
/// It was measured by hand instead, on 2026-09-12: with that function edited
/// to return `None`, the census over the SARIF loss set read `held=5,
/// adrift=[]` under the old predicate and `held=4` with the
/// `obligation_severity` entry named under the new one. That measurement is in
/// the pull request of #521 and is the evidence the second half rests on.
#[test]
fn an_emitter_that_stops_grading_an_obligation_is_reported_adrift() {
    let ran = fixture_run();
    let lock = lock_digest();
    let at = subject(&lock);

    let graded = ran
        .run
        .register
        .obligations
        .iter()
        .filter(|disposed| disposed.severity.is_some())
        .count();
    assert!(
        graded > 0,
        "the fixture run has to grade an obligation or this measures nothing"
    );

    let honest = headwater_adapter::sarif::render_with(
        &ran.run,
        &ran.census,
        &at,
        headwater_adapter::sarif::obligation_severity,
    );
    let audited = headwater_adapter::census(&ran.run, Format::Sarif, &honest);
    assert!(
        audited.adrift.is_empty(),
        "the emitter as it stands is held: {audited:?}"
    );

    let silent = headwater_adapter::sarif::render_with(&ran.run, &ran.census, &at, |_, _| None);
    assert!(
        silent.matches("obligation_severity").count()
            < honest.matches("obligation_severity").count(),
        "the mutation has to take the member out of the results"
    );

    let audited = headwater_adapter::census(&ran.run, Format::Sarif, &silent);
    assert!(
        audited
            .adrift
            .iter()
            .any(|fault| fault.contains("obligation_severity")),
        "an emitter that grades nothing is adrift on the entry that names it: {audited:?}"
    );
}

/// A member written where the run carries no value for it is adrift too.
///
/// The other direction, and it is the one #234 rests on: an absent `change`
/// member is what says a run read the whole corpus. An audit that only asked
/// whether a declared member was present would report an emitter that wrote the
/// member on every run as correct, and a reader of that artifact could no longer
/// tell the two runs apart.
#[test]
fn a_member_present_where_the_run_has_no_value_is_adrift() {
    let at: &[&str] = &["properties", "headwater", "change"];
    let full = fixture_run();
    let scoped = scoped_run();

    let claimed = [run_place(at, &[], every_run)];
    let audited = headwater_adapter::census_with(
        &full.run,
        Format::Sarif,
        &render(&full, Format::Sarif),
        &claimed,
    );
    assert!(
        !audited.adrift.is_empty(),
        "a full-corpus artifact has no change member to hold"
    );

    let denied = [run_place(at, &[], no_run)];
    let audited = headwater_adapter::census_with(
        &scoped.run,
        Format::Sarif,
        &render(&scoped, Format::Sarif),
        &denied,
    );
    assert!(
        !audited.adrift.is_empty(),
        "a scoped artifact has one, and a carrier that denies it is wrong about it"
    );
    assert!(audited.adrift[0].contains("carries no value for it"));

    let denied_per_finding = [finding_place(
        &["properties", "headwater", "escape"],
        &[],
        no_finding,
    )];
    let audited = headwater_adapter::census_with(
        &full.run,
        Format::Sarif,
        &render(&full, Format::Sarif),
        &denied_per_finding,
    );
    assert!(
        !audited.adrift.is_empty(),
        "and the same holds one grain down, on a member every result carries"
    );
}

/// A member path into an artifact nothing can parse is a defect, not a pass.
///
/// The `Option` this branch could have reintroduced one level up. The audit
/// resolves a path against a parsed document, so every step of it returns an
/// `Option`, and a reader that treated "I could not read this" as "there was
/// nothing to find" would make the whole instrument green over an artifact it
/// never opened. Two states reach it here: a format whose artifact is prose, and
/// bytes that are not a document at all.
#[test]
fn a_carrier_the_reader_cannot_reach_is_adrift_rather_than_unaudited() {
    let ran = fixture_run();
    let loss = [run_place(
        &["properties", "headwater", "coverage"],
        &[],
        every_run,
    )];

    for (name, format, artifact) in [
        ("prose", Format::Markdown, render(&ran, Format::Markdown)),
        ("prose", Format::Text, render(&ran, Format::Text)),
        (
            "not a document",
            Format::Sarif,
            "\t\tnot a document".to_string(),
        ),
        ("an empty document", Format::Sarif, "{}\n".to_string()),
    ] {
        let audited = headwater_adapter::census_with(&ran.run, format, &artifact, &loss);
        assert!(audited.accounts(), "{name}");
        assert_eq!(audited.unaudited, 0, "{name}: it was asked");
        assert_eq!(audited.held, 0, "{name}: and it did not hold");
        assert!(audited.is_defective(), "{name}");
    }
}

/// A record count that does not match the finding count is a defect.
///
/// The precondition under every per-record carrier. Both machine-readable
/// emitters write one record per reported finding, in that order, and an audit
/// that matched by position without saying so would read the wrong record after
/// any drift. The artifact here is one run's and the finding set is another's.
#[test]
fn a_record_list_that_does_not_line_up_with_the_finding_set_is_adrift() {
    let full = fixture_run();
    let loss = [finding_place(
        &["properties", "headwater", "escape"],
        &[],
        headwater_adapter::every_finding,
    )];
    let empty = r#"{"version": "2.1.0", "runs": [{"results": []}]}"#;
    let audited = headwater_adapter::census_with(&full.run, Format::Sarif, empty, &loss);
    assert!(!audited.adrift.is_empty());
    assert!(audited.adrift[0].contains("records for"));
}

/// The sentence an artifact carries is derived from the carrier and from nothing
/// else.
///
/// One source for the declaration and for the string a consumer reads. The
/// recorded artifacts pin the eight strings; this pins that they are pairwise
/// distinct where they say anything, so a permutation of two entries could not
/// pass the recordings.
#[test]
fn every_carrier_renders_the_one_sentence_and_no_two_agree() {
    for format in Format::ALL {
        let mut named: Vec<String> = format
            .loss()
            .iter()
            .map(|entry| entry.carried_in())
            .filter(|text| !text.is_empty())
            .collect();
        let before = named.len();
        named.sort();
        named.dedup();
        assert_eq!(named.len(), before, "{}", format.name());
    }
    let sarif: Vec<String> = Format::Sarif
        .loss()
        .iter()
        .map(|entry| entry.carried_in())
        .collect();
    assert_eq!(
        sarif,
        [
            "properties.headwater.obligation_severity",
            "properties.headwater.escape",
            "",
            "run.properties.headwater.coverage",
            "properties.headwater.remediation and message.markdown",
            "run.properties.headwater.change",
            "run.properties.headwater.filter",
            "run.properties.headwater.tree",
        ]
    );
}

/// Whether one artifact states what the run was scoped to.
///
/// Read off the rendered bytes and never off the run, for the reason
/// `headwater_adapter::census` reads bytes: an emitter that audited itself is
/// the untrusted projector one layer out. `promotions` is a word that no other
/// member of either JSON document holds.
fn states_the_scoping(format: Format, artifact: &str) -> bool {
    match format {
        Format::Text => artifact.contains("a change was read:"),
        Format::Json | Format::Sarif => artifact.contains("\"promotions\""),
        Format::Markdown => artifact.contains("**Scoped to a change.**"),
    }
}

/// The manifest the recorded scoped artifacts are written from reaches all four
/// states a line of one can carry.
///
/// The guard that stops every assertion below from comparing one empty set with
/// another. Three of these four counts are zero in every other fixture of this
/// crate, and a recorded artifact whose interesting values are all zero moves
/// when the block is deleted and never when a count is wrong.
#[test]
fn the_scoped_fixture_reaches_every_state_a_manifest_line_can() {
    let run = scoped_run().run;
    let scoped = run.change.expect("the run was scoped");
    let named = &scoped.named;
    assert_eq!(named.documents, 15);
    assert_eq!(named.added, 2, "two documents the change adds");
    assert_eq!(named.carried, 1, "one prior version this run read");
    assert_eq!(named.unreadable, 3, "three prior versions it could not");
    assert_eq!(named.unmatched, 4, "four paths that bind to no row");
    assert_eq!(named.verified, 6, "six `verified` lines that bind to a row");
    assert_eq!(
        named.verified_alone, 5,
        "five documents that only a `verified` line names"
    );
    // The list and the count are two readings of one set, and an artifact that
    // wrote the list while a consumer read the count would put the two at odds.
    assert_eq!(scoped.unmatched.len(), named.unmatched);
    // The scoped fixture names no path outside the corpus root (#2112).
    assert_eq!(named.outside, 0);
    assert_eq!(scoped.outside.len(), named.outside);
    // In path order. A real path with `./` in front of it, a file that is no
    // document of anything, a document path with one character wrong, and a
    // source file the change carried. Those are the reasons a manifest names a
    // path that binds to nothing, and they are indistinguishable from inside
    // the engine, which is why the report names the path rather than counting
    // it.
    assert_eq!(
        scoped.unmatched,
        [
            "./check/evaluations/delta.md",
            "README.md",
            "check/spec/00-both-halves.markdown",
            "engine/crates/check/src/change.rs",
        ]
    );
}

/// The disjoint classes of the scoped fixture sum to the documents it named,
/// and every format writes the verified counts (#1398).
///
/// `verified` is not one of the classes, because a `verified` line may sit
/// beside a line that names a version of the same document. `verified_alone`
/// is: a document that only a `verified` line names and that binds to a row.
/// Before it, the fixture's documents were ten and the classes summed to ten
/// only because no manifest line reached the state that broke the sum.
#[test]
fn the_classes_of_the_scoped_fixture_sum_to_documents() {
    let ran = scoped_run();
    let scoped = ran.run.change.as_ref().expect("the run was scoped");
    let named = &scoped.named;
    assert_eq!(
        named.added
            + named.carried
            + named.unreadable
            + named.unmatched
            + named.outside
            + named.verified_alone,
        named.documents,
        "the classes of {named:?} do not sum to the documents it named"
    );
    for format in Format::ALL {
        let artifact = render(&ran, format);
        assert!(
            states_the_verified_counts(format, &artifact, named.verified, named.verified_alone),
            "the {} artifact of a scoped run does not write {} verified and {} verified alone",
            format.name(),
            named.verified,
            named.verified_alone
        );
    }
}

/// A change whose every `verified` line sits beside another line for the same
/// document still writes the verified count, in the text and the Markdown
/// reports alike (#1398, the verifier's round 1).
///
/// Both reports write the line when `verified` is above zero. A report that
/// read `verified_alone` for that condition passed every other test here,
/// because the scoped fixture has both counts above zero, and it dropped the
/// count for exactly this change.
#[test]
fn a_verified_line_beside_a_prior_line_is_still_reported() {
    let ran = ran(Scoping::VerifiedBeside);
    let scoped = ran.run.change.as_ref().expect("the run was scoped");
    assert_eq!((scoped.named.verified, scoped.named.verified_alone), (1, 0));
    for format in Format::ALL {
        let artifact = render(&ran, format);
        assert!(
            states_the_verified_counts(format, &artifact, 1, 0),
            "the {} artifact drops a verified count of 1 when none is alone",
            format.name()
        );
    }
}

/// Whether one artifact writes both verified counts, read off its bytes for the
/// reason [`states_the_scoping`] gives.
fn states_the_verified_counts(
    format: Format,
    artifact: &str,
    verified: usize,
    alone: usize,
) -> bool {
    match format {
        // The text report is filled to a width, so a line break may fall
        // anywhere in the sentence. Read it with every run of whitespace as
        // one space.
        Format::Text | Format::Markdown => artifact
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains(&format!(
                "{verified} named by a `verified` line, whether or not the line names an edge, \
             {alone} of them by that line alone"
            )),
        Format::Json | Format::Sarif => {
            let compact: String = artifact.chars().filter(|c| !c.is_whitespace()).collect();
            compact.contains(&format!("\"verified\":{verified},"))
                && compact.contains(&format!("\"verified_alone\":{alone},"))
        }
    }
}

/// No two values of the block the recorded scoped fixtures carry are equal.
///
/// The four states a manifest line can reach are not the property a recorded
/// artifact pins. The counts are. An earlier version of this manifest reached
/// all four states and produced `added: 1, carried: 1, unreadable: 1`, and two
/// deliberate swaps of those members — `carried` written from `added`, and
/// `carried` written from `unreadable` — passed all 24 tests of this file and
/// moved no recorded byte.
///
/// Every scalar of the block is distinct here, and the length of the unmatched
/// list is distinct from all of them, so a member written in the wrong place
/// changes the three recorded artifacts.
#[test]
fn no_two_counts_of_the_scoped_fixture_are_equal() {
    let run = scoped_run().run;
    let scoped = run.change.expect("the run was scoped");
    let named = &scoped.named;
    let counts = [
        ("documents", named.documents),
        ("added", named.added),
        ("carried", named.carried),
        ("unreadable", named.unreadable),
        ("promotions", scoped.promotions),
        ("the unmatched paths", scoped.unmatched.len()),
        ("verified", named.verified),
        ("verified alone", named.verified_alone),
    ];
    for (one, left) in counts {
        for (two, right) in counts {
            assert!(
                one == two || left != right,
                "`{one}` and `{two}` are both {left}, so an emitter that wrote one where it \
                 means the other moves no recorded byte"
            );
        }
    }
}

/// A full-corpus run says nothing about a change, in any of the four.
///
/// The member is absent rather than present and empty, which is the statement
/// `Scoped`'s own `Option` makes: a run that read the corpus has no change to
/// report, and a value there would make every consumer tell "absent" from
/// "present and zero" before it could read either.
#[test]
fn a_full_corpus_run_states_no_change_in_any_format() {
    let ran = fixture_run();
    assert!(ran.run.change.is_none());
    for format in Format::ALL {
        let artifact = render(&ran, format);
        assert!(
            !states_the_scoping(format, &artifact),
            "the {} artifact of a full-corpus run states a scoping",
            format.name()
        );
    }
}

/// A scoped run says so in all four, which is what #230 is.
#[test]
fn a_scoped_run_states_the_change_in_every_format() {
    let ran = scoped_run();
    for format in Format::ALL {
        let artifact = render(&ran, format);
        assert!(
            states_the_scoping(format, &artifact),
            "the {} artifact of a scoped run states no scoping",
            format.name()
        );
    }
}

/// What this branch added to each format is one contiguous block and nothing
/// else.
///
/// One run, rendered twice: once as it stands and once with its change dropped.
/// That isolates the emitter from the runner, which the comparison below does
/// not, and an emitter that moved a count while writing the block fails here.
///
/// The block is where the format puts it, so the assertion is that the two
/// artifacts agree on a prefix of lines and on a suffix of lines and that
/// everything between is in one of them alone.
#[test]
fn each_format_gained_one_block_and_moved_nothing() {
    let mut ran = scoped_run();
    let with: Vec<String> = Format::ALL.map(|format| render(&ran, format)).to_vec();
    ran.run.change = None;
    for (format, with) in Format::ALL.into_iter().zip(with) {
        let without = render(&ran, format);
        assert!(!states_the_scoping(format, &without));
        let block = inserted(&without, &with).join("\n");
        assert!(
            states_the_scoping(format, &block),
            "the {} artifact gained a block that states no scoping: {block}",
            format.name()
        );
    }
}

/// The lines one artifact holds that the other does not, when the difference is
/// one insertion.
///
/// A panic when it is anything else. Two emitters could agree on every byte of
/// the block and still disagree about a count somewhere above it, and a test
/// that compared only the block would report that as a pass.
fn inserted<'a>(without: &str, with: &'a str) -> Vec<&'a str> {
    let short: Vec<&str> = without.lines().collect();
    let long: Vec<&str> = with.lines().collect();
    assert!(long.len() > short.len(), "nothing was inserted");
    let head = short
        .iter()
        .zip(&long)
        .take_while(|(one, two)| one == two)
        .count();
    let tail = short
        .iter()
        .rev()
        .zip(long.iter().rev())
        .take_while(|(one, two)| one == two)
        .count();
    // `>=` and not `==`. A blank line either side of the block matches from the
    // top and from the bottom alike, so the two greedy runs overlap, and the
    // decomposition into one insertion exists exactly when they cover the
    // shorter artifact between them.
    assert!(
        head + tail >= short.len(),
        "the two artifacts differ in more than one place: they agree on {head} lines from the \
         top and {tail} from the bottom, of {}",
        short.len()
    );
    let tail = short.len() - head;
    long[head..long.len() - tail].to_vec()
}

/// A scoped run is not a full-corpus run with one block added, and the
/// difference is the runner's rather than this crate's.
///
/// Every document of a scoped run has a prior version, including the ones the
/// change did not name, so the two `needs_prior` rules evaluate over all of
/// them. A document whose every instance is one of those is unchecked in a
/// full-corpus run and checked here, and both the coverage count and the
/// `coverage.document_unchecked` finding move with it.
///
/// A reviewer who diffs the recorded scoped artifacts against the full-corpus
/// ones meets that difference beside the block, and this is what it is.
#[test]
fn a_scoped_run_checks_a_document_a_full_corpus_run_cannot() {
    let full = fixture_run().run;
    let scoped = scoped_run().run;
    assert!(
        full.coverage.checked() < scoped.coverage.checked(),
        "a scoped run checks at least one document a full-corpus run leaves unchecked"
    );
    let unchecked = |run: &Run| {
        run.findings
            .iter()
            .filter(|finding| finding.rule == "coverage.document_unchecked")
            .count()
    };
    assert!(unchecked(&full) > unchecked(&scoped));
}

/// Every format states the scoping a second way, and this test asserted the
/// opposite until #233.
///
/// A full-corpus run skips every instance of the two `needs_prior` rules with
/// the reason `change-scoped-only`, and a scoped run skips none of them. That is
/// the same difference #230 closed, read off the outcome of the instances rather
/// than off the manifest, and it is the second thing a consumer can now hold one
/// run against another with.
///
/// The committed form of this test named the drop and required it: it asserted
/// that the three translations carry no `change-scoped` anywhere. A test that
/// holds a defect in place passes for as long as the defect stands, which is
/// what it did.
#[test]
fn every_format_states_the_scoping_a_second_way() {
    for format in Format::ALL {
        let full = render(&fixture_run(), format);
        assert!(
            full.contains("change-scoped-only"),
            "the {} artifact of a full-corpus run names no change-scoped-only skip",
            format.name()
        );
        let scoped = render(&scoped_run(), format);
        assert!(
            !scoped.contains("change-scoped-only"),
            "the {} artifact of a scoped run names a change-scoped-only skip, and a scoped run \
             reaches a verdict on every one of them",
            format.name()
        );
    }
}

/// The corpus tree one artifact states, read the way a consumer of that format
/// reads it.
///
/// The data formats are parsed and the member read. The text report writes the
/// value on the line under its `tree` heading, and the Markdown report writes it
/// in the opening sentence as `tree <value>`.
fn stated_tree(format: Format, artifact: &str) -> String {
    match format {
        Format::Json => text(&parse(artifact), "tree"),
        Format::Sarif => {
            let bag = member(&runs(&parse(artifact))[0], "properties")
                .and_then(|properties| member(&properties, "headwater"))
                .expect("the property bag");
            text(&bag, "tree")
        }
        Format::Text => {
            let mut lines = artifact.lines();
            lines
                .by_ref()
                .find(|line| *line == "tree")
                .expect("a `tree` heading");
            lines
                .next()
                .expect("a line under the heading")
                .trim()
                .to_string()
        }
        Format::Markdown => {
            let opening = artifact.lines().nth(2).expect("the opening sentence");
            let (_, after) = opening
                .split_once("tree `")
                .unwrap_or_else(|| panic!("no tree in the opening sentence: {opening}"));
            after
                .split('`')
                .next()
                .expect("a closing backtick")
                .to_string()
        }
    }
}

/// A row that no check reads moves the corpus tree in every format, and moves
/// no entry of the read set (HW-OBL-0028).
///
/// [The assurance model](../../../../docs/spec/assurance-model.md) asks a run to
/// report the state that it evaluated, and the read set is not that state: it
/// holds what the checks read, and a merge can add a file that no check reads.
/// The added row here is such a file, a source file that the census walked and
/// read no bytes of. So three builds fail this case: a format that omits the
/// tree, a tree that is the identity of the read set, and a tree that reuses
/// the probe plan's digest, which covers typed rows alone.
#[test]
fn a_row_no_check_reads_moves_the_tree_in_every_format_and_no_read_set_entry() {
    let ran = fixture_run();
    let mut grown = fixture_run();
    grown.census.rows.push(census::Row {
        path: "zz-no-check-reads-this.rs".to_string(),
        outcome: census::Outcome::NotADocument,
        document: None,
        digest: None,
        resolved: None,
    });
    let before = ran.census.tree_digest();
    let after = grown.census.tree_digest();
    assert_ne!(before, after, "the census function moves with the row");
    for format in Format::ALL {
        let was = render(&ran, format);
        let now = render(&grown, format);
        assert_eq!(
            stated_tree(format, &was),
            before,
            "{} states the tree of the census it rendered",
            format.name()
        );
        assert_eq!(
            stated_tree(format, &now),
            after,
            "{} states the tree of the census it rendered, after the row arrived",
            format.name()
        );
    }
    let read_set = |artifact: &str| format!("{:?}", member(&parse(artifact), "read_set"));
    assert_eq!(
        read_set(&render(&ran, Format::Json)),
        read_set(&render(&grown, Format::Json)),
        "a row that no check reads is not in the read set"
    );
}

/// The coverage block of one artifact, in the two formats that carry data.
fn coverage_block(format: Format, artifact: &str) -> Value {
    let document = parse(artifact);
    let holder = match format {
        Format::Json => document,
        Format::Sarif => member(&runs(&document)[0], "properties")
            .and_then(|properties| member(&properties, "headwater"))
            .expect("the property bag"),
        _ => panic!("{} carries no parseable coverage", format.name()),
    };
    member(&holder, "coverage").expect("the coverage block")
}

/// One member of the coverage block, as a number.
fn count(block: &Value, key: &str) -> usize {
    text(block, key).parse().expect("a whole number")
}

/// Every format states how many of the run's instances reached no verdict, and
/// under which class.
///
/// [The assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
/// asks OB-COV-3 for the skips with their reasons, and three of the four formats
/// carried the instance total and nothing else. A consumer read `266 instances`
/// off a run where 66 of them decided nothing.
///
/// The two data formats are parsed and the member read. The two prose formats
/// assert a whole sentence, because every artifact of this engine carries a
/// sha256 in hexadecimal and a finding carries a line number, so an assertion
/// that one of them contains a short run of digits is true whatever the emitter
/// wrote.
#[test]
fn every_format_states_how_many_instances_reached_no_verdict() {
    let ran = fixture_run();
    let skipped = ran.run.coverage.skipped();
    let classes = ran.run.coverage.skips().len();
    assert!(
        skipped > 0 && classes > 1,
        "the tree skips under more than one class"
    );

    for format in [Format::Json, Format::Sarif] {
        let block = coverage_block(format, &render(&ran, format));
        assert_eq!(count(&block, "instances"), ran.run.coverage.instances);
        assert_eq!(count(&block, "skipped"), skipped);
        let skips = member(&block, "skips")
            .expect("the skip classes")
            .as_seq()
            .expect("an array")
            .iter()
            .map(|entry| entry.value.clone())
            .collect::<Vec<Value>>();
        assert_eq!(
            skips.len(),
            classes,
            "one entry per class in {}",
            format.name()
        );
        let summed: usize = skips.iter().map(|entry| count(entry, "instances")).sum();
        assert_eq!(
            summed, skipped,
            "the classes partition the skipped instances"
        );
        for (entry, (reason, instances)) in skips.iter().zip(ran.run.coverage.skips()) {
            assert_eq!(&text(entry, "reason"), reason);
            assert_eq!(count(entry, "instances"), *instances);
        }
        // Present rather than absent, and empty. This is a full-corpus run, so
        // the rule that declares the prior version skips and reads nothing
        // outside the census, and the two rules over the claim store read a
        // path that `Coverage::of` exempts by name (#1146). A member that
        // appeared only when it was non-empty would make a reader tell "none"
        // from "not reported".
        let outside: Vec<String> = member(&block, "unaccounted")
            .expect("the unaccounted paths")
            .as_seq()
            .expect("an array")
            .iter()
            .map(|path| scalar(&path.value))
            .collect();
        assert!(
            outside.is_empty(),
            "nothing read outside the census in {}: {outside:?}",
            format.name()
        );
    }

    let text_report = render(&ran, Format::Text);
    let markdown = render(&ran, Format::Markdown);
    assert!(text_report.contains("580 check instances"));
    assert!(
        markdown.contains("It created 580 check instances, and 183 of them reached no verdict.")
    );
    // The report is laid out at a width, so a long reason arrives over more
    // than one line. The class is a run of words either way.
    let flat = flowed(&text_report);
    for (reason, instances) in ran.run.coverage.skips() {
        assert!(
            flat.contains(&flowed(&format!("{instances} skipped: {reason}"))),
            "the text report states no `{reason}` class"
        );
        assert!(
            markdown.contains(&format!("- {instances} — {reason}")),
            "the markdown report states no `{reason}` class"
        );
    }
}

/// A path that no census row accounts for is named in the artifact.
///
/// `Coverage::unaccounted` is written when an instance reads a file the census
/// never walked. That was unreachable until `lifecycle.deletion.not_permitted`,
/// which reads the version of every path a change named that no row holds. The
/// two rules of `headwater_check::claim` read `.headwater/ids`, which sits
/// beside the corpus root, and `Coverage::of` exempts that path by name
/// (#1146), so a run of the fixture tree writes the empty block. This test
/// predates all three and keeps its own state, because what it holds is the
/// emitter rather than the rule: one instance over a path that is on no row of
/// a real census.
///
/// What it proves is what the block is for — a check that read outside the
/// denominator read outside the set every coverage guarantee is computed over,
/// and the reader who can act on that needs the path rather than a count of
/// them.
#[test]
fn a_path_the_census_never_walked_is_named_and_not_counted() {
    let ran = fixture_run();
    let stray = "check/spec/a-file-no-walk-of-this-tree-reaches.md";
    let outside = headwater_check::Coverage::of(
        &ran.census,
        &[headwater_check::instance::Instance::of(
            "duplicate.identifier",
            headwater_check::scope::Grain::Document,
            vec![headwater_check::instance::Input {
                path: stray.to_string(),
                digest: None,
            }],
            headwater_check::instance::Outcome::Passed,
        )],
    );
    assert_eq!(outside.unaccounted, [stray]);
    let block = parse(&headwater_adapter::json::coverage(&outside, &[]).render_pretty());
    let named: Vec<String> = member(&block, "unaccounted")
        .expect("the unaccounted paths")
        .as_seq()
        .expect("an array")
        .iter()
        .map(|path| scalar(&path.value))
        .collect();
    assert_eq!(
        named,
        [stray.to_string()],
        "the path, and not a count of them"
    );
    // And the empty case is a different artifact, so the member states which of
    // the two this run was. It is composed here as well as taken from `ran`
    // below, so the comparison holds whatever the fixture tree reads.
    let inside = ran.census.rows[0].path.clone();
    let clean = headwater_check::Coverage::of(
        &ran.census,
        &[headwater_check::instance::Instance::of(
            "duplicate.identifier",
            headwater_check::scope::Grain::Document,
            vec![headwater_check::instance::Input {
                path: inside,
                digest: None,
            }],
            headwater_check::instance::Outcome::Passed,
        )],
    );
    assert!(clean.unaccounted.is_empty());
    assert_ne!(
        headwater_adapter::json::coverage(&clean, &[]).render_pretty(),
        headwater_adapter::json::coverage(&outside, &[]).render_pretty()
    );

    // The run's own block is the empty one: the two claim rules read the store
    // in every run, and the store is exempt from the list rather than named
    // once per reader.
    assert!(
        ran.run.coverage.unaccounted.is_empty(),
        "{:?}",
        ran.run.coverage.unaccounted
    );
}

/// No two counts of the coverage block the recorded fixtures carry are equal.
///
/// The same property [`no_two_counts_of_the_scoped_fixture_are_equal`] holds for
/// the change block, and for the same reason: seven independent reads of one
/// structure, and an emitter that wrote any of them where it meant another moves
/// no recorded byte when two of them are equal.
///
/// Over the **full-corpus** fixture, because a scoped run of this tree checks
/// every document it classified, so `classified` and `checked` are equal there by
/// construction. Both artifacts are recorded, so a swap of those two still fails
/// this crate.
#[test]
fn no_two_counts_of_the_coverage_block_are_equal() {
    let coverage = fixture_run().run.coverage;
    let counts = [
        ("seen", coverage.seen()),
        ("classified", coverage.classified()),
        ("checked", coverage.checked()),
        ("generated", coverage.generated()),
        ("instances", coverage.instances),
        ("skipped", coverage.skipped()),
        ("the unaccounted paths", coverage.unaccounted.len()),
    ];
    for (one, left) in counts {
        for (two, right) in counts {
            assert!(
                one == two || left != right,
                "`{one}` and `{two}` are both {left}, so an emitter that wrote one where it \
                 means the other moves no recorded byte"
            );
        }
    }
}

/// A run that skipped nothing says so, and it is not a run that reports no
/// skips.
///
/// The empty arm, and it has a location. A coverage block stands on every run,
/// so absence cannot be its statement the way it is the change block's, and
/// `"skipped": 0` with an empty class list is what "every instance this run
/// created reached a verdict" looks like. What separates that from a producer
/// with no such member to write is the shape version, which is why #233 moved it.
#[test]
fn a_run_that_skipped_nothing_is_not_a_run_that_reports_no_skips() {
    let ran = fixture_run();
    let nothing = headwater_check::Coverage::of(&ran.census, &[]);
    assert_eq!(nothing.skipped(), 0);
    let block = parse(&headwater_adapter::json::coverage(&nothing, &[]).render_pretty());
    assert_eq!(count(&block, "skipped"), 0);
    assert_eq!(
        member(&block, "skips")
            .expect("the skip classes")
            .as_seq()
            .expect("an array")
            .len(),
        0
    );
    let skipping = parse(
        &headwater_adapter::json::coverage(&ran.run.coverage, &ran.run.instances).render_pretty(),
    );
    assert_ne!(
        headwater_adapter::json::coverage(&nothing, &[]).render_pretty(),
        headwater_adapter::json::coverage(&ran.run.coverage, &ran.run.instances).render_pretty(),
        "a run that skipped nothing and a run that skipped 66 write one block"
    );
    assert!(count(&skipping, "skipped") > 0);
    // And the shape version is what dates the member, so a reader of a document
    // that carries no `skipped` knows which of the two it is holding.
    assert_eq!(headwater_adapter::json::VERSION, "1.11");
}

/// A change that named nothing is not a full-corpus run, in any of the four.
///
/// The pair #178 opens by naming, one level out: "a count over a change that
/// was never described is zero, and so is a count over a change that genuinely
/// promoted nothing". The text report told them apart before this branch and
/// the other three did not.
#[test]
fn a_change_that_named_nothing_is_not_a_full_corpus_run() {
    let nothing = named_nothing_run();
    let full = fixture_run();
    let named = nothing.run.change.as_ref().expect("the run was scoped");
    assert_eq!(named.named.documents, 0);
    assert_eq!(named.promotions, 0);
    for format in Format::ALL {
        let over_nothing = render(&nothing, format);
        assert!(
            states_the_scoping(format, &over_nothing),
            "the {} artifact of a change that named nothing states no scoping",
            format.name()
        );
        assert_ne!(
            over_nothing,
            render(&full, format),
            "the {} artifacts of a change that named nothing and of the corpus are one artifact",
            format.name()
        );
    }
}

/// The promotion count reaches every format, and it is the count the run holds.
///
/// The recorded artifacts carry zero promotions, because no document of the
/// fixture tree carries a warrant at all and a fixture that grew one would
/// re-bless the runner's own recorded reports for a reason unrelated to this.
/// So the non-zero value is exercised here, against the emitters, which are
/// what this crate is a test of.
///
/// Read out of the parsed document and never as a substring. A digest is
/// hexadecimal and a finding carries a line number, so `contains("37")` is true
/// of every artifact here whatever the emitter wrote: a probe that replaced the
/// count with a literal zero passed a test written that way, in all four.
#[test]
fn the_promotion_count_reaches_every_format() {
    let mut ran = scoped_run();
    let scoped = ran.run.change.as_mut().expect("the run was scoped");
    scoped.promotions = 37;

    let json = parse(&render(&ran, Format::Json));
    let block = member(&json, "change").expect("the change");
    assert_eq!(text(&block, "promotions"), "37");

    let document = parse(&render(&ran, Format::Sarif));
    let bag = member(&runs(&document)[0], "properties")
        .and_then(|properties| member(&properties, "headwater"))
        .and_then(|headwater| member(&headwater, "change"))
        .expect("the change");
    assert_eq!(text(&bag, "promotions"), "37");

    // The two prose formats have no member to read, so the sentence is the
    // assertion, and each one is the whole sentence rather than the number.
    assert!(render(&ran, Format::Markdown)
        .contains("37 promoted from `asserted` to `accepted` in this change."));
    assert!(render(&ran, Format::Text).contains("37 promoted from `asserted` to `accepted`"));
}

/// The change rides in the run's property bag, and in no member of the
/// vocabulary.
///
/// `invocations` is "the runtime environment of the analysis tool run" and
/// every member of it is a fact about the process. These counts are what the
/// engine made of a manifest, so they are not that. The schema decides neither
/// question: it admits a property bag on the run and on the invocation alike,
/// and it refuses an invented member on either. So this test holds the choice,
/// and the loss set states it.
#[test]
fn the_change_rides_in_the_runs_property_bag() {
    let artifact = render(&scoped_run(), Format::Sarif);
    let document = parse(&artifact);
    let run = runs(&document)[0].clone();
    let bag = member(&run, "properties")
        .and_then(|properties| member(&properties, "headwater"))
        .and_then(|headwater| member(&headwater, "change"))
        .expect("the change is in the run's property bag");
    assert_eq!(text(&bag, "documents"), "15");
    assert!(
        member(&run, "change").is_none(),
        "an invented member of the run object"
    );
    let invocation = member(&run, "invocations")
        .expect("the invocations")
        .as_seq()
        .expect("an array")[0]
        .value
        .clone();
    assert!(member(&invocation, "change").is_none());
    assert!(
        member(&invocation, "properties").is_none(),
        "the invocation carries no property bag of ours"
    );
    // And the loss set says so inside the artifact, which is what a consumer
    // that holds the bytes and not this repository reads.
    assert!(artifact.contains("run.properties.headwater.change"));
}

/// A suppressed finding is in the artifact and it is marked, and a live one is
/// in the artifact and is not.
///
/// This is the distinction a naive adapter flattens. A surface that dropped the
/// escaped findings would report a suppression nobody can count, and one that
/// showed them beside the live findings would report declared debt as a
/// regression.
#[test]
fn a_suppressed_finding_is_marked_and_a_live_one_is_not() {
    let artifact = rendered(Format::Sarif);
    let document = parse(&artifact);
    let results = results(&document);
    assert!(!results.is_empty());

    let live = results
        .iter()
        .filter(|result| member(result, "suppressions").is_none())
        .count();
    let escaped = results
        .iter()
        .filter(|result| member(result, "suppressions").is_some())
        .count();
    assert!(live > 0, "some results are live");
    assert!(escaped > 0, "some results are suppressed");

    let run = fixture_run().run;
    let all = reported(&run);
    assert_eq!(
        live,
        all.iter().filter(|entry| entry.is_live()).count(),
        "one SARIF result with no suppression per live finding"
    );
    assert_eq!(
        escaped,
        all.iter().filter(|entry| !entry.is_live()).count(),
        "one suppressed SARIF result per escaped finding"
    );
}

/// The two escape classes reach the two values SARIF has for the member.
///
/// A directive is written in the document it acts on, so it is persisted in
/// source. A task of the adoption payload is written in the lock, so it is
/// persisted outside it. The third class shares the second value when a waiver
/// mechanism exists, which is the entry the loss set carries.
#[test]
fn the_two_escape_classes_reach_the_two_sarif_kinds() {
    let artifact = rendered(Format::Sarif);
    let document = parse(&artifact);
    let mut kinds: Vec<(String, String)> = Vec::new();
    for result in results(&document) {
        let Some(suppressions) = member(&result, "suppressions") else {
            continue;
        };
        let first = suppressions.as_seq().expect("an array")[0].value.clone();
        kinds.push((
            text(&first, "kind"),
            text(
                member(&first, "properties")
                    .and_then(|bag| member(&bag, "headwater"))
                    .as_ref()
                    .expect("the property bag"),
                "escape",
            ),
        ));
    }
    assert!(kinds.contains(&(
        "inSource".to_string(),
        Escape::Suppression.name().to_string()
    )));
    assert!(kinds.contains(&(
        "external".to_string(),
        Escape::MigrationPending.name().to_string()
    )));
}

/// **The decisive case.** The text report writes a record for an escaped
/// finding too, and each record says what holds it.
///
/// The sibling of `a_suppressed_finding_is_marked_and_a_live_one_is_not`, over
/// the one format that wrote a block for a live finding alone.
/// [Checks and cache](../../../../docs/subsystems/checks-and-cache.md#a-suppressed-finding-is-in-the-output-and-it-is-marked)
/// rules it: "A suppressed finding is in the output, and it is marked. A live
/// finding, a `migration-pending` finding and a suppressed one are three
/// different things."
///
/// Asserted per escaped finding out of `reported`, never by a count and never
/// by a substring over the whole artifact: a whole-document reading is what
/// graded 47 of 47 findings as carried by a text artifact that held 44 blocks.
/// The blocks are cut with the suite's own `spans(Format::Text, …)`, which is
/// bounded to the region between the findings tally and the read-set heading,
/// so a record this case can see is a record the deletion probes below can
/// delete.
#[test]
fn the_text_report_writes_a_record_for_an_escaped_finding() {
    let ran = fixture_run();
    // The verbose form, which writes a record for every escaped finding. The
    // default form leaves out the held records (#1989), and the case after
    // this one holds what it keeps.
    let artifact = render_as(&ran, Format::Text, headwater_check::fill::WIDTH, true);
    let lines: Vec<&str> = artifact.lines().collect();
    let blocks: Vec<String> = spans(Format::Text, &lines)
        .into_iter()
        .map(|(from, to)| uncolored(&lines[from..to].join("\n")))
        .collect();

    let all = reported(&ran.run);
    let escaped: Vec<_> = all.iter().filter(|entry| !entry.is_live()).collect();
    assert!(!escaped.is_empty(), "the fixture tree escapes something");
    // Both classes, so an emitter that marked one and dropped the other fails
    // here rather than passing on the class it happens to write.
    for escape in [Escape::MigrationPending, Escape::Suppression] {
        assert!(
            escaped.iter().any(|entry| entry.escape == Some(escape)),
            "the fixture tree carries a {} finding",
            escape.name()
        );
    }

    for entry in &escaped {
        let escape = entry.escape.expect("an escaped finding carries its class");
        let at = match entry.finding.line {
            0 => entry.finding.path.clone(),
            line => format!("{}:{line}:{}", entry.finding.path, entry.finding.column),
        };
        let record = blocks
            .iter()
            .find(|block| block.contains(&at) && block.contains(entry.finding.rule))
            .unwrap_or_else(|| {
                panic!(
                    "no record of the text report names {} at {at}",
                    entry.finding.rule
                )
            });
        assert!(
            record.contains(escape.name()),
            "the record of {} at {at} does not say which escape holds it: {record}",
            entry.finding.rule
        );
    }

    // **And the census counts them.** The denominator stated relatively, never
    // as the literal it is today: this corpus was 47 findings at #644 and it
    // will move again, and a literal here would be a second copy of a count
    // that lives in `fixture.text`.
    let audited = headwater_adapter::census_at(&ran.run, Format::Text, &artifact, true);
    assert_eq!(
        (audited.findings, audited.carried),
        (all.len(), all.len()),
        "the text denominator is every reported finding, and every one is carried"
    );

    // **And the deletion probe can reach them.** The trap this case is written
    // against: both readers of this report are bounded, so an emitter that
    // wrote the records where neither looks would raise the denominator and
    // leave the probes below deleting nothing. Deleting one escaped record has
    // to cost exactly one finding, the same way deleting a live one does.
    for entry in &escaped {
        let at = match entry.finding.line {
            0 => entry.finding.path.clone(),
            line => format!("{}:{line}:{}", entry.finding.path, entry.finding.column),
        };
        let cut = spans(Format::Text, &lines)
            .into_iter()
            .find(|(from, to)| {
                let block = uncolored(&lines[*from..*to].join("\n"));
                block.contains(&at) && block.contains(entry.finding.rule)
            })
            .unwrap_or_else(|| panic!("a cuttable record for {} at {at}", entry.finding.rule));
        let after =
            headwater_adapter::census_at(&ran.run, Format::Text, &without(&artifact, &[cut]), true);
        assert_eq!(
            (after.carried, after.unaccounted.len()),
            (after.findings - 1, 1),
            "one escaped record dropped: {} at {at}",
            entry.finding.rule
        );
        assert!(after.is_defective(), "{} at {at}", entry.finding.rule);
    }
}

/// The default text report keeps the record of each suppressed finding and of
/// each live one, and the audit of that form still fails a report that drops
/// one of them (#1989).
///
/// The default form leaves out the record of a held finding, and
/// [`headwater_adapter::census_at`] subtracts that one class for that one
/// form. A subtraction that reached further would pass a report that dropped
/// a suppressed or a live finding, so this cuts one record of each and reads
/// the brief audit over what is left.
#[test]
fn the_default_text_audit_still_fails_a_dropped_live_or_suppressed_record() {
    let ran = fixture_run();
    let artifact = render(&ran, Format::Text);
    let lines: Vec<&str> = artifact.lines().collect();
    let all = reported(&ran.run);
    let held = all
        .iter()
        .filter(|entry| entry.escape == Some(Escape::MigrationPending))
        .count();
    assert!(held > 0, "the fixture tree holds a finding as debt");
    let audited = headwater_adapter::census(&ran.run, Format::Text, &artifact);
    assert_eq!(
        (audited.findings, audited.carried),
        (all.len() - held, all.len() - held),
        "the default denominator is every reported finding less the held ones"
    );
    let suppressed = all
        .iter()
        .find(|entry| entry.escape == Some(Escape::Suppression))
        .expect("the fixture tree suppresses a finding");
    let live = all
        .iter()
        .find(|entry| entry.is_live())
        .expect("the fixture tree has a live finding");
    for entry in [suppressed, live] {
        let at = match entry.finding.line {
            0 => entry.finding.path.clone(),
            line => format!("{}:{line}:{}", entry.finding.path, entry.finding.column),
        };
        let cut = spans(Format::Text, &lines)
            .into_iter()
            .find(|(from, to)| {
                let block = uncolored(&lines[*from..*to].join("\n"));
                block.contains(&at) && block.contains(entry.finding.rule)
            })
            .unwrap_or_else(|| panic!("a cuttable record for {} at {at}", entry.finding.rule));
        let after = headwater_adapter::census(&ran.run, Format::Text, &without(&artifact, &[cut]));
        assert!(
            after.is_defective(),
            "the default audit passes a report that dropped {} at {at}",
            entry.finding.rule
        );
    }
}

/// `level` is the check's severity, and the obligation's is the other member.
///
/// The fixture register declares obligations at `high`, `medium` and `low`, and
/// the tree reports findings at `error` and `warn`. If the emitter read the
/// obligation's scale, an `error` finding under a `medium` obligation would
/// carry a level derived from `medium`, and there is no such level.
#[test]
fn the_level_is_the_checks_severity_and_never_the_obligations() {
    let ran = fixture_run();
    let run = &ran.run;
    let lock = lock_digest();
    let artifact = headwater_adapter::render(
        &ran.run,
        &ran.census,
        &ran.graph,
        &subject(&lock),
        Format::Sarif,
    );
    let document = parse(&artifact);

    let mut seen = 0;
    let mut differed = 0;
    for (entry, result) in reported(run).iter().zip(results(&document)) {
        let expected = match entry.finding.severity {
            Severity::Error => "error",
            Severity::Warn => "warning",
            Severity::Info => "note",
        };
        assert_eq!(text(&result, "level"), expected, "{:?}", entry.finding.rule);
        seen += 1;
        let bag = member(&result, "properties")
            .and_then(|properties| member(&properties, "headwater"))
            .expect("the property bag");
        if let Some(declared) = member(&bag, "obligation_severity") {
            let declared = scalar(&declared);
            assert!(
                ["high", "medium", "low"].contains(&declared.as_str()),
                "the obligation scale is the other one: {declared}"
            );
            // The two scales share no value, so a member that carried the
            // obligation's severity into `level` would be caught above. This
            // counts the cases where the two are present together at all.
            differed += 1;
        }
    }
    assert!(seen > 0);
    assert!(
        differed > 0,
        "some finding names an obligation, so the two scales are both in the artifact"
    );
}

/// No rule declares the level it fires at.
///
/// A generated check reads its severity out of the taxonomy, so one rule spans
/// as many severities as there are declarations that generate it. A
/// `defaultConfiguration.level` would be a claim about the next run.
#[test]
fn no_rule_declares_a_default_configuration() {
    let artifact = rendered(Format::Sarif);
    assert!(
        !artifact.contains("defaultConfiguration"),
        "the emitter declares no level per rule"
    );
    // And every result carries its own, so nothing falls back to SARIF's
    // default of `warning`.
    let document = parse(&artifact);
    for result in results(&document) {
        assert!(member(&result, "level").is_some());
    }
}

/// The rule list describes the checker rather than the taxonomy.
///
/// Every rule the run served is in `tool.driver.rules`, and nothing else is. A
/// list built from the declarations would name a rule the engine declines to
/// evaluate, and a decline looks exactly like a constraint from the
/// declaration's side.
#[test]
fn the_rule_list_is_the_registry_that_ran() {
    let ran = fixture_run();
    let run = &ran.run;
    let lock = lock_digest();
    let artifact = headwater_adapter::render(
        &ran.run,
        &ran.census,
        &ran.graph,
        &subject(&lock),
        Format::Sarif,
    );
    let document = parse(&artifact);
    let rules = member(&runs(&document)[0], "tool")
        .and_then(|tool| member(&tool, "driver"))
        .and_then(|driver| member(&driver, "rules"))
        .expect("the rule list");
    let ids: Vec<String> = rules
        .as_seq()
        .expect("an array")
        .iter()
        .map(|rule| text(&rule.value, "id"))
        .collect();
    let served: Vec<String> = run
        .served
        .iter()
        .map(|served| served.rule.to_string())
        .collect();
    assert_eq!(ids, served);
}

/// The vendored schema is the copy OASIS published.
#[test]
fn the_vendored_schema_is_the_published_copy() {
    let bytes = std::fs::read(tests_dir().join("sarif-schema-2.1.0.json")).expect("the schema");
    assert_eq!(
        headwater_hash::hex(&bytes),
        SCHEMA_DIGEST,
        "the vendored schema is not the published one"
    );
}

#[test]
fn the_fixture_tree_renders_the_recorded_sarif() {
    compare(&tests_dir().join("fixture.sarif"), &rendered(Format::Sarif));
}

#[test]
fn the_fixture_tree_renders_the_recorded_json() {
    compare(&tests_dir().join("fixture.json"), &rendered(Format::Json));
}

#[test]
fn the_fixture_tree_renders_the_recorded_markdown() {
    compare(&tests_dir().join("fixture.md"), &rendered(Format::Markdown));
}

/// The report a person reads, recorded, which it had never been before.
///
/// The three formats above were recorded from the first day and the text was
/// not, because it was composed rather than laid out and nothing about it was
/// stable enough to diff. [#340](https://github.com/headwater-ai/headwater/issues/340)
/// laid it out, so this is the reviewable record of what the fill produces and
/// the file a later change to the fill has to re-bless.
///
/// It records the report under `--verbose`, which is the whole account. The
/// default leaves two of its blocks out, and the next case holds what it keeps.
#[test]
fn the_fixture_tree_renders_the_recorded_text() {
    compare(
        &tests_dir().join("fixture.text"),
        &render_at(&fixture_run(), Format::Text, headwater_check::fill::WIDTH),
    );
}

/// The report a person reads by default is the census, the counts and the
/// findings, and it leaves out the scope of each rule and the read set (#1990).
///
/// A report shortened by dropping a finding, or the register, is shorter too,
/// so length is not the test. The test is that the short report is the
/// verbose render with exactly those two blocks taken out, and that the
/// census audit still accounts for every finding in it.
///
/// The case renders the verbose report in its own thread and does not read
/// `fixture.text`. Under `HEADWATER_BLESS` the case above rewrites that file
/// in the same process, so a read can see it torn or stale (#2159, HW-OBL-0176).
/// The case above holds `fixture.text` to the same render byte for byte.
#[test]
fn the_default_text_report_carries_no_rule_scopes_and_no_read_set_and_loses_no_finding() {
    let ran = fixture_run();
    let short = render(&ran, Format::Text);
    // (a) Neither block is there.
    assert!(
        !short.contains("rules, and for each the scope that binds it"),
        "the default report still carries the scope of each rule"
    );
    assert!(
        !short.lines().any(|line| line == "read set"),
        "the default report still carries the read-set block"
    );
    // (b) What a reader needs is still there.
    for kept in ["\nchecks\n", "\n  register\n", "\nnot reported\n"] {
        assert!(short.contains(kept), "the default report lost {kept:?}");
    }
    assert!(
        short.contains(&format!("\n  {} findings\n", ran.run.findings.len())),
        "the default report lost the count of findings"
    );
    // The held finding is counted under the total, by severity, and its
    // per-pair record is behind `--verbose`. The suppression records stay,
    // because a suppressed finding is in the output and marked (#1989).
    assert!(
        short.contains("\n    1 held as debt: 1 error, 0 warnings\n"),
        "the default report does not count the held finding by severity"
    );
    assert!(
        !short.contains("not reported (migration-pending)"),
        "the default report still lists each held pair"
    );
    assert_eq!(
        short.matches("not reported (suppression)").count(),
        3,
        "the default report lost a suppression record"
    );
    for finding in &ran.run.findings {
        assert!(
            flowed(&short).contains(&flowed(&finding.message)),
            "the default report lost the finding {} on {}",
            finding.rule,
            finding.path
        );
    }
    // (c) The audit accounts for every finding in the short report, when it is
    // told the report is the short one.
    let audited = headwater_adapter::census_at(&ran.run, Format::Text, &short, false);
    assert!(
        !audited.is_defective(),
        "the default report lost a finding the audit cannot account for: {audited:?}"
    );
    assert!(
        !headwater_adapter::census(&ran.run, Format::Text, &short).is_defective(),
        "`census` is the audit of the default form"
    );
    // And it noticed the drop rather than ignoring it: the audit of the
    // verbose form finds the held record missing from the short report.
    assert!(
        headwater_adapter::census_at(&ran.run, Format::Text, &short, true).is_defective(),
        "the verbose audit passes a report with no record of the held finding"
    );
    // (d) The short report is the verbose one less the two blocks and the
    // held record, byte for byte, so nothing else moved.
    let verbose = render_at(&ran, Format::Text, headwater_check::fill::WIDTH);
    let (before_rules, rules_on) = verbose
        .split_once("  rules, and for each the scope that binds it\n")
        .expect("the verbose report carries the scope of each rule");
    let (_, register_on) = rules_on
        .split_once("  register\n")
        .expect("the register follows the rule scopes");
    let (expected, _) = format!("{before_rules}  register\n{register_on}")
        .split_once("\nread set\n")
        .map(|(head, tail)| (head.to_string(), tail.to_string()))
        .expect("the verbose report carries the read-set block");
    let expected = without_held_records(&expected);
    assert_eq!(short, expected);
    assert_eq!(
        short,
        render_as(&ran, Format::Text, headwater_check::fill::WIDTH, false),
        "`render` is the default form of `render_at`"
    );
}

/// `report` with every `migration-pending` record of its `not reported` block
/// taken out, and the block's heading too where nothing is left under it.
///
/// A record is a line indented by two spaces and every deeper line after it,
/// which is the grain the census audit cuts the text report at.
fn without_held_records(report: &str) -> String {
    let Some((head, block)) = report.split_once("\nnot reported\n") else {
        return report.to_string();
    };
    let mut records: Vec<String> = Vec::new();
    let mut rest = String::new();
    let mut in_block = true;
    for line in block.split_inclusive('\n') {
        if in_block && line.starts_with("  ") && !line.starts_with("   ") {
            records.push(line.to_string());
        } else if in_block && line.starts_with("   ") {
            records
                .last_mut()
                .expect("a deeper line follows a record")
                .push_str(line);
        } else {
            in_block = false;
            rest.push_str(line);
        }
    }
    let kept: String = records
        .into_iter()
        .filter(|record| !record.contains("not reported (migration-pending)"))
        .collect();
    match kept.is_empty() {
        true => format!("{head}{rest}"),
        false => format!("{head}\nnot reported\n{kept}{rest}"),
    }
}

/// The default width is the width, and a wider one is a different report.
#[test]
fn the_width_a_caller_states_is_the_width_the_report_is_laid_out_at() {
    let ran = fixture_run();
    let ordinary = render_at(&ran, Format::Text, headwater_check::fill::WIDTH);
    assert_eq!(
        render_as(&ran, Format::Text, headwater_check::fill::WIDTH, false),
        render(&ran, Format::Text),
        "`render` is `render_at` at the standard width"
    );
    let wide = render_at(&ran, Format::Text, headwater_check::fill::WIDEST);
    assert_ne!(wide, ordinary, "the widest band widened nothing");
    // The same words either way. Only the breaks moved.
    assert_eq!(flowed(&wide), flowed(&ordinary));
    for (width, report) in [
        (headwater_check::fill::WIDTH, &ordinary),
        (headwater_check::fill::WIDEST, &wide),
    ] {
        // Everything but the read-set block, which is the artifact a gate
        // parses and is exempt for the reason `text.rs` states.
        let (laid_out, _) = report
            .split_once("\nread set\n")
            .expect("the report carries a read-set block");
        for line in laid_out.lines() {
            if line.chars().count() > width {
                assert!(
                    headwater_check::fill::unfoldable(line, width),
                    "at {width} columns a line the fill could have narrowed is {}: {line}",
                    line.chars().count()
                );
            }
        }
    }
}

/// The three machine formats ignore the width, at both ends of the band.
#[test]
fn a_width_reaches_the_report_a_person_reads_and_no_other_format() {
    let ran = fixture_run();
    for format in [Format::Json, Format::Sarif, Format::Markdown] {
        assert_eq!(
            render_at(&ran, format, headwater_check::fill::WIDEST),
            render(&ran, format),
            "`--format {}` is not laid out at a width",
            format.name()
        );
    }
}

/// The read-set block of the report is the artifact `--read-set` writes.
///
/// It is written verbatim to a file by `headwater check --read-set` and read
/// back by `headwater_check::Recorded::parse` in `headwater gate`, so it is a
/// grammar rather than prose and the fill does not touch it. This is the case
/// that goes red the day somebody folds it, at both ends of the band.
#[test]
fn the_read_set_block_is_not_laid_out_at_any_width() {
    let ran = fixture_run();
    let written = ran.run.read_set.render();
    assert!(!written.is_empty(), "the fixture run has a read set");
    for width in [headwater_check::fill::WIDTH, headwater_check::fill::WIDEST] {
        let report = render_at(&ran, Format::Text, width);
        let (_, block) = report
            .split_once("\nread set\n")
            .expect("the report carries a read-set block");
        let indented: String = written
            .lines()
            .map(|line| match line.is_empty() {
                true => String::from("\n"),
                false => format!("  {line}\n"),
            })
            .collect();
        assert_eq!(block, indented, "at {width} columns the block moved");
    }
}

// The same three formats over the same tree, scoped to a change. A reviewer
// reads these against the three above and the difference is the whole of what
// #230 shipped.

#[test]
fn a_scoped_run_renders_the_recorded_sarif() {
    compare(
        &tests_dir().join("fixture.scoped.sarif"),
        &render(&scoped_run(), Format::Sarif),
    );
}

#[test]
fn a_scoped_run_renders_the_recorded_json() {
    compare(
        &tests_dir().join("fixture.scoped.json"),
        &render(&scoped_run(), Format::Json),
    );
}

// The same formats over the same tree, narrowed by a path filter (#2101).

#[test]
fn a_filtered_run_renders_the_recorded_sarif() {
    compare(
        &tests_dir().join("fixture.filtered.sarif"),
        &render(&filtered_run(), Format::Sarif),
    );
}

#[test]
fn a_filtered_run_renders_the_recorded_json() {
    compare(
        &tests_dir().join("fixture.filtered.json"),
        &render(&filtered_run(), Format::Json),
    );
}

#[test]
fn a_filtered_run_renders_the_recorded_markdown() {
    compare(
        &tests_dir().join("fixture.filtered.md"),
        &render(&filtered_run(), Format::Markdown),
    );
}

/// The filter narrows the findings and holds back the rest, and the count it
/// states is the difference: the recorded fixtures above would hold a count
/// of 0 as faithfully as the right one.
#[test]
fn a_filtered_run_holds_back_what_it_does_not_admit() {
    let whole = fixture_run();
    let ran = filtered_run();
    let filter = ran.run.filter.as_ref().expect("the run is filtered");
    assert!(!ran.run.findings.is_empty());
    assert!(filter.held_back > 0);
    assert_eq!(
        ran.run.findings.len() + filter.held_back,
        whole.run.findings.len()
    );
    assert!(ran
        .run
        .findings
        .iter()
        .all(|finding| finding.path.starts_with("check/spec/0")));
    assert_eq!(filter.unmatched, ["check/nowhere/**"]);
    assert!(whole.run.filter.is_none());
    assert!(ran.run.filter_unmatched());
    assert!(!whole.run.filter_unmatched());
}

/// A pattern that matches a finding and no census row is matched. The
/// fixture's taxonomy is no row of its census, and a rule of the taxonomy
/// reports on it, so `--path` over that file alone must not fail a strict run
/// as a pattern that matched nothing (#2101).
#[test]
fn a_filter_that_matches_only_a_finding_is_matched() {
    const LOCK: &str = "engine/crates/check/fixtures/check.taxonomy.yml";
    let whole = fixture_run();
    assert!(whole.census.rows.iter().all(|row| row.path != LOCK));
    assert!(whole
        .run
        .findings
        .iter()
        .any(|finding| finding.path == LOCK));
    let paths: Vec<String> = whole
        .census
        .rows
        .iter()
        .map(|row| row.path.clone())
        .collect();
    let run = headwater_check::filter::narrow(
        whole.run,
        &[LOCK.to_string()],
        paths.iter().map(String::as_str),
    );
    let filter = run.filter.as_ref().expect("the run is filtered");
    assert!(filter.unmatched.is_empty(), "{:?}", filter.unmatched);
    assert!(!run.findings.is_empty());
    assert!(!run.filter_unmatched());
}

#[test]
fn a_scoped_run_renders_the_recorded_markdown() {
    compare(
        &tests_dir().join("fixture.scoped.md"),
        &render(&scoped_run(), Format::Markdown),
    );
}

/// A stock reader validates the document and finds the findings the run found.
///
/// Two directions. A record the reader produces that the run does not have is
/// an invented finding, and a finding of the run that the reader does not
/// produce is a dropped one. Both are valid SARIF, so the schema catches
/// neither, and this is the comparison that does.
#[test]
fn the_stock_reader_finds_the_same_findings_the_run_did() {
    for ran in [fixture_run(), scoped_run()] {
        stock_reader(&ran);
    }
}

/// One artifact, through the validator and the differential.
///
/// The scoped artifact goes through it too, because a property bag is where the
/// scoping rides and every object of this schema carries
/// `additionalProperties: false`. A member of ours written one level wrong is
/// an error there and nothing here would notice.
fn stock_reader(ran: &Ran) {
    let run = &ran.run;
    let artifact = render(ran, Format::Sarif);
    let Some(lines) = oracle(&artifact) else {
        return;
    };

    let mut reported_by_schema: BTreeSet<String> = BTreeSet::new();
    for line in &lines {
        let mut fields = line.split('\t');
        match fields.next() {
            Some("schema") => assert_eq!(
                fields.next(),
                Some("valid"),
                "the stock validator refused the document:\n{}",
                lines.join("\n")
            ),
            Some("result") => {
                reported_by_schema.insert(fields.collect::<Vec<&str>>().join("\t"));
            }
            _ => {}
        }
    }

    let mut reported_by_engine: BTreeSet<String> = BTreeSet::new();
    for entry in reported(run) {
        let finding = entry.finding;
        reported_by_engine.insert(format!(
            "{}\t{}\t{}\t{}\t{}",
            finding.rule,
            finding.path,
            finding.line,
            headwater_adapter::sarif::level(finding.severity),
            match entry.escape {
                None => "live",
                Some(escape) => headwater_adapter::sarif::kind(escape),
            }
        ));
    }

    let invented: Vec<&String> = reported_by_schema.difference(&reported_by_engine).collect();
    let dropped: Vec<&String> = reported_by_engine.difference(&reported_by_schema).collect();
    assert!(invented.is_empty(), "the emitter invented {invented:?}");
    assert!(dropped.is_empty(), "the emitter dropped {dropped:?}");
    assert!(!reported_by_engine.is_empty());
}

/// Run the oracle, or report why it did not run.
///
/// `None` when Python or the `jsonschema` package is absent, which is the case
/// in the pinned build container. `HEADWATER_SARIF_VALIDATOR` turns that into a
/// failure, so this gate cannot go quiet by losing a dependency.
fn oracle(artifact: &str) -> Option<Vec<String>> {
    let required = std::env::var_os("HEADWATER_SARIF_VALIDATOR").is_some();
    let written = Path::new(env!("CARGO_TARGET_TMPDIR")).join("adapter.sarif");
    std::fs::create_dir_all(written.parent().expect("a parent")).expect("the temporary directory");
    std::fs::write(&written, artifact).expect("cannot write the artifact");
    let ran = Command::new("python3")
        .arg(tests_dir().join("sarif_oracle.py"))
        .arg(tests_dir().join("sarif-schema-2.1.0.json"))
        .arg(&written)
        .output();
    let reason = match ran {
        Ok(output) if output.status.success() => {
            return Some(
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .map(str::to_string)
                    .collect(),
            )
        }
        Ok(output) => String::from_utf8_lossy(&output.stderr).trim().to_string(),
        Err(error) => error.to_string(),
    };
    assert!(
        !required,
        "HEADWATER_SARIF_VALIDATOR is set and the stock validator did not run, so nothing \
         outside this repository pins the reading of SARIF: {reason}\nInstall it with: \
         pip install jsonschema"
    );
    eprintln!(
        "note: the stock SARIF validator did not run ({reason}), so this test proved nothing"
    );
    None
}

// A reader for the artifacts, which is the YAML loader: JSON is a subset of the
// YAML 1.2 core schema this engine already implements, and a second parser is
// the drift the assurance model (docs/spec/assurance-model.md) names.

use headwater_yaml::Value;

fn parse(artifact: &str) -> Value {
    headwater_yaml::load(artifact)
        .unwrap_or_else(|errors| panic!("the artifact does not parse: {errors:?}"))
        .value
}

fn member(value: &Value, key: &str) -> Option<Value> {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .map(|spanned| spanned.value.clone())
}

fn text(value: &Value, key: &str) -> String {
    match member(value, key) {
        Some(Value::Scalar(scalar)) => headwater_yaml::core_schema::as_str(&scalar).to_string(),
        _ => panic!("no `{key}` member"),
    }
}

fn scalar(value: &Value) -> String {
    match value {
        Value::Scalar(found) => headwater_yaml::core_schema::as_str(found).to_string(),
        _ => panic!("not a scalar"),
    }
}

fn runs(document: &Value) -> Vec<Value> {
    member(document, "runs")
        .expect("the runs")
        .as_seq()
        .expect("an array")
        .iter()
        .map(|spanned| spanned.value.clone())
        .collect()
}

fn results(document: &Value) -> Vec<Value> {
    member(&runs(document)[0], "results")
        .expect("the results")
        .as_seq()
        .expect("an array")
        .iter()
        .map(|spanned| spanned.value.clone())
        .collect()
}

/// A member of one artifact, by path.
fn at<'a>(
    value: &'a headwater_yaml::Spanned<headwater_yaml::Value>,
    path: &[&str],
) -> Option<&'a headwater_yaml::Spanned<headwater_yaml::Value>> {
    let mut found = value;
    for key in path {
        found = found.value.as_map()?.get(key)?;
    }
    Some(found)
}

/// The members a run-level carrier names are the members the artifact writes.
///
/// The census holds the artifact to the declaration. Nothing held the
/// declaration to the artifact, and without this a member could leave the list
/// in silence: the audit would then ask for less, every count would still add
/// up, and the entry would read as held. It is the same weakening that produced
/// #233 one grain out, where the entry named a bag and the bag was there.
///
/// Derived rather than listed. Every entry of every loss set that names members
/// is read out of the declaration, and the names are read out of the emitted
/// bytes. An emitter that adds a member to a declared block fails this too,
/// because a value that reaches an artifact and no declaration is a value the
/// loss set does not account for.
#[test]
fn the_members_a_carrier_names_are_the_members_the_artifact_writes() {
    let mut checked = 0;
    for ran in [fixture_run(), scoped_run()] {
        for format in Format::ALL {
            let artifact = render(&ran, format);
            let Ok(root) = headwater_yaml::load(&artifact) else {
                continue;
            };
            let Some(runs) = at(&root, &["runs"]).and_then(|found| found.value.as_seq()) else {
                continue;
            };
            let object = runs.first().expect("one run");
            for entry in format.loss() {
                let Carrier::Run { places, when } = entry.carrier else {
                    continue;
                };
                if !when(&ran.run) {
                    continue;
                }
                for place in places.iter().filter(|place| !place.members.is_empty()) {
                    let block = at(object, place.at).expect("the block the entry names");
                    let written: BTreeSet<&str> = block
                        .value
                        .as_map()
                        .expect("a mapping")
                        .iter()
                        .map(|member| member.key.value.as_str())
                        .collect();
                    let declared: BTreeSet<&str> = place.members.iter().copied().collect();
                    assert_eq!(declared, written, "{} in {}", entry.field, format.name());
                    checked += 1;
                }
            }
        }
    }
    // Two entries over the full-corpus run and the scoped one, minus the change
    // entry that a full-corpus run does not write.
    assert_eq!(checked, 3);
}

/// The `read set` heading, which is where every artifact's finding region ends
/// in the text report.
const READ_SET: &str = "read set";

/// One line with its escape sequences removed.
fn uncolored(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find('\u{1b}') {
        out.push_str(&rest[..at]);
        rest = match rest[at..].find('m') {
            Some(end) => &rest[at + end + 1..],
            None => "",
        };
    }
    out.push_str(rest);
    out
}

/// The text report as a person at a terminal reads it: colored.
///
/// `headwater check` picks `Ansi` for that format on a terminal and hands those
/// bytes to the census, so this is the rendering the audit meets on a real
/// desk. No other caller of this suite renders it.
fn painted(ran: &Ran, width: usize) -> String {
    let lock = lock_digest();
    headwater_adapter::render_at(
        &ran.run,
        &ran.census,
        &ran.graph,
        &subject(&lock),
        Format::Text,
        width,
        headwater_check::paint::ColorMode::Ansi,
        false,
    )
}

/// Every span of an artifact that carries one finding, as a half-open range of
/// line numbers.
///
/// The suite cuts the artifact for itself rather than calling the reader under
/// test, because a test that cut with the instrument it audits would report that
/// the instrument agrees with itself.
fn spans(format: Format, lines: &[&str]) -> Vec<(usize, usize)> {
    match format {
        Format::Sarif | Format::Json => {
            let (key, outer) = match format {
                Format::Sarif => ("\"results\": [", "      "),
                _ => ("\"findings\": [", "  "),
            };
            let indent = format!("{outer}  ");
            let open = lines
                .iter()
                .position(|line| line.trim() == key)
                .expect("the finding array opens");
            let close = (open + 1..lines.len())
                .find(|line| {
                    lines[*line] == format!("{outer}]") || lines[*line] == format!("{outer}],")
                })
                .expect("the finding array closes");
            let mut found = Vec::new();
            let mut at = None;
            for (line, text) in lines.iter().enumerate().take(close).skip(open + 1) {
                if *text == format!("{indent}{{") {
                    at = Some(line);
                }
                if *text == format!("{indent}}}") || *text == format!("{indent}}},") {
                    found.push((at.expect("a record opened"), line + 1));
                    at = None;
                }
            }
            found
        }
        // A row of either table. The two header rows name `Where` in the column
        // a finding names its path in, and a separator row names none.
        Format::Markdown => lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.starts_with('|') && !line.starts_with("|---"))
            .filter(|(_, line)| line.split('|').nth(2).map(str::trim) != Some("Where"))
            .map(|(line, _)| (line, line + 1))
            .collect(),
        // Every block of the region between the tally and the read set, each one
        // opening on a line indented exactly two.
        Format::Text => {
            // Uncolored copies, because the two headings this cut is bounded by
            // are painted under `Ansi` and the cut has to land in the same place
            // under both renderings.
            let bare: Vec<String> = lines.iter().map(|line| uncolored(line)).collect();
            // The tally line itself, `  <count> findings`, and not the first
            // line of the report that happens to end in that word. The block it
            // opens is a summary rather than a record, and a cut that swept it
            // in would report a deletion the census is right to pass over.
            let tally = bare
                .iter()
                .position(|line| {
                    let mut token = line.split_whitespace();
                    matches!(
                        (token.next(), token.next(), token.next()),
                        (Some(count), Some("findings"), None)
                            if count.chars().all(|char| char.is_ascii_digit())
                    )
                })
                .expect("the findings tally");
            // The read set closes the region under `--verbose`, and the end of
            // the report closes it in the default, which writes none (#1990).
            let end = bare
                .iter()
                .position(|line| line.trim() == READ_SET)
                .unwrap_or(bare.len());
            let opens: Vec<usize> = (tally + 1..end)
                .filter(|line| lines[*line].starts_with("  ") && !lines[*line].starts_with("   "))
                .collect();
            opens
                .iter()
                .enumerate()
                .map(|(at, open)| (*open, *opens.get(at + 1).unwrap_or(&end)))
                .collect()
        }
    }
}

/// One artifact with the lines of the named spans removed.
fn without(artifact: &str, cut: &[(usize, usize)]) -> String {
    let lines: Vec<&str> = artifact.lines().collect();
    let kept: Vec<&str> = lines
        .iter()
        .enumerate()
        .filter(|(line, _)| !cut.iter().any(|(from, to)| line >= from && line < to))
        .map(|(_, text)| *text)
        .collect();
    kept.join("\n") + "\n"
}

/// One `(rule, path)` pair that at least two live findings of the run share.
///
/// Live, and no longer because the text report writes a live block alone —
/// `#651` ended that, and every format now writes a record for every reported
/// finding. The filter stays for the reason the probes below need: a pair this
/// suite drops has to leave a sibling record behind in every format, so that a
/// reader asking whether the rule and the path appear anywhere still passes and
/// only a per-record reader fails. Restricting the pair to the live set is what
/// guarantees that sibling. The recorded corpus supplies four
/// `obligation.disposition.not_one` findings on the taxonomy fixture, and this
/// reads the pair off the run rather than naming it.
fn a_repeated_pair(ran: &Ran) -> (&'static str, String) {
    let live: Vec<(&'static str, String)> = reported(&ran.run)
        .iter()
        .filter(|entry| entry.is_live())
        .map(|entry| (entry.finding.rule, entry.finding.path.clone()))
        .collect();
    live.iter()
        .find(|pair| live.iter().filter(|other| other == pair).count() > 1)
        .expect("two live findings share a rule and a path")
        .clone()
}

/// **The decisive case.** One dropped record is one unaccounted finding, in
/// every format.
///
/// The record dropped is one of a pair another finding of the same run repeats,
/// so a reader that asked whether the artifact mentions the rule and the path
/// anywhere passes it, and so does one that asked whether some record names
/// them. Measured on the substring reading this replaced: `unaccounted == 0` and
/// `carried == findings` in all four formats, which is a green census over an
/// artifact that lost a finding.
#[test]
fn one_dropped_record_is_one_unaccounted_finding() {
    let ran = fixture_run();
    let (rule, path) = a_repeated_pair(&ran);
    for format in Format::ALL {
        let artifact = render(&ran, format);
        let lines: Vec<&str> = artifact.lines().collect();
        let cut = spans(format, &lines)
            .into_iter()
            .find(|(from, to)| {
                let text = lines[*from..*to].join("\n");
                text.contains(rule) && text.contains(path.as_str())
            })
            .expect("a record naming the repeated pair");
        let dropped = without(&artifact, &[cut]);
        assert_ne!(dropped, artifact, "{}: a record was removed", format.name());

        let full = headwater_adapter::census(&ran.run, format, &artifact);
        let after = headwater_adapter::census(&ran.run, format, &dropped);
        assert_eq!(
            (full.carried, full.unaccounted.len()),
            (full.findings, 0),
            "{}: the whole artifact",
            format.name()
        );
        assert_eq!(
            (after.carried, after.unaccounted.len()),
            (after.findings - 1, 1),
            "{}: one record dropped",
            format.name()
        );
        assert!(after.is_defective(), "{}", format.name());
    }
}

/// A record spent by one finding is not claimed by a second, even where an
/// unspent record of the same path stands before it.
///
/// The census indexes the records of each path and skips the spent ones at the
/// front of that list (#1968). A spent record behind an unspent one is the
/// case the skip does not reach, so the test of each record for being spent is
/// what holds it. The text report is cut so that a record of another rule on
/// the same path stands first, and the second record of the repeated pair is
/// gone: the second finding of the pair then meets the unspent record of the
/// other rule, and behind it the record the first finding of the pair spent.
#[test]
fn a_spent_record_behind_an_unspent_one_is_not_claimed_twice() {
    let ran = fixture_run();
    let (rule, path) = a_repeated_pair(&ran);
    let format = Format::Text;
    let artifact = render(&ran, format);
    let lines: Vec<&str> = artifact.lines().collect();
    let records = spans(format, &lines);
    let text = |(from, to): (usize, usize)| lines[from..to].join("\n");
    let pair: Vec<(usize, usize)> = records
        .iter()
        .copied()
        .filter(|&span| text(span).contains(rule) && text(span).contains(path.as_str()))
        .collect();
    assert!(pair.len() >= 2, "the repeated pair has two records");
    let (first, second) = (pair[0], pair[1]);
    let other = records
        .iter()
        .copied()
        .find(|&span| {
            span.0 >= second.1
                && !text(span).contains(rule)
                && text(span)
                    .lines()
                    .next()
                    .is_some_and(|head| head.contains(&format!(" {path}")))
        })
        .expect("a record of another rule on the same path after the pair");

    let mut reordered: Vec<&str> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if at == first.0 {
            reordered.extend(&lines[other.0..other.1]);
        }
        let inside = |(from, to): (usize, usize)| at >= from && at < to;
        if !inside(second) && !inside(other) {
            reordered.push(line);
        }
    }
    let reordered = reordered.join("\n") + "\n";

    let full = headwater_adapter::census(&ran.run, format, &artifact);
    assert_eq!((full.carried, full.unaccounted.len()), (full.findings, 0));
    let after = headwater_adapter::census(&ran.run, format, &reordered);
    assert_eq!(
        (after.carried, after.unaccounted.len()),
        (after.findings - 1, 1),
        "a record spent once was claimed a second time"
    );
}

/// The audit of a report with many records on one document takes time in
/// proportion to the records, not to their square (#1968).
///
/// One live finding is repeated until the document has `MANY_RECORDS` records
/// of one rule. The audit searched the records of that path from the first for
/// each finding, past every record already claimed, so a large report took
/// time in proportion to the square of its records. Every record is still
/// claimed once.
///
/// 320,000 records: 412.8 s for the audit with a cursor that starts from the
/// first record of the path each time, which is less work than the search
/// before the fix, and 8.7 s after the fix, on the build host in the `dev`
/// profile. The CI runner took 1.94 times as long as the build host on the one
/// case it reported, so the ceiling of 60 s is more than three times the time
/// after the fix times 1.94 and less than a fifth of the time before it.
#[test]
fn many_records_on_one_document_are_audited_in_linear_time() {
    const MANY_RECORDS: usize = 320_000;
    let ran = fixture_run();
    let (rule, path) = a_repeated_pair(&ran);
    let one = ran
        .run
        .findings
        .iter()
        .find(|finding| finding.rule == rule && finding.path == path)
        .expect("the repeated pair is in the findings")
        .clone();
    let mut run = ran.run.clone();
    let before = run.findings.len();
    run.findings.extend(std::iter::repeat_n(one, MANY_RECORDS));
    let artifact = render_run(&run, &ran, Format::Text);
    let started = std::time::Instant::now();
    let audit = headwater_adapter::census(&run, Format::Text, &artifact);
    let took = started.elapsed();
    eprintln!("the audit of {} records took {took:?}", audit.findings);
    assert!(audit.findings > before + MANY_RECORDS / 2);
    assert_eq!(
        (audit.carried, audit.unaccounted.len()),
        (audit.findings, 0)
    );
    assert!(
        took < std::time::Duration::from_secs(60),
        "the audit of {} records took {took:?}",
        audit.findings
    );
}

/// An artifact emptied of its finding records carries none of them, in every
/// format.
///
/// Relative rather than literal: the recorded corpus grows, and a count written
/// here would be a second copy of it. Measured on the substring reading this
/// replaced, over the real corpus of this repository: 68 of 68 carried and exit
/// 0 in `json`, `sarif` and `text`, over an artifact holding no finding at all.
#[test]
fn an_artifact_emptied_of_its_records_carries_no_finding() {
    for ran in [fixture_run(), scoped_run()] {
        for format in Format::ALL {
            let artifact = render(&ran, format);
            let lines: Vec<&str> = artifact.lines().collect();
            let emptied = without(&artifact, &spans(format, &lines));
            let after = headwater_adapter::census(&ran.run, format, &emptied);
            assert!(after.findings > 0, "{}", format.name());
            assert_eq!(after.carried, 0, "{}: {:?}", format.name(), after.carried);
            assert_eq!(after.unaccounted.len(), after.findings, "{}", format.name());
            assert!(after.is_defective(), "{}", format.name());
        }
    }
}

/// **The colored report is read the way the piped one is.**
///
/// The case that was missing, and the reason a regression reached a reviewer.
/// `headwater check` renders `Ansi` for the text report when stdout is a
/// terminal and censuses those bytes, and every automated eye on this
/// repository — CI, `cargo test`, the commit gate and the `Stop` hook — captures
/// stdout and therefore gets `Plain`. So a reader keyed on anything color
/// removes is green everywhere a machine looks and red everywhere a person
/// does. `paint::severity_word` writes a glyph under `Plain` and none under
/// `Ansi`, and keying the block cut on that glyph exited 1 on a real terminal
/// with all 68 findings of this repository reported as dropped.
///
/// Both renderings of one run, at three widths, because a fold moves the
/// severity word off the line the location opens.
#[test]
fn the_colored_report_is_read_the_way_the_piped_one_is() {
    for ran in [fixture_run(), scoped_run()] {
        let (rule, path) = a_repeated_pair(&ran);
        for width in [80, 100, 120] {
            let artifact = painted(&ran, width);
            assert!(artifact.contains('\u{1b}'), "the report is colored");
            let full = headwater_adapter::census(&ran.run, Format::Text, &artifact);
            assert!(
                !full.is_defective(),
                "the colored report at {width}: {:?}",
                full.unaccounted
            );
            assert_eq!((full.carried, full.findings), (full.findings, full.carried));
            assert!(full.findings > 0);

            // And it still fails for the right reason, so this is not a case
            // that passes by reading nothing.
            let lines: Vec<&str> = artifact.lines().collect();
            let cut = spans(Format::Text, &lines)
                .into_iter()
                .find(|(from, to)| {
                    let text = uncolored(&lines[*from..*to].join("\n"));
                    text.contains(rule) && text.contains(path.as_str())
                })
                .expect("a record naming the repeated pair");
            let after =
                headwater_adapter::census(&ran.run, Format::Text, &without(&artifact, &[cut]));
            assert_eq!(
                (after.carried, after.unaccounted.len()),
                (after.findings - 1, 1),
                "the colored report at {width}, one record dropped"
            );
        }
    }
}

/// The reason the three cases below skip under. One string, so the class is the
/// same class in every run they build and the routing is what differs.
const ROUTED_SKIP: &str = "this fixture skipped an instance so that its routing could be read";

/// One run of the fixture tree with one more skipped instance, over the
/// documents named.
///
/// A clone of a run rather than a second walk, and a second corpus least of
/// all. Two corpora that differ by one line differ in the digest of that file,
/// and every artifact of this engine carries the read set, so a pair of runs
/// built that way differs whatever the coverage block says. That pair passes
/// against an engine that carries no routing at all, which is what a
/// corpus-shaped version of this case did on the tree that filed #235: markdown
/// was byte-identical and text, JSON and SARIF differed on two lines each, all
/// of them content digests, with the `coverage` and `findings` values comparing
/// equal. Cloning one run holds the census, the read set, the findings and every
/// other skip to the same values rather than to equal ones, so the routing is
/// the only thing left that can move a byte.
fn also_skipping(ran: &Ran, grain: Grain, over: &[&str]) -> Run {
    let mut run = ran.run.clone();
    run.instances.push(Instance::skipped(
        "link.fragment.unresolved",
        grain,
        over.iter()
            .map(|path| Input {
                path: (*path).to_string(),
                digest: None,
            })
            .collect(),
        ROUTED_SKIP,
    ));
    // The runner's own accounting, over the record this case just extended.
    // Recomputed rather than edited, so the two arms of the routing are decided
    // by `Coverage::of` here exactly as they are on a real run.
    run.coverage = Coverage::of(&ran.census, &run.instances);
    run
}

/// Every entry of `coverage.skips`, as the emitter wrote them.
fn skip_classes(run: &Run) -> Vec<Vec<(String, Json)>> {
    let Json::Object(block) = headwater_adapter::json::coverage(&run.coverage, &run.instances)
    else {
        panic!("the coverage block is an object")
    };
    let (_, skips) = block
        .iter()
        .find(|(key, _)| key == "skips")
        .expect("the skip classes");
    let Json::Array(classes) = skips else {
        panic!("the skip classes are an array")
    };
    classes
        .iter()
        .map(|class| match class {
            Json::Object(members) => members.clone(),
            _ => panic!("a class is an object"),
        })
        .collect()
}

fn text_of(members: &[(String, Json)], key: &str) -> Option<String> {
    members
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| match value {
            Json::String(text) => text.clone(),
            Json::Raw(number) => number.clone(),
            _ => panic!("{key} is a scalar"),
        })
}

fn count_of(members: &[(String, Json)], key: &str) -> usize {
    text_of(members, key)
        .unwrap_or_else(|| panic!("no `{key}`"))
        .parse()
        .expect("a number")
}

/// The one entry of `coverage.skips` whose reason is the one named.
///
/// Selected out of the parsed structure rather than cut out of the rendered
/// bytes. The first version of this helper split the text on the reason and then
/// on the next `"reason"` key, and the class this suite pushes is always the
/// last one, so the cut ran to the end of the coverage object and carried
/// `unaccounted` with it. Benign while nothing in that member names a document,
/// and a red case over correct output the day one does.
fn class_of(run: &Run, reason: &str) -> Vec<(String, Json)> {
    skip_classes(run)
        .into_iter()
        .find(|members| text_of(members, "reason").as_deref() == Some(reason))
        .unwrap_or_else(|| panic!("no class reads `{reason}`"))
}

/// The same entry, as the bytes a reader of the artifact sees.
fn routed_class(run: &Run) -> String {
    Json::Object(class_of(run, ROUTED_SKIP)).render_pretty()
}

/// The routings of one class, summed over the rows it names.
fn routings_of(members: &[(String, Json)]) -> usize {
    let Some((_, Json::Array(documents))) = members.iter().find(|(key, _)| key == "documents")
    else {
        panic!("the routed documents")
    };
    documents
        .iter()
        .map(|row| match row {
            Json::Object(fields) => count_of(fields, "routings"),
            _ => panic!("a row is an object"),
        })
        .sum()
}

fn render_run(run: &Run, ran: &Ran, format: Format) -> String {
    let lock = lock_digest();
    headwater_adapter::render(run, &ran.census, &ran.graph, &subject(&lock), format)
}

/// The first two documents of the census, in walk order.
///
/// Read off the census rather than written here, for the reason every other
/// path in this file is: a case that pinned a name stops describing the tree the
/// day somebody renames a document.
fn two_documents(ran: &Ran) -> (String, String) {
    let mut paths = ran.census.rows.iter().map(|row| row.path.clone());
    (
        paths.next().expect("a row"),
        paths.next().expect("a second"),
    )
}

/// Two runs that skipped the same count under the same class over different
/// documents write different artifacts.
///
/// The Done-when of [#235](https://github.com/headwater-ai/headwater/issues/235),
/// and the case the coverage block failed before `1.3`. Both runs skip one
/// instance of one rule under one reason. Everything else is the same value:
/// the same census, the same read set, the same findings, the same class counts,
/// the same instance total. The document each one fell on is the whole
/// difference, and before `1.3` it reached no format, so the two runs wrote one
/// artifact in all four.
#[test]
fn two_runs_that_skipped_over_different_documents_write_different_artifacts() {
    let ran = fixture_run();
    let (here, there) = two_documents(&ran);
    let over_here = also_skipping(&ran, Grain::Document, &[&here]);
    let over_there = also_skipping(&ran, Grain::Document, &[&there]);

    // The two runs are the same run in every account that is not the routing.
    assert_eq!(over_here.coverage.instances, over_there.coverage.instances);
    assert_eq!(over_here.coverage.skipped(), over_there.coverage.skipped());
    assert_eq!(over_here.coverage.skips(), over_there.coverage.skips());
    assert_eq!(over_here.findings.len(), over_there.findings.len());
    assert_eq!(
        over_here.read_set.inputs.len(),
        over_there.read_set.inputs.len()
    );

    // The content, before the artifacts. A case that asserted only that two
    // strings differ would pass on a digest, which is exactly how the defect
    // hid.
    let block_here = routed_class(&over_here);
    let block_there = routed_class(&over_there);
    assert_ne!(block_here, block_there);
    assert!(
        block_here.contains(&here) && !block_here.contains(&there),
        "the coverage block names the document the skip fell on and no other:\n{block_here}"
    );
    assert!(
        block_there.contains(&there) && !block_there.contains(&here),
        "and the same in the other direction:\n{block_there}"
    );

    // The two machine-readable formats carry it. The two prose formats declare
    // the loss instead, which is why they are asserted equal here rather than
    // left unsaid: a later change that carries the routing into one of them has
    // to come back and say so.
    for format in [Format::Json, Format::Sarif] {
        assert_ne!(
            render_run(&over_here, &ran, format),
            render_run(&over_there, &ran, format),
            "{}",
            format.name()
        );
    }
    for format in [Format::Text, Format::Markdown] {
        assert_eq!(
            render_run(&over_here, &ran, format),
            render_run(&over_there, &ran, format),
            "{}",
            format.name()
        );
        assert!(
            format
                .loss()
                .iter()
                .any(|entry| entry.field.contains("routing")),
            "{} carries no routing and declares no loss for it",
            format.name()
        );
    }
}

/// The mirror: two runs that skipped the same count over the *same* document
/// write one artifact.
///
/// So the new member is a function of the routing and not of the order two runs
/// were taken in, and the case above is reporting a difference rather than
/// noise.
#[test]
fn two_runs_that_skipped_over_one_document_write_one_artifact() {
    let ran = fixture_run();
    let (here, _) = two_documents(&ran);
    let once = also_skipping(&ran, Grain::Document, &[&here]);
    let again = also_skipping(&ran, Grain::Document, &[&here]);
    for format in Format::ALL {
        assert_eq!(
            render_run(&once, &ran, format),
            render_run(&again, &ran, format),
            "{}",
            format.name()
        );
    }
}

/// A skip routed to no document says so, and is not the same artifact as a skip
/// routed to one.
///
/// The second arm, and the one a document-keyed member alone would leave out. A
/// corpus-scoped instance is routed to no document at all, so it reaches
/// `documents` in neither run, and a reader of that member alone cannot tell
/// "this class fell on no census row" from "this producer does not report where
/// a skip fell". `unrouted` is what separates them.
#[test]
fn a_skip_routed_to_no_document_is_reported_as_routed_to_no_document() {
    let ran = fixture_run();
    let (here, _) = two_documents(&ran);
    let routed = also_skipping(&ran, Grain::Document, &[&here]);
    let unrouted = also_skipping(&ran, Grain::Corpus, &[&here]);

    let routed_block = routed_class(&routed);
    let unrouted_block = routed_class(&unrouted);

    assert!(
        routed_block.contains(&here) && routed_block.contains("\"unrouted\": 0"),
        "a routed skip names its document and counts no unrouted instance:\n{routed_block}"
    );
    assert!(
        !unrouted_block.contains(&here) && unrouted_block.contains("\"unrouted\": 1"),
        "and a corpus-scoped one names no document and says so:\n{unrouted_block}"
    );
    for format in [Format::Json, Format::Sarif] {
        assert_ne!(
            render_run(&routed, &ran, format),
            render_run(&unrouted, &ran, format),
            "{}",
            format.name()
        );
    }
}

/// The three numbers of a skip class are two populations, and this tree is what
/// tells them apart.
///
/// `instances` and `unrouted` count instances once each. `routings` counts
/// routings. So the sum a reader reaches for is wrong in one direction: the
/// routings of a class plus its `unrouted` are **at least** its `instances`, and
/// larger by one for every extra endpoint a routed instance was routed to.
///
/// The excess is asserted rather than tolerated, and it is asserted to be
/// non-zero. Every recorded artifact of this crate closed exactly until
/// [`with_an_edge_scoped_skip`] existed, so a case that asserted equality here
/// would have passed on this suite, on the check crate's fixtures, and on this
/// repository's own corpus for every class but one.
#[test]
fn the_routings_of_a_class_and_its_unrouted_exceed_its_instances_by_the_extra_endpoints() {
    for ran in [fixture_run(), scoped_run(), named_nothing_run()] {
        let walked: BTreeSet<&str> = ran
            .census
            .rows
            .iter()
            .map(|row| row.path.as_str())
            .collect();
        // The oracle, off the instance record rather than off the artifact: how
        // many census rows each skipped instance was routed to.
        let mut extra = 0;
        let mut skipped = 0;
        for instance in &ran.run.instances {
            if instance.ran() {
                continue;
            }
            skipped += 1;
            let rows = match instance.grain.routes() {
                true => instance
                    .paths()
                    .iter()
                    .filter(|path| walked.contains(*path))
                    .count(),
                false => 0,
            };
            extra += rows.saturating_sub(1);
        }
        assert_eq!(skipped, ran.run.coverage.skipped());

        let mut stated = 0;
        let mut excess = 0;
        for class in skip_classes(&ran.run) {
            let instances = count_of(&class, "instances");
            let unrouted = count_of(&class, "unrouted");
            let routings = routings_of(&class);
            assert!(
                routings + unrouted >= instances,
                "{}: {routings} routings and {unrouted} unrouted under {instances} instances",
                text_of(&class, "reason").expect("a reason")
            );
            stated += instances;
            excess += routings + unrouted - instances;
        }
        assert_eq!(
            stated, skipped,
            "the classes partition the skipped instances"
        );
        assert_eq!(
            excess, extra,
            "the excess is the extra endpoints and nothing else"
        );
        assert!(
            excess > 0,
            "this tree carries no edge-scoped skip, so a case asserting equality here would pass"
        );
    }
}

/// Every field of `Coverage::Document` is either written into the JSON
/// `coverage` object or named by an entry of `Format::Json.loss()`.
///
/// The half of [#235](https://github.com/headwater-ai/headwater/issues/235) that
/// the routing member did not close. `Format::Json` declared an empty loss set
/// and the crate documented that as the claim that it drops nothing, while
/// `Coverage::Document` carried a `class`, a `created` and a `ran` for every
/// census row and this artifact wrote none of the three. Nothing held the claim:
/// [`headwater_adapter::census`] resolves each declared entry against the bytes,
/// so a set with no entry passes over any artifact whatever the run carried.
///
/// **What it prints when the thing it protects is absent.** Delete the entry
/// from `json::LOSS` and this case names `class`, `created` and `ran` as
/// emitted nowhere and declared nowhere, and fails. Add a sixth field to
/// `Document` and the destructure below stops compiling until somebody decides
/// which side of the disjunction it falls on. Adding an entry that names no
/// field of the row does not make it pass, because the entry has to name a
/// field this case found unwritten.
#[test]
fn every_field_of_a_per_document_coverage_row_is_emitted_or_declared_lost() {
    let ran = fixture_run();
    let (here, _) = two_documents(&ran);
    let run = also_skipping(&ran, Grain::Document, &[&here]);
    let row = run
        .coverage
        .documents
        .iter()
        .find(|document| document.path == here)
        .expect("the census row the skip was routed to")
        .clone();

    // The field list, enumerated off the struct. No `..`, so a field added to
    // `Document` fails to compile here rather than passing silently, and every
    // binding is read once below, so a binding added without a name beside it
    // is an unused variable and this workspace denies warnings.
    let Document {
        path,
        class,
        created,
        ran: instances_run,
        skipped,
    } = row;
    let fields: [(&str, &dyn std::fmt::Debug); 5] = [
        ("path", &path),
        ("class", &class),
        ("created", &created),
        ("ran", &instances_run),
        ("skipped", &skipped),
    ];

    // Every member name the emitter writes anywhere under `coverage`, read off
    // the rendered value rather than off a list here. `path` is in it through
    // `coverage.skips[].documents[].path`, which is why this run is one that
    // skipped over a document: over a run with no skip at all there are no
    // per-document rows to find, and the case would report `path` adrift.
    let mut emitted = BTreeSet::new();
    names_under(
        &headwater_adapter::json::coverage(&run.coverage, &run.instances),
        &mut emitted,
    );
    assert!(
        emitted.contains("documents"),
        "this run wrote no per-document rows, so the case cannot tell an unwritten \
         field from an unskipped run: {emitted:?}"
    );

    let declared: String = Format::Json
        .loss()
        .iter()
        .map(|entry| format!("{} {}", entry.field, entry.reason))
        .collect::<Vec<String>>()
        .join(" ");
    let adrift: Vec<&str> = fields
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| !emitted.contains(*name) && !declared.contains(*name))
        .collect();
    assert!(
        adrift.is_empty(),
        "the JSON artifact writes no {adrift:?} and `Format::Json` declares no loss for it. \
         The coverage object writes {emitted:?} and the loss set reads `{declared}`"
    );
}

/// Every member name of a JSON value, at every depth.
fn names_under(value: &Json, into: &mut BTreeSet<String>) {
    match value {
        Json::Object(members) => {
            for (name, held) in members {
                into.insert(name.clone());
                names_under(held, into);
            }
        }
        Json::Array(items) => {
            for item in items {
                names_under(item, into);
            }
        }
        _ => {}
    }
}
