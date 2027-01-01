// SPDX-License-Identifier: Apache-2.0
//! A probe result, and the one property that separates it from a snapshot.
//!
//! # The test this file exists for
//!
//! `generate --check` over a committed result has to answer three questions
//! differently, and only the third one says anything about derivation:
//!
//! 1. the committed pair agrees, and the run is green;
//! 2. an ordinary edit elsewhere in the corpus leaves it green;
//! 3. **an edit to one event of the transcript turns it red.**
//!
//! The first two hold for a file somebody typed once and never regenerated. A
//! snapshot is indistinguishable from a projection under both of them, and every
//! other check in this repository would pass a typed-in rate for as long as
//! nobody looked. The third is the whole instrument, so
//! [`a_result_goes_stale_when_its_transcript_changes`] runs all three in one
//! function and asserts the third by path.
//!
//! # The recorded file, and its grain
//!
//! [`the_fixture_tree_generates_the_recorded_result`] writes the bytes of the
//! result to `fixtures/probe-result.record`. The fixture tree is small and it
//! answers one question, so an edit to the `generate` tree does not move this
//! file and an edit to this file is always about a result.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-generate --test main probe_result::
//!
//! Read the diff before committing it. A blessed fixture is the change.
//!
//! # What the recorded result shows that no assertion states as well
//!
//! Three sessions of one probe, and the three outcomes a verdict has. One
//! recorded a call that named the examined document. One recorded `calls: []`,
//! which says the recorder watched and saw nothing. One recorded no `calls` key,
//! which says nothing watched. The rate in the recorded file is over two of the
//! three, and the third is printed beside it. A grader that read a missing key
//! as an empty list would report three of three, and the recorded bytes are
//! where that shows up.

use headwater_census::census::{self, Census, Outcome};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::paint::ColorMode;
use headwater_check::Shape;
use headwater_generate::{
    check, plan, write, write_settled, Identity, Projections, Runs, Transcript, Verdict,
};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_probe::plan::Narrowing;
use headwater_probe::{Budgets, Tier};
use headwater_query::Surface;
use headwater_yaml::Mapping;
use std::convert::Infallible;
use std::path::{Path, PathBuf};

/// An envelope no run of this selection fits inside.
///
/// Two probes at 25 cents against a ceiling of 1 is `Refusal::OverBudget`, and
/// it is decided after every probe has been read.
const UNAFFORDABLE: &str = "\
tiers:
  regression:
    budget_cents: 1
    session_cost_cents: 25
    repetitions: 1
    arms: [present]
";

/// The corpus root of the fixture tree, and the output path's first segment.
const ROOT: &str = "runs";

/// The path the declaration writes, once `{run}` is the transcript's file stem.
const RESULT: &str = "runs/probe-results/first-regression.md";

const TRANSCRIPT: &str = "runs/probe-runs/first-regression.md";

/// The envelope the fixture selection is projected against.
///
/// Inline rather than a file, because no branch of this test turns on it. The
/// budget decides whether a run starts, and this test grades a run that already
/// happened.
const ENVELOPE: &str = "\
tiers:
  regression:
    budget_cents: 2000
    session_cost_cents: 25
    repetitions: 1
    arms: [present]
";

/// The lock digest the fixture transcript names, which the intake holds it to.
const LOCK: &str = "sha256:fixture";

/// The selection digest the fixture transcript names.
///
/// A real digest of the two fixture identifiers and not a placeholder, because
/// the value is compared now. A placeholder here would make the recorded pair
/// look self-consistent while one half of it was never read.
const SELECTION: &str = "sha256:c6f58f5bd22dfb4b353528edb188b7de55e447426fd4ad335559d172e000a9f9";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// Everything a surface borrows, owned, so that a test may build one.
struct Built {
    census: Census,
    graph: Graph,
    shape: Shape,
    taxonomy: Taxonomy,
    relations: Declarations,
    config: Config,
}

impl Built {
    fn over(at: &Path) -> Self {
        let corpus = Corpus::new(at.to_path_buf(), ROOT);
        let root = load_map(&fixtures_dir().join("runs.taxonomy.yml"));
        let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
        let relations = Declarations::read(&root).expect("the declarations read");
        let shape = Shape::read(&root).expect("the shape reads");
        let census = census::take(&corpus, &taxonomy);
        let graph = Graph::build(
            &census,
            &relations,
            &Resolvers::over(&corpus),
            &corpus,
            &Config::default(),
        );
        Built {
            census,
            graph,
            shape,
            taxonomy,
            relations,
            config: Config::default(),
        }
    }

    fn surface(&self) -> Surface<'_> {
        Surface::over(
            &self.census,
            &self.graph,
            &self.shape,
            &self.taxonomy,
            &self.relations,
            &self.config,
        )
    }
}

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

fn identity() -> Identity {
    Identity {
        corpus_roots: vec![ROOT.to_string()],
        exclusions: Vec::new(),
        sites: Vec::new(),
        package: "headwater/fixture".to_string(),
        version: "1.0.0".to_string(),
        lock: LOCK.to_string(),
        lock_file: None,
    }
}

/// The two inputs the caller supplies, read the way the binary reads them.
///
/// The selection comes from `headwater probe plan` and never from the
/// transcript, so a recorded run cannot name its own denominator. It goes
/// through `Runs::graded_against` for the reason the binary does: a plan that
/// stopped partway holds a part of a selection, and reading `.selected` off it
/// grades against the probes the planner reached before it gave up.
fn runs_over(built: &Built, at: &Path, envelope: &str) -> Runs {
    let mut runs = Runs::default();
    for row in &built.census.rows {
        let Outcome::Typed { kind, .. } = &row.outcome else {
            continue;
        };
        if kind != headwater_probe::intake::KIND {
            continue;
        }
        runs.transcripts.push(Transcript {
            path: row.path.clone(),
            source: std::fs::read_to_string(at.join(&row.path)).expect("the transcript reads"),
        });
    }
    let budgets = Budgets::read(envelope).expect("the envelope reads");
    runs.graded_against(&headwater_probe::Plan::over(
        &built.census,
        &built.graph,
        &built.config,
        &built.shape,
        &budgets,
        LOCK,
        Tier::Regression,
        &Narrowing::default(),
    ));
    runs
}

/// Everything one run over the tree would write, and everything it would not.
fn plan_over(at: &Path) -> headwater_generate::Plan {
    plan_priced(at, ENVELOPE)
}

/// The same, against a stated envelope, which is what a run would have cost.
fn plan_priced(at: &Path, envelope: &str) -> headwater_generate::Plan {
    plan_with(at, envelope, LOCK)
}

/// The same, over a tree that carries the stated lock. The transcript's own
/// `lock:` line stays as it is, so this moves the tree and nothing the
/// transcript read.
fn plan_locked(at: &Path, lock: &str) -> headwater_generate::Plan {
    plan_with(at, ENVELOPE, lock)
}

fn plan_with(at: &Path, envelope: &str, lock: &str) -> headwater_generate::Plan {
    let built = Built::over(at);
    let surface = built.surface();
    let root = load_map(&fixtures_dir().join("runs.taxonomy.yml"));
    let projections = Projections::read(&root).expect("the projections read");
    let identity = Identity {
        lock: lock.to_string(),
        ..identity()
    };
    plan(
        &surface,
        &built.census,
        &projections,
        &identity,
        &runs_over(&built, at, envelope),
        headwater_verbs::VERBS,
    )
}

/// The plan over a tree, and the result output it produced.
fn result_bytes(at: &Path) -> (headwater_generate::Plan, String) {
    the_result_of(plan_over(at))
}

/// The result output a plan produced.
fn the_result_of(plan: headwater_generate::Plan) -> (headwater_generate::Plan, String) {
    let bytes = plan
        .outputs
        .iter()
        .find(|output| output.path == RESULT)
        .unwrap_or_else(|| {
            panic!(
                "no output at {RESULT}. The plan wrote {:?} and declined {:?}",
                plan.outputs.iter().map(|o| &o.path).collect::<Vec<_>>(),
                plan.unwritten
                    .iter()
                    .map(|u| format!("{}: {}", u.at, u.reason))
                    .collect::<Vec<_>>()
            )
        })
        .bytes
        .clone();
    (plan, bytes)
}

/// A fresh copy of the fixture corpus under Cargo's own temporary tree.
///
/// A copy and never the fixture tree itself. This test writes a generated file
/// into the corpus root and then edits its source, and both belong to the run
/// rather than to the repository.
fn copied(name: &str) -> PathBuf {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&at);
    copy_into(&fixtures_dir().join(ROOT), &at.join(ROOT));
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

/// The verdict the run reached over the result, by path.
///
/// By path and never by [`headwater_generate::Report::has_errors`]. Every plan
/// carries the corpus descriptor as well, and the descriptor moves whenever the
/// census does — which is on the run right after this verb writes a file into
/// the corpus root. A test that read the whole run would call that movement a
/// result going stale, which is the reading this file exists to rule out.
fn verdict_over_the_result(report: &headwater_generate::Report) -> &Verdict {
    &report
        .wrote
        .iter()
        .find(|wrote| wrote.path == RESULT)
        .expect("the result is in the report")
        .verdict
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

#[test]
fn the_fixture_tree_generates_the_recorded_result() {
    let (_, bytes) = result_bytes(&fixtures_dir());
    let recorded = fixtures_dir().join("probe-result.record");
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::write(&recorded, &bytes).expect("cannot write the expectation");
        return;
    }
    let expected = std::fs::read_to_string(&recorded).unwrap_or_else(|e| {
        panic!(
            "{}: {e}. Run with HEADWATER_BLESS=1 to record it.",
            recorded.display()
        )
    });
    assert_eq!(
        expected,
        bytes,
        "\nthe result no longer matches {}",
        recorded.display()
    );
}

/// The grader version is the grader's own, so a release that bumps the engine
/// leaves every committed result as it was (#1317).
///
/// A comparison of the two values cannot hold this, because the grader version
/// and the engine version are the same number today. So the test reads the
/// source of the constant, as the version-flag wiring test does for the same
/// coincidence. It then ties the recorded result to the constant, so that the
/// generated line and the constant cannot disagree.
#[test]
fn the_result_names_the_grader_by_its_own_version_and_not_the_engine_release() {
    let source_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../probe/src/grade.rs");
    let source = std::fs::read_to_string(&source_path).expect("it reads grade.rs");
    let declarations: Vec<&str> = source
        .lines()
        .filter(|line| line.starts_with("pub const VERSION: &str ="))
        .collect();
    assert_eq!(
        declarations.len(),
        1,
        "{} does not declare `pub const VERSION: &str =` exactly once",
        source_path.display()
    );
    let value = declarations[0]
        .trim_start_matches("pub const VERSION: &str =")
        .trim();
    assert!(
        value.starts_with('"')
            && !value.contains("ENGINE")
            && !value.contains("release::")
            && !value.contains("CARGO_PKG_VERSION"),
        "the grader version is `{value}`, which is not a literal of its own: a release \
         that bumps the engine would then rewrite every committed probe result. A grading \
         change moves the grader version, and a release does not."
    );

    // The constant alone is not enough: a result takes its grader where
    // `Results` is built, and that site could read the engine release while the
    // constant stays a literal. So no code line of the grader reads the engine
    // version at all, and every `grader:` field it builds is `VERSION`. The
    // field is private, so no caller outside `grade.rs` can set it after
    // grading; that half is held by the compiler.
    let code: Vec<(usize, &str)> = source
        .lines()
        .enumerate()
        .map(|(at, line)| (at + 1, line.trim()))
        .filter(|(_, line)| !line.starts_with("//"))
        .collect();
    for (at, line) in &code {
        for engine_read in [
            "headwater_resolve",
            "release::ENGINE",
            "CARGO_PKG_VERSION",
            "env!(",
        ] {
            assert!(
                !line.contains(engine_read),
                "{}:{at} reads the engine version with `{engine_read}`: `{line}`. The grader \
                 names its own version, so a release leaves every committed result as it was.",
                source_path.display()
            );
        }
    }
    let fields: Vec<&(usize, &str)> = code
        .iter()
        .filter(|(_, line)| line.starts_with("grader:") && *line != "grader: &'static str,")
        .collect();
    assert!(
        !fields.is_empty(),
        "{} builds no `grader:` field, so this test no longer sees where a result takes its grader",
        source_path.display()
    );
    for (at, line) in fields {
        assert_eq!(
            *line,
            "grader: VERSION,",
            "{}:{at} gives a result a grader other than `VERSION`",
            source_path.display()
        );
    }

    // Under `HEADWATER_BLESS`, the fixture-tree case rewrites the record on
    // another thread of this process, and a read here can land between its
    // truncate and its write and find the file empty. So a blessed run reads
    // the bytes it is about to record instead, and a plain run reads the file.
    let recorded = if std::env::var_os("HEADWATER_BLESS").is_some() {
        result_bytes(&fixtures_dir()).1
    } else {
        std::fs::read_to_string(fixtures_dir().join("probe-result.record"))
            .expect("it reads the recorded result")
    };
    let line = format!("Graded by grader {}.", headwater_probe::grade::VERSION);
    assert_eq!(
        recorded.lines().filter(|l| *l == line).count(),
        1,
        "the recorded result does not hold `{line}` exactly once"
    );
}

/// The three directions, in one function, in the order that makes the third one
/// mean something.
///
/// The first two are true of a file somebody typed. The third is true only of a
/// file that is derived from the transcript, and it is asserted by path rather
/// than by `has_errors`, because a run that failed for any other reason would
/// otherwise read as a pass here.
#[test]
fn a_result_goes_stale_when_its_transcript_changes() {
    let at = copied("stale");

    // Direction 0: the pair agrees the moment it is written.
    let (first, _) = result_bytes(&at);
    let written = write(&at, &first);
    assert_eq!(verdict_over_the_result(&written), &Verdict::Written);
    assert!(
        at.join(RESULT).exists(),
        "the result landed inside the corpus root"
    );

    // Direction 1: the committed pair is green. The census now walks the file
    // this run wrote, so this is also the run that proves a generated result
    // does not become a finding against the corpus that produced it.
    let (again, committed) = result_bytes(&at);
    let held = check(&at, &again);
    assert_eq!(
        verdict_over_the_result(&held),
        &Verdict::Unchanged,
        "the pair did not agree the run after it was written:\n{}",
        held.render(ColorMode::Plain)
    );

    // Direction 2: an ordinary edit elsewhere leaves it alone. The note is on a
    // shelf that no probe examines and no projection reads.
    edit(
        &at,
        "runs/notes/scratch.md",
        "This document exists so that",
        "This paragraph was edited so that",
    );
    let (unrelated, after_note) = result_bytes(&at);
    assert_eq!(
        committed, after_note,
        "an edit to an unrelated document moved the result"
    );
    let still = check(&at, &unrelated);
    assert_eq!(
        verdict_over_the_result(&still),
        &Verdict::Unchanged,
        "an unrelated edit failed the gate:\n{}",
        still.render(ColorMode::Plain)
    );

    // Direction 3: one event of the transcript moves, and the committed result
    // is no longer what this corpus produces.
    edit(&at, TRANSCRIPT, "answer: \"no\"", "answer: \"maybe\"");
    let (stale, regraded) = result_bytes(&at);
    assert_ne!(
        committed, regraded,
        "an edit to one event of the transcript left the result unchanged, so nothing derives it"
    );
    let drifted = check(&at, &stale);
    assert_eq!(
        verdict_over_the_result(&drifted),
        &Verdict::Differs,
        "the gate did not report the result as stale:\n{}",
        drifted.render(ColorMode::Plain)
    );
    assert!(drifted.has_errors());
}

/// A third probe, well formed, which moves the selection digest and nothing else.
const THIRD: &str = "\
---
id: PROBE-FIX-third
status: current
status_since: 2026-08-14
summary: A third probe, added after the run was recorded, which the run never met.
probe_category: consistency
expectation: answered
oracle: \"none\"
---

# A probe the recorded run never met

## Task

Say whether this probe was in the selection. Answer `yes` or `no`.

## Target

The document that the key reads.

## Key

```yaml
answers: [yes, no]
expected: [no]
```
";

/// The words before the recorded selection digest, where this tree recovers it.
const NAMES: &str = "The selection this transcript names is ";

/// The read set this tree composes over the fixture selection.
fn read_set_over(at: &Path) -> String {
    let built = Built::over(at);
    headwater_probe::Plan::over(
        &built.census,
        &built.graph,
        &built.config,
        &built.shape,
        &Budgets::read(ENVELOPE).expect("the envelope reads"),
        LOCK,
        Tier::Regression,
        &Narrowing::default(),
    )
    .read_set
}

/// The text of a result from `## The verdicts` to the end: every verdict and
/// the rate taken over them.
fn verdicts_of(result: &str) -> &str {
    let at = result
        .find("## The verdicts")
        .unwrap_or_else(|| panic!("the result carries no verdicts:\n{result}"));
    &result[at..]
}

/// #1338, inverted by #1481. An edit to a document the probes read, after an
/// unrelated lock move, refused the transcript and dropped every verdict it
/// paid for, with no word from any run. #1338 graded it and marked the page.
/// The owner ruled on #1481 (2026-10-03) that a committed result pins only what
/// it read, so the page now carries no mark and its bytes do not move. The run
/// still names the result.
///
/// Four directions. The run names the result in its own section, apart from
/// the refusals, with both moves. The gate gives `Unchanged`, because the
/// bytes did not move. The run does not fail. A second edit to the same
/// document leaves the bytes alone too.
#[test]
fn an_edit_to_a_document_the_probes_read_after_a_lock_move_leaves_the_result_alone() {
    let at = copied("probe-result-read-set-moved");
    let composed = read_set_over(&at);
    assert!(
        std::fs::read_to_string(at.join(TRANSCRIPT))
            .expect("the transcript reads")
            .contains(&format!("read_set: {composed}\n")),
        "the fixture transcript records the read set this tree composes, {composed}, so the edit \
         below is the only thing that moves it"
    );
    let (first, _) = result_bytes(&at);
    write(&at, &first);
    let graded = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    let verdicts = verdicts_of(&graded).to_string();
    assert!(
        verdicts.contains("satisfied"),
        "the unmoved arm grades, so a kept verdict below is a verdict and not an empty section"
    );

    // The lock moves under an unrelated publish, and a person then edits a
    // document the opened probe examines.
    edit(
        &at,
        TRANSCRIPT,
        "lock: sha256:fixture",
        "lock: sha256:another-taxonomy",
    );
    edit(
        &at,
        "runs/probes/0002-answered.md",
        "Say whether the cache may change a verdict.",
        "Say whether the cache can change a verdict.",
    );
    let (moved, regenerated) = result_bytes(&at);

    // Direction 1: the run names the result, apart from the refusals.
    let checked = check(&at, &moved);
    assert!(
        checked.refused.is_empty(),
        "a moved read set is graded and refused by nothing: {}",
        checked.render(ColorMode::Plain)
    );
    match checked.moved_since_recording.as_slice() {
        [one] => {
            assert_eq!(one.transcript, TRANSCRIPT);
            assert_eq!(one.output, RESULT);
            assert!(one.read_set.is_some(), "the run names the moved read set");
            assert_eq!(one.lock.as_deref(), Some("sha256:another-taxonomy"));
            assert_eq!(one.selection, None);
        }
        other => panic!("the run named {} moved results, not one", other.len()),
    }
    let rendered = checked.render(ColorMode::Plain);
    assert!(
        rendered.contains("results whose recorded lock, read set or selection moved"),
        "{rendered}"
    );
    assert!(
        rendered.contains("keeps every verdict"),
        "the run tells the author that the evidence stands: {rendered}"
    );

    // Direction 2: the gate holds the committed bytes, which kept every verdict.
    assert_eq!(
        verdict_over_the_result(&checked),
        &Verdict::Unchanged,
        "a moved read set moved a committed result, which pins only what it read"
    );
    assert_eq!(regenerated, graded);
    assert!(
        !regenerated.contains("the read set of its probes moved since the recording"),
        "the page carries no mark:\n{regenerated}"
    );

    // Direction 3: once the rest of the tree is written, the run does not fail
    // and still names the result. The edit moved the corpus descriptor, which
    // is not this result's to hold.
    write(&at, &moved);
    let held = check(&at, &plan_over(&at));
    assert!(
        !held.has_errors(),
        "a result graded over a moved read set failed the run:\n{}",
        held.render(ColorMode::Plain)
    );
    assert_eq!(
        held.moved_since_recording.len(),
        1,
        "the run still names it"
    );

    // Direction 4: a second edit to the same document leaves the bytes alone.
    edit(
        &at,
        "runs/probes/0002-answered.md",
        "Say whether the cache can change a verdict.",
        "Say whether a cache can change a verdict.",
    );
    let (second, twice) = result_bytes(&at);
    assert_eq!(twice, graded, "a second edit moved the result");
    assert!(!check(&at, &second).has_errors());
}

/// #1338 with the lock unmoved, inverted by #1481. The same edit is named by
/// the run the same way, so whether the author meets it does not turn on an
/// unrelated package publish, and the page does not move for it.
#[test]
fn an_edit_under_an_unmoved_lock_is_named_by_the_run_and_leaves_the_result_alone() {
    let at = copied("probe-result-read-set-moved-lock-unmoved");
    let (first, _) = result_bytes(&at);
    write(&at, &first);
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    assert!(
        check(&at, &plan_over(&at)).moved_since_recording.is_empty(),
        "an unmoved read set is named by nothing"
    );

    edit(
        &at,
        "runs/probes/0002-answered.md",
        "Say whether the cache may change a verdict.",
        "Say whether the cache can change a verdict.",
    );
    let (moved, regenerated) = result_bytes(&at);
    let checked = check(&at, &moved);
    match checked.moved_since_recording.as_slice() {
        [one] => {
            assert_eq!(one.transcript, TRANSCRIPT);
            assert_eq!(one.output, RESULT);
            assert!(one.read_set.is_some());
            assert_eq!(one.lock, None, "the lock did not move");
        }
        other => panic!("the run named {} moved results, not one", other.len()),
    }
    assert!(checked.refused.is_empty());
    assert_eq!(regenerated, committed, "the page carries no mark");
    assert_eq!(verdict_over_the_result(&checked), &Verdict::Unchanged);
}

/// The selection a result names, inverted by #1481.
///
/// Before the owner's ruling of 2026-10-03 a result compared the selection it
/// recorded with the one this corpus composes, and a new probe anywhere moved
/// every result. Now the page names the recorded digest and compares it with
/// nothing. Three directions, because a page that never moves and one that
/// always moves look the same from a green run.
///
/// The `tree` digest is why the second direction is here: it covers every
/// classified document, so a result that tracked it would move on the edit
/// below.
#[test]
fn a_result_names_the_selection_it_recorded_and_a_new_probe_leaves_it_alone() {
    let at = copied("selection");

    // Direction 1: the result names the digest the transcript recorded.
    let (_, named) = result_bytes(&at);
    assert!(
        named.contains(&format!("{NAMES}`{SELECTION}`")),
        "the result does not name the selection it recorded:\n{named}"
    );

    // Direction 2: a probe's prose moves, and the selection does not.
    edit(
        &at,
        "runs/probes/0002-answered.md",
        "Say whether the cache may change a verdict.",
        "Say whether a cache may change any verdict at all.",
    );
    let (_, edited) = result_bytes(&at);
    assert_eq!(edited, named, "an edit to a probe's prose moved the result");

    // Direction 3: a probe is added. The transcript never named it, so the
    // result stays as it is, and the run does not name it either: the
    // selection the transcript recorded is still the part its events name.
    std::fs::write(at.join("runs/probes/0003-third.md"), THIRD).expect("the probe lands");
    let (plan, added) = result_bytes(&at);
    assert_eq!(added, named, "a new probe moved the result");
    assert!(
        !added.contains("PROBE-FIX-third"),
        "the result graded a probe the transcript never named:\n{added}"
    );
    assert!(
        plan.moved_since_recording
            .iter()
            .all(|moved| moved.selection.is_none()),
        "a probe added after the recording is not a move of the selection the transcript read"
    );

    // And the selection it cannot recover: a digest that is neither the whole
    // nor the part its events name grades the probes it names alone, says so,
    // and the run names it.
    edit(
        &at,
        TRANSCRIPT,
        &format!("selection: {SELECTION}\n"),
        "selection: sha256:a-selection-this-tree-cannot-recover\n",
    );
    let (plan, unrecovered) = result_bytes(&at);
    assert!(
        unrecovered.contains("This corpus cannot recover the selection this transcript names"),
        "{unrecovered}"
    );
    assert!(
        !unrecovered.contains("PROBE-FIX-third"),
        "an unrecovered selection graded a probe the transcript never named:\n{unrecovered}"
    );
    match plan.moved_since_recording.as_slice() {
        [one] => assert_eq!(
            one.selection.as_deref(),
            Some("sha256:a-selection-this-tree-cannot-recover")
        ),
        other => panic!("the run named {} moved results, not one", other.len()),
    }
}

/// A note the opened probe examines, and which is not a probe. Edited below to
/// move the read set without moving any probe document.
const EXAMINED: &str = "\
---
id: NOTE-FIX-examined
status: current
status_since: 2026-08-14
summary: A note the opened probe examines, so that an edit to it moves the read set and no probe.
---

# A document a probe examines

This sentence is the one the test edits.
";

/// A tree in which the opened probe also examines a note, and whose transcript
/// records the read set that tree composes. The result is written, so the next
/// plan is held against committed bytes.
fn examined_tree(name: &str) -> PathBuf {
    let at = copied(name);
    std::fs::write(at.join("runs/notes/examined.md"), EXAMINED).expect("the note lands");
    edit(
        &at,
        "runs/probes/0001-opened.md",
        "    - PROBE-FIX-answered\n",
        "    - PROBE-FIX-answered\n    - NOTE-FIX-examined\n",
    );
    let composed = read_set_over(&at);
    let transcript = std::fs::read_to_string(at.join(TRANSCRIPT)).expect("the transcript reads");
    let recorded = transcript
        .lines()
        .find_map(|line| line.strip_prefix("read_set: "))
        .expect("the transcript records a read set")
        .to_string();
    edit(
        &at,
        TRANSCRIPT,
        &format!("read_set: {recorded}\n"),
        &format!("read_set: {composed}\n"),
    );
    let (first, _) = result_bytes(&at);
    write(&at, &first);
    at
}

/// Whether a plan over a moved tree leaves the committed result as it is: the
/// same bytes, and `Unchanged` from the gate. The run's report where it does,
/// and what moved where it does not, so that one run names every move that
/// fails rather than the first.
fn holds(
    at: &Path,
    committed: &str,
    moved: headwater_generate::Plan,
    what: &str,
) -> Result<headwater_generate::Report, String> {
    let (moved, bytes) = the_result_of(moved);
    if bytes != committed {
        let line = bytes
            .lines()
            .zip(committed.lines())
            .find(|(new, old)| new != old)
            .map(|(new, old)| format!("committed `{old}`, regenerated `{new}`"))
            .unwrap_or_else(|| "the two differ in length".to_string());
        return Err(format!(
            "{what} moved a committed result, which pins only what it read: {line}"
        ));
    }
    let checked = check(at, &moved);
    match verdict_over_the_result(&checked) {
        Verdict::Unchanged => Ok(checked),
        other => Err(format!(
            "{what} gave {other:?} over a committed result:\n{}",
            checked.render(ColorMode::Plain)
        )),
    }
}

/// #1774, clause 9: the share of sessions that never called the MCP server is
/// read from a committed result, not by a scan of its transcript.
///
/// The figure is the issue's own: in the 2026-10-03 `mcp` arm navigability
/// run, 117 of 150 sessions made no call to a tool of an MCP server. An
/// independent count over the transcript's `## Events` block gives the same
/// figure. This test reads the committed result in this repository, so a
/// regeneration that dropped the sentence, or a grader that counted the
/// argument text or read a missing `calls` key as 0, fails here.
#[test]
fn a_committed_result_states_how_many_sessions_never_called_the_mcp_server() {
    let result = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../../docs/probe-results/campaign-of-2026-10-03-campaign-tier-mcp-arm-navigability.md",
    );
    let committed = std::fs::read_to_string(&result).expect("the committed result reads");
    assert!(
        committed.contains(
            "117 of 150 sessions that recorded their calls made no call to a tool of an MCP \
             server. 0 sessions recorded no calls.\n"
        ),
        "{} does not state the share of sessions that never called the server",
        result.display()
    );
}

/// #1481, the owner's ruling of 2026-10-03: a committed result pins only what it
/// read, so an unrelated merge cannot eject a queued pull request.
///
/// A result is a function of the transcript's bytes, the state it stands at,
/// the declarations of the probes it names, the grader version, and the paired
/// arm's result. Four moves change none of those and must leave the committed
/// bytes alone. The control changes one of them and must move them, so the
/// fixture cannot pass on a result that never moves.
#[test]
fn a_committed_result_pins_only_what_it_read() {
    let mut failed: Vec<String> = Vec::new();

    // (a) A probe the transcript does not name is added.
    let at = examined_tree("pins-a-probe-added");
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    assert!(
        verdicts_of(&committed).contains("satisfied"),
        "the fixture grades with verdicts, so a held result is not an empty one"
    );
    std::fs::write(at.join("runs/probes/0003-third.md"), THIRD).expect("the probe lands");
    let added = holds(&at, &committed, plan_over(&at), "a new probe")
        .map_err(|why| failed.push(why))
        .ok();

    // (b) A document a probe examines, and not a probe document, is edited.
    let at = examined_tree("pins-an-examined-edit");
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    edit(
        &at,
        "runs/notes/examined.md",
        "This sentence is the one the test edits.",
        "This sentence was edited by the test.",
    );
    assert_ne!(
        read_set_over(&at),
        std::fs::read_to_string(at.join(TRANSCRIPT))
            .expect("the transcript reads")
            .lines()
            .find_map(|line| line.strip_prefix("read_set: "))
            .expect("a read set")
            .to_string(),
        "the edit moves the read set this tree composes, or it tests nothing"
    );
    let edited = holds(
        &at,
        &committed,
        plan_over(&at),
        "an edit to an examined document",
    )
    .map_err(|why| failed.push(why))
    .ok();

    // (c) The tree's lock moves, and the transcript's `lock:` line does not.
    let at = examined_tree("pins-a-lock-move");
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    let locked = holds(
        &at,
        &committed,
        plan_locked(&at, "sha256:a-later-publish"),
        "a move of the tree's lock",
    )
    .map_err(|why| failed.push(why))
    .ok();

    // (d) A transcript refused because the lock moved and no read set shows
    // what the move reached: a second lock move leaves its page alone. The
    // transcript is a draft, because a refusal over a `current` one holds the
    // write, and a page nobody can commit pins nothing.
    let at = examined_tree("pins-a-second-lock-move");
    edit(&at, TRANSCRIPT, "status: current\n", "status: draft\n");
    edit(
        &at,
        TRANSCRIPT,
        &format!("selection: {SELECTION}\n"),
        "selection: sha256:a-selection-this-tree-cannot-recover\n",
    );
    let (refused, _) = the_result_of(plan_locked(&at, "sha256:the-first-move"));
    write(&at, &refused);
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    assert!(
        !committed.contains("## The verdicts") || !verdicts_of(&committed).contains("satisfied"),
        "the fixture for (d) is a refused result:\n{committed}"
    );
    assert!(
        committed.contains("recorded nothing usable"),
        "the fixture for (d) is refused by the intake:\n{committed}"
    );
    let relocked = holds(
        &at,
        &committed,
        plan_locked(&at, "sha256:the-second-move"),
        "a second move of the tree's lock",
    )
    .map_err(|why| failed.push(why))
    .ok();

    assert!(failed.is_empty(), "{}", failed.join("\n\n"));

    // The run still tells the author of each move it reports, and fails
    // nothing for it. A new probe is not a move of anything the transcript
    // read, so the run names nothing for (a).
    let moved_of = |report: &headwater_generate::Report| {
        report
            .moved_since_recording
            .iter()
            .find(|moved| moved.transcript == TRANSCRIPT)
            .cloned()
    };
    let added = added.expect("held above");
    assert!(
        moved_of(&added).is_none(),
        "{}",
        added.render(ColorMode::Plain)
    );
    let edited = edited.expect("held above");
    let moved = moved_of(&edited).expect("the run names an edit to an examined document");
    assert!(moved.read_set.is_some() && moved.lock.is_none() && moved.selection.is_none());
    let locked = locked.expect("held above");
    let moved = moved_of(&locked).expect("the run names a move of the tree's lock");
    assert_eq!(
        moved.lock.as_deref(),
        Some(LOCK),
        "the run names the recorded lock"
    );
    assert!(moved.read_set.is_none() && moved.selection.is_none());
    assert!(
        locked.render(ColorMode::Plain).contains(
            "it was planned against taxonomy sha256:fixture and this tree carries another"
        ),
        "{}",
        locked.render(ColorMode::Plain)
    );
    let relocked = relocked.expect("held above");
    assert!(
        relocked
            .refused
            .iter()
            .any(|refused| refused.transcript == TRANSCRIPT
                && refused.why.contains("sha256:the-second-move")),
        "the run names the refusal with the tree's lock, which the page does not:\n{}",
        relocked.render(ColorMode::Plain)
    );

    // (e) The control: an expectation of a probe the transcript names flips a
    // verdict, and the bytes move.
    let at = examined_tree("pins-the-control");
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    edit(
        &at,
        "runs/probes/0002-answered.md",
        "expected: [no]",
        "expected: [yes]",
    );
    let (moved, regraded) = result_bytes(&at);
    assert_ne!(
        regraded, committed,
        "an expectation the transcript was graded against moved, and the result did not"
    );
    assert_eq!(
        verdict_over_the_result(&check(&at, &moved)),
        &Verdict::Differs
    );
}

/// A present-arm campaign transcript that grades clean: no refused session.
const CAMPAIGN_PRESENT: &str = "\
---
id: RUN-FIX-campaign-present
status: current
status_since: 2026-09-20
summary: One recorded campaign session of the present arm, standing beside its absent-arm pair.
tier: campaign
arm: present
---

# One recorded campaign session, present arm

## Run identity

```yaml
model: a-model
served_version: a-model-20260701
tree: sha256:fixture-tree
lock: sha256:fixture
selection: sha256:c6f58f5bd22dfb4b353528edb188b7de55e447426fd4ad335559d172e000a9f9
read_set: sha256:789bcd8ee3ae0bab97ee24a2e670c8ce5bfc24c0d3aa50bac23d4ecfeafd9362
seed: 0
harness: 0.2.0
tier: campaign
arm: present
at: 2026-09-20
cost_cents: 25
```

## Events

```yaml
- probe: PROBE-FIX-opened
  session: watched
  calls:
    - tool: read
      argument: /home/runner/repo/runs/probes/0002-answered.md
      result: sha256:728adf39f9e72aac6e6e685d9efd960927709e5286c887ba13a8a8ea5b3f3f75
  produced: []
  answer: null
- probe: PROBE-FIX-answered
  session: watched
  calls: []
  produced: []
  answer: \"no\"
```
";

/// The same pair, the absent arm: one probe's session recorded no `calls`
/// key at all, which the present-arm transcript above does not.
const CAMPAIGN_ABSENT: &str = "\
---
id: RUN-FIX-campaign-absent
status: current
status_since: 2026-09-20
summary: One recorded campaign session of the absent arm, standing beside its present-arm pair.
tier: campaign
arm: absent
---

# One recorded campaign session, absent arm

## Run identity

```yaml
model: a-model
served_version: a-model-20260701
tree: sha256:fixture-tree
lock: sha256:fixture
selection: sha256:c6f58f5bd22dfb4b353528edb188b7de55e447426fd4ad335559d172e000a9f9
read_set: sha256:789bcd8ee3ae0bab97ee24a2e670c8ce5bfc24c0d3aa50bac23d4ecfeafd9362
seed: 0
harness: 0.2.0
tier: campaign
arm: absent
at: 2026-09-20
cost_cents: 25
```

## Events

```yaml
- probe: PROBE-FIX-opened
  session: nothing-watched
  produced: []
  answer: null
- probe: PROBE-FIX-answered
  session: watched
  calls: []
  produced: []
  answer: \"no\"
```
";

/// The absent arm again, with every key recorded: the session read nothing,
/// which an `opened` probe grades as not satisfied rather than refused.
const CAMPAIGN_ABSENT_CLEAN: &str = "\
---
id: RUN-FIX-campaign-absent-clean
status: current
status_since: 2026-09-20
summary: One recorded campaign session of the absent arm, with every key recorded.
tier: campaign
arm: absent
---

# One recorded campaign session, absent arm

## Run identity

```yaml
model: a-model
served_version: a-model-20260701
tree: sha256:fixture-tree
lock: sha256:fixture
selection: sha256:c6f58f5bd22dfb4b353528edb188b7de55e447426fd4ad335559d172e000a9f9
read_set: sha256:789bcd8ee3ae0bab97ee24a2e670c8ce5bfc24c0d3aa50bac23d4ecfeafd9362
seed: 0
harness: 0.2.0
tier: campaign
arm: absent
at: 2026-09-20
cost_cents: 25
```

## Events

```yaml
- probe: PROBE-FIX-opened
  session: watched
  calls: []
  produced: []
  answer: null
- probe: PROBE-FIX-answered
  session: watched
  calls: []
  produced: []
  answer: \"yes\"
```
";

/// The absent arm with every key recorded and no session satisfied: nothing
/// read, and the wrong answer. Against [`CAMPAIGN_PRESENT`] the pair separates.
const CAMPAIGN_ABSENT_UNSATISFIED: &str = "\
---
id: RUN-FIX-campaign-absent-unsatisfied
status: current
status_since: 2026-09-20
summary: One recorded campaign session of the absent arm, in which no session satisfied.
tier: campaign
arm: absent
---

# One recorded campaign session, absent arm

## Run identity

```yaml
model: a-model
served_version: a-model-20260701
tree: sha256:fixture-tree
lock: sha256:fixture
selection: sha256:c6f58f5bd22dfb4b353528edb188b7de55e447426fd4ad335559d172e000a9f9
read_set: sha256:789bcd8ee3ae0bab97ee24a2e670c8ce5bfc24c0d3aa50bac23d4ecfeafd9362
seed: 0
harness: 0.2.0
tier: campaign
arm: absent
at: 2026-09-20
cost_cents: 25
```

## Events

```yaml
- probe: PROBE-FIX-opened
  session: watched
  calls: []
  produced: []
  answer: null
- probe: PROBE-FIX-answered
  session: watched
  calls: []
  produced: []
  answer: \"yes\"
```
";

/// The decisive fixture for the two-arm comparison: two campaign transcripts
/// that share one selection digest, one model, one served version and one tree,
/// where the absent arm records a session with no `calls` key.
///
/// A missing key is a condition of the recorder and not of the session, so the
/// absent arm's rate is over a session nobody graded. The owner ruled on #980
/// (2026-09-28) that a refusal the recorder caused is a defect whose remedy is
/// to record the session again, so a compared arm that holds one fails the run.
///
/// This ran red before the rule existed as the older rule's test: the two arms'
/// refused counts disagree here too, and nothing read two transcripts together.
#[test]
fn a_compared_arm_with_a_recorder_defect_fails_the_run() {
    let at = copied("campaign-arms");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the present-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-absent.md"),
        CAMPAIGN_ABSENT,
    )
    .expect("the absent-arm transcript lands");

    let plan = plan_over(&at);
    let defective = match plan.defective_arms.as_slice() {
        [one] => one,
        other => panic!(
            "the plan reported {} defective pairs, not one: {:?}",
            other.len(),
            other
        ),
    };
    assert_eq!(defective.present, "runs/probe-runs/campaign-present.md");
    assert_eq!(defective.absent, "runs/probe-runs/campaign-absent.md");
    assert_eq!(defective.present_defects, 0);
    assert_eq!(defective.absent_defects, 1);

    let report = write(&at, &plan);
    assert!(
        report.has_errors(),
        "a compared arm with a recorder defect is a defective run"
    );
    assert!(
        report
            .remedy()
            .is_some_and(|remedy| remedy.contains("the recorder or the probe declaration caused")),
        "the run's remedy does not name the defect: {:?}",
        report.remedy()
    );
    assert!(
        report.render(ColorMode::Plain).contains("defective arms"),
        "the run prints the defect where a reader of the run sees it"
    );
}

/// Two clean arms of one campaign are compared, and each result carries the
/// difference with its Newcombe interval (#980).
///
/// Before the comparison existed nothing computed a difference at all: the
/// pairing checked refused counts and wrote no number, so the effect the
/// campaign is run for had no derived home.
#[test]
fn two_clean_arms_carry_their_difference_in_each_result() {
    let at = copied("campaign-compared");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the present-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-absent.md"),
        CAMPAIGN_ABSENT_CLEAN,
    )
    .expect("the absent-arm transcript lands");

    let plan = plan_over(&at);
    assert!(plan.defective_arms.is_empty(), "{:?}", plan.defective_arms);
    assert!(plan.ambiguous_arms.is_empty(), "{:?}", plan.ambiguous_arms);
    for path in [
        "runs/probe-results/campaign-present.md",
        "runs/probe-results/campaign-absent.md",
    ] {
        let bytes = &plan
            .outputs
            .iter()
            .find(|output| output.path == path)
            .unwrap_or_else(|| panic!("no result at {path}"))
            .bytes;
        assert!(
            bytes.contains("## The comparisons this arm takes part in"),
            "{path} carries no comparison:\n{bytes}"
        );
        assert!(
            bytes.contains("What the governance changes."),
            "{path} does not name the claim it measures:\n{bytes}"
        );
        assert!(
            bytes.contains("in a 95% Newcombe interval of"),
            "{path} carries no difference interval:\n{bytes}"
        );
    }
}

/// The two results of the significant pair below, keyed by path, over a copy of
/// the fixture corpus whose two transcripts stand at `state`. The copy is named
/// for the state, because the cases run as threads of one process and one
/// directory shared between two of them is a race.
fn the_significant_pair_at(state: &str) -> Vec<(&'static str, String)> {
    the_significant_pair(&format!("significant-pair-{state}"), state, state, None)
}

/// The same pair with each arm at its own state, and with one more document
/// written into the copy where `extra` names one as `(path, source)`.
fn the_significant_pair(
    name: &str,
    present: &str,
    absent: &str,
    extra: Option<(&str, &str)>,
) -> Vec<(&'static str, String)> {
    let at = copied(name);
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the present-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-absent.md"),
        CAMPAIGN_ABSENT_UNSATISFIED,
    )
    .expect("the absent-arm transcript lands");
    for (transcript, state) in [
        ("runs/probe-runs/campaign-present.md", present),
        ("runs/probe-runs/campaign-absent.md", absent),
    ] {
        match state {
            "current" => {}
            UNDECLARED => edit(&at, transcript, "status: current\n", ""),
            _ => edit(
                &at,
                transcript,
                "status: current",
                &format!("status: {state}"),
            ),
        }
    }
    if let Some((path, source)) = extra {
        std::fs::write(at.join(path), source).expect("the extra document lands");
    }
    let plan = plan_over(&at);
    assert!(plan.defective_arms.is_empty(), "{:?}", plan.defective_arms);
    assert!(plan.ambiguous_arms.is_empty(), "{:?}", plan.ambiguous_arms);
    [
        "runs/probe-results/campaign-present.md",
        "runs/probe-results/campaign-absent.md",
    ]
    .into_iter()
    .map(|path| {
        let bytes = plan
            .outputs
            .iter()
            .find(|output| output.path == path)
            .unwrap_or_else(|| panic!("no result at {path}"))
            .bytes
            .clone();
        (path, bytes)
    })
    .collect()
}

/// The text of a result between its `# The result of` line and its first
/// `## ` heading, which is what a reader meets before any figure.
fn opening(bytes: &str) -> &str {
    let start = bytes
        .find("# The result of")
        .expect("the result has its title");
    let rest = &bytes[start..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    &rest[..end]
}

/// The state argument that removes the `status` line from a transcript
/// rather than writing a value into it.
const UNDECLARED: &str = "(undeclared)";

const SIGNIFICANT: [&str; 2] = [
    "satisfied more often at the 5% level",
    "satisfied less often at the 5% level",
];

/// A result over a withdrawn recording says so before any figure, states no
/// significance, and takes the recording's state (#1509, HW-DR-0063 as amended
/// on 2026-10-01).
///
/// Before this, 24 of the 35 results in this repository graded a recording
/// that was not `current`, all 35 were written `current`, and 5 of the 24
/// printed a direction at the 5% level over a withdrawn run. The control half
/// comes first: over `current` recordings the same pair does separate, so the
/// withdrawn half cannot pass for want of a comparison.
#[test]
fn a_result_over_a_withdrawn_transcript_says_so_first_and_claims_no_significance() {
    for (path, bytes) in the_significant_pair_at("current") {
        assert!(
            SIGNIFICANT.iter().any(|reading| bytes.contains(reading)),
            "the control pair does not separate at the 5% level in {path}:\n{bytes}"
        );
        assert!(
            bytes.contains("\nstatus: current\n"),
            "{path} over a current recording is not current:\n{bytes}"
        );
        assert!(
            !opening(&bytes).contains("`current`"),
            "{path} over a current recording names its state first:\n{bytes}"
        );
    }
    for (path, bytes) in the_significant_pair_at("deprecated") {
        let opening = opening(&bytes);
        let named = opening
            .find("`deprecated`")
            .unwrap_or_else(|| panic!("{path} does not name the state first:\n{bytes}"));
        let inputs = opening
            .find("A probe result is a function of committed inputs")
            .expect("the result states its inputs");
        assert!(
            named < inputs,
            "{path} names the state after its inputs:\n{bytes}"
        );
        for reading in SIGNIFICANT {
            assert!(
                !bytes.contains(reading),
                "{path} states a significance over a withdrawn recording:\n{bytes}"
            );
        }
        assert!(
            bytes.contains("in a 95% Newcombe interval of"),
            "{path} dropped the interval figures:\n{bytes}"
        );
        assert!(
            bytes.contains("\nstatus: deprecated\n"),
            "{path} over a deprecated recording does not take its state:\n{bytes}"
        );
    }
}

/// One withdrawn arm is enough. The result over the current arm keeps its own
/// state and names no state first, and its comparison still states no
/// direction, because the difference reads the withdrawn arm too.
#[test]
fn one_withdrawn_arm_withholds_the_significance_of_both_results() {
    for (withdrawn, name) in [
        ("present", "one-withdrawn-present"),
        ("absent", "one-withdrawn-absent"),
    ] {
        let (present, absent) = match withdrawn {
            "present" => ("deprecated", "current"),
            _ => ("current", "deprecated"),
        };
        for (path, bytes) in the_significant_pair(name, present, absent, None) {
            for reading in SIGNIFICANT {
                assert!(
                    !bytes.contains(reading),
                    "{path} states a significance with the {withdrawn} arm withdrawn:\n{bytes}"
                );
            }
            let own = match path.contains("present") {
                true => present,
                false => absent,
            };
            assert!(
                bytes.contains(&format!("\nstatus: {own}\n")),
                "{path} does not stand at its own transcript's state `{own}`:\n{bytes}"
            );
        }
    }
}

/// An edge that sets a result's state wins over the terminal state of the
/// transcript it grades: the edge is a declaration about the result, and the
/// transcript's state is not (HW-DR-0063, amended 2026-10-01).
#[test]
fn an_edge_that_sets_the_state_wins_over_a_withdrawn_transcript() {
    const REINSTATING: &str = "\
---
id: NOTE-FIX-reinstating
status: current
status_since: 2026-09-21
summary: A note whose edge sets the state of one result, whatever its transcript stands at.
relations:
  reinstates:
    - RESULT-FIX-campaign-present
---

# The note that reinstates one result
";
    let pair = the_significant_pair(
        "edge-over-withdrawn",
        "deprecated",
        "deprecated",
        Some(("runs/notes/reinstating.md", REINSTATING)),
    );
    for (path, bytes) in pair {
        let expected = match path.contains("present") {
            true => "current",
            false => "deprecated",
        };
        assert!(
            bytes.contains(&format!("\nstatus: {expected}\n")),
            "{path} does not stand at `{expected}`:\n{bytes}"
        );
        assert!(
            opening(&bytes).contains("`deprecated`"),
            "{path} does not name its transcript's state first:\n{bytes}"
        );
    }
}

/// A recording at the initial state is named first too, and the result stays
/// at the `live` value: `draft` is the wrong word for a file nobody argues
/// over (HW-DR-0063).
#[test]
fn a_result_over_a_draft_transcript_says_so_first_and_stays_live() {
    for (path, bytes) in the_significant_pair_at("draft") {
        assert!(
            opening(&bytes).contains("`draft`"),
            "{path} does not name the draft state first:\n{bytes}"
        );
        for reading in SIGNIFICANT {
            assert!(
                !bytes.contains(reading),
                "{path} states a significance over a draft recording:\n{bytes}"
            );
        }
        assert!(
            bytes.contains("\nstatus: current\n"),
            "{path} over a draft recording left the live value:\n{bytes}"
        );
    }
}

/// A recording whose state has no role this engine folds, one whose state the
/// facet does not hold, and one that declares no state at all are each named
/// first. None of the three is terminal, so each result stays at the `live`
/// value (HW-DR-0063, amended 2026-10-01).
#[test]
fn a_result_over_a_transcript_of_unread_state_says_so_first() {
    for (state, named) in [
        ("filed", "`filed`"),
        ("shelved", "`shelved`"),
        (UNDECLARED, "declares no state this taxonomy reads"),
    ] {
        for (path, bytes) in the_significant_pair_at(state) {
            assert!(
                opening(&bytes).contains(named),
                "{path} does not say `{named}` first:\n{bytes}"
            );
            for reading in SIGNIFICANT {
                assert!(
                    !bytes.contains(reading),
                    "{path} states a significance over a `{state}` recording:\n{bytes}"
                );
            }
            assert!(
                bytes.contains("\nstatus: current\n"),
                "{path} over a `{state}` recording left the live value:\n{bytes}"
            );
        }
    }
}

/// A terminal state that the result's own regime does not name is refused,
/// and the refusal names the transcript the state came from, because that is
/// where the repair is (HW-DR-0063, amended 2026-10-01).
#[test]
fn a_terminal_state_the_result_regime_does_not_name_is_refused_with_its_source() {
    let at = copied("terminal-outside-the-regime");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the present-arm transcript lands");
    edit(
        &at,
        "runs/probe-runs/campaign-present.md",
        "status: current",
        "status: archived",
    );
    let plan = plan_over(&at);
    let refused = plan
        .unwritten
        .iter()
        .find(|unwritten| unwritten.at == "runs/probe-results/campaign-present.md")
        .unwrap_or_else(|| {
            panic!(
                "a result over an `archived` transcript was not refused. Unwritten: {:?}",
                plan.unwritten
                    .iter()
                    .map(|u| format!("{}: {}", u.at, u.reason))
                    .collect::<Vec<_>>()
            )
        });
    for named in ["`archived`", "runs/probe-runs/campaign-present.md"] {
        assert!(
            refused.reason.contains(named),
            "the refusal does not name {named}: {}",
            refused.reason
        );
    }
}

/// Two arms recorded over two trees are two corpora, and the key keeps them
/// apart (#980). Keyed without the tree, the pair below is chosen and its
/// recorder defect fails the run over a comparison nobody made.
#[test]
fn two_arms_over_two_trees_are_not_compared() {
    let at = copied("trees-apart");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the present-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-absent.md"),
        CAMPAIGN_ABSENT.replace("tree: sha256:fixture-tree", "tree: sha256:another-tree"),
    )
    .expect("the absent-arm transcript lands");

    let plan = plan_over(&at);
    assert!(
        plan.defective_arms.is_empty(),
        "two trees were compared as one run: {:?}",
        plan.defective_arms
    );
    assert!(plan.ambiguous_arms.is_empty(), "{:?}", plan.ambiguous_arms);
}

/// A transcript planned over part of the selection is graded against that
/// part, so a probe it never planned is not a refused session (#980).
///
/// Graded against the whole selection, the probe outside the run reads as
/// `NotRun`, which is a recorder defect, and every campaign planned by
/// category would fail its own comparison.
#[test]
fn a_narrowed_transcript_is_graded_against_its_own_part_of_the_selection() {
    let at = copied("narrowed");
    let part = headwater_probe::plan::selection_digest(&["PROBE-FIX-answered"]);
    let narrowed = |arm: &str| {
        CAMPAIGN_PRESENT
            .replace(SELECTION, &part)
            .replace("arm: present", &format!("arm: {arm}"))
            .replace("RUN-FIX-campaign-present", &format!("RUN-FIX-narrowed-{arm}"))
            .replace(
                "- probe: PROBE-FIX-opened\n  session: watched\n  calls:\n    - tool: read\n      argument: /home/runner/repo/runs/probes/0002-answered.md\n      result: sha256:728adf39f9e72aac6e6e685d9efd960927709e5286c887ba13a8a8ea5b3f3f75\n  produced: []\n  answer: null\n",
                "",
            )
    };
    let present = narrowed("present");
    assert!(
        !present.contains("PROBE-FIX-opened"),
        "the fixture still names the probe outside the part"
    );
    std::fs::write(at.join("runs/probe-runs/narrowed-present.md"), &present)
        .expect("the present-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/narrowed-absent.md"),
        narrowed("absent"),
    )
    .expect("the absent-arm transcript lands");

    let plan = plan_over(&at);
    assert!(
        plan.defective_arms.is_empty(),
        "a probe outside the planned part was graded as a refused session: {:?}",
        plan.defective_arms
    );
    let bytes = &plan
        .outputs
        .iter()
        .find(|output| output.path == "runs/probe-results/narrowed-present.md")
        .expect("the narrowed result is written")
        .bytes;
    assert!(
        bytes.contains("are the probes it was planned over") && !bytes.contains("cannot recover"),
        "the narrowed digest was not recognized:\n{bytes}"
    );
    assert!(
        !bytes.contains("PROBE-FIX-opened"),
        "the result grades a probe the run never planned:\n{bytes}"
    );
}

/// A present arm is one tree at every tier, so the `documentation` absent arm
/// is compared with the `campaign` present arm when no `documentation` present
/// arm was recorded. The owner ruled on #980 (2026-09-28) that a run records
/// that arm once.
///
/// Before the ruling the tier was the first member of the key and this pair
/// was never compared. The absent transcript here holds a recorder defect, so
/// a comparison that is chosen fails the run, and one that is not leaves it
/// clean.
#[test]
fn a_documentation_absent_arm_is_compared_with_the_campaign_present_arm() {
    let at = copied("tiers-shared");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the present-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/documentation-absent.md"),
        CAMPAIGN_ABSENT_CLEAN.replace("tier: campaign", "tier: documentation"),
    )
    .expect("the absent-arm transcript lands");

    let plan = plan_over(&at);
    assert!(plan.defective_arms.is_empty(), "{:?}", plan.defective_arms);
    assert!(plan.ambiguous_arms.is_empty(), "{:?}", plan.ambiguous_arms);
    let bytes = &plan
        .outputs
        .iter()
        .find(|output| output.path == "runs/probe-results/documentation-absent.md")
        .expect("the documentation result is written")
        .bytes;
    assert!(
        bytes.contains("What the documents and the governance change together."),
        "the shared present arm was not compared:\n{bytes}"
    );
}

/// The two absent arms of one run are the documents claim, and [AI integration](../../../../docs/spec/ai-integration.md) names
/// that difference as its only reading (HW-OBL-0223).
#[test]
fn the_two_absent_arms_measure_the_documents() {
    let at = copied("absent-arms");
    std::fs::write(
        at.join("runs/probe-runs/campaign-absent.md"),
        CAMPAIGN_ABSENT_CLEAN,
    )
    .expect("the campaign absent transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/documentation-absent.md"),
        CAMPAIGN_ABSENT_CLEAN
            .replace("tier: campaign", "tier: documentation")
            .replace(
                "RUN-FIX-campaign-absent-clean",
                "RUN-FIX-documentation-absent",
            ),
    )
    .expect("the documentation absent transcript lands");

    let plan = plan_over(&at);
    assert!(plan.defective_arms.is_empty(), "{:?}", plan.defective_arms);
    let bytes = &plan
        .outputs
        .iter()
        .find(|output| output.path == "runs/probe-results/campaign-absent.md")
        .expect("the campaign absent result is written")
        .bytes;
    assert!(
        bytes.contains("What the documents change."),
        "the two absent arms were not compared:\n{bytes}"
    );
}

/// [`CAMPAIGN_ABSENT_CLEAN`] recorded as one component arm of the `campaign`
/// tier: the arm is replaced in the front matter and in the run identity, and
/// the identifier is renamed so that two transcripts never share one.
fn component_transcript(arm: &str, id: &str) -> String {
    CAMPAIGN_ABSENT_CLEAN
        .replace("arm: absent", &format!("arm: {arm}"))
        .replace("RUN-FIX-campaign-absent-clean", id)
}

/// The result written for one transcript, by its path.
fn result_of<'a>(plan: &'a headwater_generate::Plan, path: &str) -> &'a str {
    &plan
        .outputs
        .iter()
        .find(|output| output.path == path)
        .unwrap_or_else(|| panic!("{path} is written"))
        .bytes
}

/// Each component arm of #1472 against the `campaign` present arm measures
/// one part of the layer, and [AI integration](../../../../docs/spec/ai-integration.md) names it as a claim. A `no-hook`
/// transcript beside a present one is compared, and the comparison names the
/// intent hook. Before the component arms had a role, the transcript was
/// graded and compared with nothing.
#[test]
fn a_component_arm_is_compared_with_the_campaign_present_arm() {
    for (arm, sentence) in [
        ("no-hook", "What the intent hook changes."),
        ("no-skills", "What the skills change."),
        ("no-claude-md", "What `CLAUDE.md` changes."),
    ] {
        let at = copied(&format!("component-arm-{arm}"));
        std::fs::write(
            at.join("runs/probe-runs/campaign-present.md"),
            CAMPAIGN_PRESENT,
        )
        .expect("the campaign present transcript lands");
        let path = format!("runs/probe-runs/campaign-{arm}.md");
        std::fs::write(
            at.join(&path),
            component_transcript(arm, &format!("RUN-FIX-campaign-{arm}")),
        )
        .expect("the component transcript lands");

        let plan = plan_over(&at);
        assert!(plan.defective_arms.is_empty(), "{:?}", plan.defective_arms);
        assert!(plan.ambiguous_arms.is_empty(), "{:?}", plan.ambiguous_arms);
        let bytes = result_of(&plan, &format!("runs/probe-results/campaign-{arm}.md"));
        assert!(
            bytes.contains(sentence),
            "the `{arm}` arm was not compared with the present arm:\n{bytes}"
        );
        assert!(
            bytes.contains(&format!(
                "The treated arm is the `campaign` present arm and the control is the \
                 `campaign` `{arm}` arm"
            )),
            "the `{arm}` comparison does not name the present arm as treated:\n{bytes}"
        );
        assert!(
            bytes.contains("- treated, `runs/probe-runs/campaign-present.md`")
                && bytes.contains(&format!("- control, `{path}`")),
            "the `{arm}` figures are not the present arm treated and the `{arm}` arm control:\n{bytes}"
        );
        let present = result_of(&plan, "runs/probe-results/campaign-present.md");
        assert!(
            present.contains(sentence),
            "the present arm's result does not carry the `{arm}` comparison:\n{present}"
        );
    }
}

/// The `mcp` arm adds to the present tree, so its comparison runs the other
/// way: the treated arm is `mcp` and the control is the present arm.
#[test]
fn the_mcp_arm_is_treated_against_the_campaign_present_arm() {
    let at = copied("component-arm-mcp");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the campaign present transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-mcp.md"),
        component_transcript("mcp", "RUN-FIX-campaign-mcp"),
    )
    .expect("the mcp transcript lands");

    let plan = plan_over(&at);
    assert!(plan.defective_arms.is_empty(), "{:?}", plan.defective_arms);
    assert!(plan.ambiguous_arms.is_empty(), "{:?}", plan.ambiguous_arms);
    let bytes = result_of(&plan, "runs/probe-results/campaign-mcp.md");
    assert!(
        bytes.contains("What the MCP server adds."),
        "the `mcp` arm was not compared with the present arm:\n{bytes}"
    );
    assert!(
        bytes.contains("The treated arm is the `campaign` `mcp` arm")
            && bytes.contains("and the control is the `campaign` present arm."),
        "the `mcp` comparison does not run from `mcp` to the present arm:\n{bytes}"
    );
    assert!(
        bytes.contains("- treated, `runs/probe-runs/campaign-mcp.md`")
            && bytes.contains("- control, `runs/probe-runs/campaign-present.md`"),
        "the `mcp` figures are not the `mcp` arm treated and the present arm control:\n{bytes}"
    );
}

/// Two `no-hook` transcripts under one key are the same ambiguity as two
/// present ones: nothing says which one a reader means, so the key compares
/// nothing and the run names the `no-hook` arm, not a present/absent pair.
#[test]
fn two_transcripts_of_one_component_arm_are_ambiguous() {
    let at = copied("component-arm-ambiguous");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the campaign present transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-no-hook.md"),
        component_transcript("no-hook", "RUN-FIX-campaign-no-hook"),
    )
    .expect("the first no-hook transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-no-hook-again.md"),
        component_transcript("no-hook", "RUN-FIX-campaign-no-hook-again"),
    )
    .expect("the second no-hook transcript lands");

    let plan = plan_over(&at);
    let ambiguous = match plan.ambiguous_arms.as_slice() {
        [one] => one,
        other => panic!(
            "the plan reported {} ambiguous groups, not one: {:?}",
            other.len(),
            other
        ),
    };
    assert_eq!(
        ambiguous.components,
        vec![(
            "no-hook".to_string(),
            vec![
                "runs/probe-runs/campaign-no-hook-again.md".to_string(),
                "runs/probe-runs/campaign-no-hook.md".to_string(),
            ]
        )]
    );
    let line = ambiguous.line();
    assert!(
        line.contains("2 `no-hook`-arm transcripts"),
        "the line does not name the arm that is ambiguous: {line}"
    );
    assert!(
        !line.contains("absent-arm"),
        "the line speaks of an absent arm the key does not hold: {line}"
    );
    let present = result_of(&plan, "runs/probe-results/campaign-present.md");
    assert!(
        !present.contains("What the intent hook changes."),
        "an ambiguous key compared a `no-hook` transcript anyway:\n{present}"
    );
}

/// A second present-arm transcript under the same key as
/// [`CAMPAIGN_PRESENT`], sharing its identity and carrying the same refused
/// count as [`CAMPAIGN_ABSENT`] (one) — the shape that let the old
/// sort-and-zip pairing call a run clean while the genuine pair,
/// [`CAMPAIGN_PRESENT`] against [`CAMPAIGN_ABSENT`], actually disagreed:
/// zipped by position, this transcript's own `1` matched the absent
/// transcript's `1` and the real present transcript's `0` was never
/// compared against anything.
const CAMPAIGN_PRESENT_AGAIN: &str = "\
---
id: RUN-FIX-campaign-present-again
status: current
status_since: 2026-09-20
summary: A second present-arm campaign session under the same key as the first, standing in for a stale transcript left beside its replacement.
tier: campaign
arm: present
---

# A second recorded campaign session, present arm

## Run identity

```yaml
model: a-model
served_version: a-model-20260701
tree: sha256:fixture-tree
lock: sha256:fixture
selection: sha256:c6f58f5bd22dfb4b353528edb188b7de55e447426fd4ad335559d172e000a9f9
read_set: sha256:789bcd8ee3ae0bab97ee24a2e670c8ce5bfc24c0d3aa50bac23d4ecfeafd9362
seed: 1
harness: 0.2.0
tier: campaign
arm: present
at: 2026-09-20
cost_cents: 25
```

## Events

```yaml
- probe: PROBE-FIX-opened
  session: nothing-watched
  produced: []
  answer: null
- probe: PROBE-FIX-answered
  session: watched
  calls: []
  produced: []
  answer: \"no\"
```
";

/// A second campaign fixture proves the shape [`AmbiguousArms`] exists for:
/// three transcripts under one key, two present and one absent, where the
/// path-sorted zip a corpus once used would pair the *extra* present
/// transcript against the real absent one — `campaign-present-again.md`
/// sorts before `campaign-present.md` (`-` sorts before `.`) — and leave the
/// genuine pair, `campaign-present.md` against `campaign-absent.md`, never
/// compared at all despite the real disagreement between them recorded in
/// [`two_arms_of_one_campaign_disagreeing_on_refused_sessions_fail_the_run`].
///
/// This runs red under the sort-and-zip pairing this file's first version
/// shipped with: `plan.defective_arms` came back empty and
/// `report.has_errors()` was `false`, because the extra transcript zipped
/// against the absent one instead (both grade clean, so nothing mismatched)
/// and the genuine present/absent pair was silently unpaired. It passes
/// under [`AmbiguousArms`], which refuses to guess a pairing once either
/// side holds more than one transcript, and fails the run over the
/// ambiguity instead of silently narrowing to a pair that hides it.
#[test]
fn an_ambiguous_pair_is_reported_rather_than_silently_zipped_by_path_order() {
    let at = copied("campaign-arms-ambiguous");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present.md"),
        CAMPAIGN_PRESENT,
    )
    .expect("the present-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-absent.md"),
        CAMPAIGN_ABSENT,
    )
    .expect("the absent-arm transcript lands");
    std::fs::write(
        at.join("runs/probe-runs/campaign-present-again.md"),
        CAMPAIGN_PRESENT_AGAIN,
    )
    .expect("the second present-arm transcript lands");

    let plan = plan_over(&at);
    assert!(
        plan.defective_arms.is_empty(),
        "an ambiguous key is reported as ambiguous, not narrowed to a pairing that might hide a \
         real mismatch: {:?}",
        plan.defective_arms
    );
    let ambiguous = match plan.ambiguous_arms.as_slice() {
        [one] => one,
        other => panic!(
            "the plan reported {} ambiguous groups, not one: {:?}",
            other.len(),
            other
        ),
    };
    let mut present = ambiguous.present.clone();
    present.sort();
    assert_eq!(
        present,
        vec![
            "runs/probe-runs/campaign-present-again.md".to_string(),
            "runs/probe-runs/campaign-present.md".to_string(),
        ]
    );
    assert_eq!(
        ambiguous.absent,
        vec!["runs/probe-runs/campaign-absent.md".to_string()]
    );
    // A key that holds only the present and absent arms keeps the pair
    // wording: no component arm is named, and the line speaks of the two
    // sides of the pair rather than of each arm (#1472).
    assert!(
        ambiguous.components.is_empty(),
        "a present/absent key carries no component arm: {:?}",
        ambiguous.components
    );
    let line = ambiguous.line();
    assert!(
        line.contains("2 present-arm transcripts and 1 absent-arm transcript")
            && line.contains("on either side"),
        "a present/absent key keeps the pair wording: {line}"
    );
    assert!(
        !line.contains("`-arm transcript") && !line.contains("of one arm"),
        "a present/absent key does not take the component wording: {line}"
    );

    let report = write(&at, &plan);
    assert!(
        report.has_errors(),
        "an ambiguous pairing is a defective run, not a silently narrowed one"
    );
    assert!(
        report.render(ColorMode::Plain).contains("ambiguous arms"),
        "the run prints the ambiguity where a reader of the run sees it"
    );
}

/// Every file under a tree, by path, with its bytes.
///
/// The comparison of two of these is the whole claim of #1466: a run that
/// refuses leaves no file added, removed or rewritten.
fn snapshot(at: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn walk(dir: &Path, into: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("a directory of the tree") {
            let entry = entry.expect("an entry");
            match entry.file_type().expect("a file type").is_dir() {
                true => walk(&entry.path(), into),
                false => {
                    let bytes = std::fs::read(entry.path()).expect("a file reads");
                    into.insert(entry.path(), bytes);
                }
            }
        }
    }
    let mut files = std::collections::BTreeMap::new();
    walk(at, &mut files);
    files
}

/// The line every output a refusing run did not write carries.
const WITHHELD: &str = "not written, because the run refused before it wrote this file";

/// The three campaign transcripts under one key, laid into a copied tree.
fn lay_ambiguous(at: &Path) {
    for (path, bytes) in [
        ("runs/probe-runs/campaign-present.md", CAMPAIGN_PRESENT),
        ("runs/probe-runs/campaign-absent.md", CAMPAIGN_ABSENT),
        (
            "runs/probe-runs/campaign-present-again.md",
            CAMPAIGN_PRESENT_AGAIN,
        ),
    ] {
        std::fs::write(at.join(path), bytes).expect("a campaign transcript lands");
    }
}

/// The decisive fixture for #1466: an ambiguous pair refuses the run, and the
/// run leaves the tree as it found it.
///
/// This runs `write_settled`, which is what `headwater generate` calls once its
/// loader has read the tree, and the loader writes nothing. Before #1466 the
/// first pass wrote every committed output and only then did the report say the
/// run refused, so the probe results were new files in the tree and every
/// projection that a second pass would have settled was left stale.
#[test]
fn an_ambiguous_pair_refuses_the_run_before_it_writes_anything() {
    let at = copied("campaign-arms-ambiguous-settled");
    lay_ambiguous(&at);
    let before = snapshot(&at);

    let report = write_settled(&at, || Ok::<_, Infallible>(plan_over(&at)))
        .unwrap_or_else(|never| match never {});
    assert!(
        report.has_errors(),
        "an ambiguous pairing fails the run: {}",
        report.render(ColorMode::Plain)
    );
    let remedy = report.remedy().expect("a failing run names a remedy");
    assert!(
        remedy.contains("Retire the stale or superseded transcript"),
        "the remedy is the ambiguous-arms sentence: {remedy}"
    );
    let after = snapshot(&at);
    let added: Vec<_> = after.keys().filter(|p| !before.contains_key(*p)).collect();
    let changed: Vec<_> = before
        .iter()
        .filter(|(path, bytes)| after.get(*path) != Some(*bytes))
        .map(|(path, _)| path)
        .collect();
    assert!(
        added.is_empty() && changed.is_empty(),
        "a refusing run changed the tree. Added {added:?}, changed or removed {changed:?}"
    );
    assert!(
        remedy.contains("wrote nothing"),
        "the remedy says that the run wrote nothing: {remedy}"
    );
    assert!(
        report.render(ColorMode::Plain).contains(WITHHELD),
        "the report says why each output was not written:\n{}",
        report.render(ColorMode::Plain)
    );
}

/// The six refusals that a write run can know before its first write, and for
/// each one, that the run fails and the tree is unchanged byte for byte.
///
/// Three failures can still follow a write, and `write_settled` names them: a
/// write the operating system refuses, a cycle that more passes do not
/// settle, and a refusal a later pass finds. None of them is a refusal of the
/// corpus, and none of them is in this table.
#[test]
fn every_refusal_known_before_the_first_write_leaves_the_tree_unchanged() {
    type Setup = fn(&Path);
    type Planned = fn(&Path) -> headwater_generate::Plan;
    type Refused = fn(&headwater_generate::Report) -> bool;
    fn no_setup(_: &Path) {}
    let rows: [(&str, Setup, Planned, Refused); 7] = [
        ("ambiguous", lay_ambiguous, plan_over, |report| {
            !report.ambiguous_arms.is_empty()
        }),
        (
            "defective",
            |at| {
                for (path, bytes) in [
                    ("runs/probe-runs/campaign-present.md", CAMPAIGN_PRESENT),
                    ("runs/probe-runs/campaign-absent.md", CAMPAIGN_ABSENT),
                ] {
                    std::fs::write(at.join(path), bytes).expect("a transcript lands");
                }
            },
            plan_over,
            |report| !report.defective_arms.is_empty(),
        ),
        ("held", refuse_the_lock, plan_over, |report| {
            report.refused.iter().any(|refused| refused.held)
        }),
        (
            "orphaned",
            |at| {
                // A copy of a file this engine writes, at a path no
                // declaration names: marked, and written by nothing.
                let (_, bytes) = result_bytes(at);
                std::fs::create_dir_all(at.join("runs/probe-results")).expect("a directory");
                std::fs::write(at.join("runs/probe-results/stray.md"), bytes)
                    .expect("the stray lands");
            },
            plan_over,
            |report| !report.orphaned.is_empty(),
        ),
        (
            "occupied",
            |at| {
                std::fs::create_dir_all(at.join("runs/probe-results")).expect("a directory");
                std::fs::write(at.join(RESULT), "An authored file, with no marker.\n")
                    .expect("the authored file lands");
            },
            plan_over,
            |report| {
                report
                    .wrote
                    .iter()
                    .any(|wrote| matches!(wrote.verdict, Verdict::Occupied { .. }))
            },
        ),
        (
            "marker-unread",
            no_setup,
            // The result's content is Markdown, and the census reads no
            // Markdown marker at a `.yml` path. The plan is edited rather than
            // declared, and `an_output_whose_marker_the_census_would_not_read_is_not_written`
            // in `fixtures.rs` holds the same refusal over a real declaration.
            |at| {
                let mut plan = plan_over(at);
                let output = plan
                    .outputs
                    .iter_mut()
                    .find(|output| output.path == RESULT)
                    .expect("the plan writes the result");
                output.path = RESULT.replace(".md", ".yml");
                plan
            },
            |report| {
                report
                    .wrote
                    .iter()
                    .any(|wrote| wrote.verdict == Verdict::MarkerUnread)
            },
        ),
        (
            "marker-unread-json",
            no_setup,
            // The same Markdown at a `.json` path. Its front matter holds the
            // marker as a member on a line of its own, and the text is not a
            // JSON object, so the census reads no marker there either (#1513).
            |at| {
                let mut plan = plan_over(at);
                let output = plan
                    .outputs
                    .iter_mut()
                    .find(|output| output.path == RESULT)
                    .expect("the plan writes the result");
                output.path = RESULT.replace(".md", ".json");
                plan
            },
            |report| {
                report
                    .wrote
                    .iter()
                    .any(|wrote| wrote.verdict == Verdict::MarkerUnread)
            },
        ),
    ];
    for (name, setup, planned, refused) in rows {
        let at = copied(&format!("refuses-before-writing-{name}"));
        setup(&at);
        let before = snapshot(&at);
        let report = write_settled(&at, || Ok::<_, Infallible>(planned(&at)))
            .unwrap_or_else(|never| match never {});
        assert!(
            refused(&report),
            "`{name}`: the run did not report the refusal this row plants:\n{}",
            report.render(ColorMode::Plain)
        );
        assert!(
            report.has_errors(),
            "`{name}`: a refusal fails the run:\n{}",
            report.render(ColorMode::Plain)
        );
        assert!(
            report
                .wrote
                .iter()
                .all(|wrote| !matches!(wrote.verdict, Verdict::Written | Verdict::Rewritten)),
            "`{name}`: the report names a file the run wrote:\n{}",
            report.render(ColorMode::Plain)
        );
        assert!(
            report.render(ColorMode::Plain).contains(WITHHELD),
            "`{name}`: no output reports that the refusal withheld it:\n{}",
            report.render(ColorMode::Plain)
        );
        assert!(
            report
                .remedy()
                .is_some_and(|remedy| remedy.contains("wrote nothing")),
            "`{name}`: the remedy does not say the run wrote nothing: {:?}",
            report.remedy()
        );
        assert!(
            snapshot(&at) == before,
            "`{name}`: a refusing run changed the tree"
        );
    }
}

/// A refusal that a later pass finds cannot undo what an earlier pass wrote,
/// so the report must not say the run wrote nothing.
///
/// A transcript that a recorder lands while the run is between passes reaches
/// this case with no defect in this engine. The first round of verification on
/// #1466 found the report listing files as `written` beside a remedy that said
/// the tree was as it was.
#[test]
fn a_refusal_on_a_later_pass_does_not_claim_the_run_wrote_nothing() {
    let at = copied("refused-on-a-later-pass");
    let mut pass = 0;
    let report = write_settled(&at, || {
        pass += 1;
        if pass == 2 {
            lay_ambiguous(&at);
        }
        Ok::<_, Infallible>(plan_over(&at))
    })
    .unwrap_or_else(|never| match never {});
    assert!(
        pass >= 2,
        "the run stopped after pass {pass}, so no later pass refused"
    );
    assert!(
        !report.ambiguous_arms.is_empty(),
        "the later pass did not report the refusal it met"
    );
    let rendered = report.render(ColorMode::Plain);
    assert!(
        report
            .wrote
            .iter()
            .any(|wrote| matches!(wrote.verdict, Verdict::Written | Verdict::Rewritten)),
        "the first pass wrote files and the report does not say so:\n{rendered}"
    );
    let remedy = report.remedy().expect("a refusing run names a remedy");
    assert!(
        !remedy.contains("wrote nothing"),
        "the report lists written files and the remedy says the run wrote nothing: {remedy}"
    );
    assert!(
        !rendered.contains("wrote nothing"),
        "the report lists written files and a line says the run wrote nothing:\n{rendered}"
    );
}

/// The case #1466 measured: a refusal over a tree whose committed projections
/// are stale leaves them stale, and does not rewrite them.
///
/// Every other case here refuses over a tree that holds no projection yet, so
/// each would-be write is a new file. This one first runs green, then makes the
/// result stale by hand and plants a refusal, so the writes the run would make
/// are rewrites of marked files.
#[test]
fn a_refusal_over_stale_projections_rewrites_none_of_them() {
    let at = copied("refused-over-stale");
    let green = write_settled(&at, || Ok::<_, Infallible>(plan_over(&at)))
        .unwrap_or_else(|never| match never {});
    assert!(
        !green.has_errors(),
        "the fixture tree does not generate green:\n{}",
        green.render(ColorMode::Plain)
    );
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result was written");
    std::fs::write(at.join(RESULT), format!("{committed}\nA stale line.\n"))
        .expect("the result goes stale");
    lay_ambiguous(&at);
    let before = snapshot(&at);

    let report = write_settled(&at, || Ok::<_, Infallible>(plan_over(&at)))
        .unwrap_or_else(|never| match never {});
    assert!(
        !report.ambiguous_arms.is_empty() && report.has_errors(),
        "the planted refusal did not fail the run:\n{}",
        report.render(ColorMode::Plain)
    );
    let result = report
        .wrote
        .iter()
        .find(|wrote| wrote.path == RESULT)
        .expect("the result is in the report");
    assert_eq!(
        result.verdict,
        Verdict::Withheld,
        "the stale result was not withheld:\n{}",
        report.render(ColorMode::Plain)
    );
    assert!(
        snapshot(&at) == before,
        "a refusing run rewrote a stale projection"
    );
}

/// A later pass that refuses after an earlier pass only rewrote stale files,
/// and wrote no new one, must not say the run wrote nothing either.
///
/// `a_refusal_on_a_later_pass_does_not_claim_the_run_wrote_nothing` starts
/// from a tree with no projection, so its first pass writes new files alone.
/// A rule that cleared the claim on a new file and not on a rewrite passed it.
/// The parent's veto of round 2 on #1466 found that, and this case holds it.
#[test]
fn a_refusal_on_a_later_pass_after_a_rewrite_does_not_claim_the_run_wrote_nothing() {
    let at = copied("refused-on-a-later-pass-after-a-rewrite");
    let green = write_settled(&at, || Ok::<_, Infallible>(plan_over(&at)))
        .unwrap_or_else(|never| match never {});
    assert!(
        !green.has_errors(),
        "the fixture tree does not generate green:\n{}",
        green.render(ColorMode::Plain)
    );
    let committed = std::fs::read_to_string(at.join(RESULT)).expect("the result was written");
    std::fs::write(at.join(RESULT), format!("{committed}\nA stale line.\n"))
        .expect("the result goes stale");

    let mut pass = 0;
    let report = write_settled(&at, || {
        pass += 1;
        if pass == 2 {
            lay_ambiguous(&at);
        }
        Ok::<_, Infallible>(plan_over(&at))
    })
    .unwrap_or_else(|never| match never {});
    assert!(
        pass >= 2,
        "the run stopped after pass {pass}, so no later pass refused"
    );
    assert!(
        !report.ambiguous_arms.is_empty(),
        "the later pass did not report the refusal it met"
    );
    let rendered = report.render(ColorMode::Plain);
    assert!(
        report
            .wrote
            .iter()
            .any(|wrote| wrote.verdict == Verdict::Rewritten),
        "the first pass rewrote the stale result and the report does not say so:\n{rendered}"
    );
    assert!(
        !report
            .wrote
            .iter()
            .any(|wrote| wrote.verdict == Verdict::Written),
        "the first pass wrote a new file, so this case no longer holds a rewrite alone:\n\
         {rendered}"
    );
    let remedy = report.remedy().expect("a refusing run names a remedy");
    assert!(
        !remedy.contains("wrote nothing"),
        "the report lists a rewritten file and the remedy says the run wrote nothing: {remedy}"
    );
}

/// A corpus with no transcript writes no result, and the plan says why.
///
/// This is the state of this repository, and the reason the reason is a
/// sentence rather than a silence: an empty arm that no run prints is an empty
/// arm that a reader has to already know about.
#[test]
fn a_corpus_with_no_transcript_reports_the_reason_rather_than_writing_nothing() {
    let at = copied("no-transcript");
    std::fs::remove_file(at.join(TRANSCRIPT)).expect("the transcript goes");

    let built = Built::over(&at);
    let surface = built.surface();
    let root = load_map(&fixtures_dir().join("runs.taxonomy.yml"));
    let projections = Projections::read(&root).expect("the projections read");
    let made = plan(
        &surface,
        &built.census,
        &projections,
        &identity(),
        &runs_over(&built, &at, ENVELOPE),
        headwater_verbs::VERBS,
    );

    assert!(
        !made
            .outputs
            .iter()
            .any(|output| output.kind == headwater_generate::Kind::ProbeResult),
        "a corpus with no transcript wrote {:?}",
        made.outputs.iter().map(|o| &o.path).collect::<Vec<_>>()
    );
    let declined = made
        .unwritten
        .iter()
        .find(|unwritten| unwritten.kind == headwater_generate::Kind::ProbeResult)
        .expect("the declaration reports itself");
    assert!(
        declined
            .reason
            .contains("holds no `probe_transcript` document"),
        "the reason does not name what is missing: {}",
        declined.reason
    );
}

/// The malformed probe the two orderings below drop into the fixture tree.
///
/// It declares an identifier, so `Plan::over` gets past `Unnameable` and stops
/// on the category, which is the refusal a reader has to be told about by name.
const MALFORMED: &str = "\
---
id: PROBE-FIX-malformed
status: current
status_since: 2026-08-14
summary: A probe that declares no category, so no run starts over this corpus.
expectation: opened
oracle: \"none\"
---

# The probe that stops the plan

## Task

Nothing runs over this probe. The planner returns before it reads this section.

## Target

The document that the key reads.

## Key

None is reachable.
";

/// A plan that did not compose grades nothing, and the reason names the probe.
///
/// `Plan::over` returns from inside its composition loop, so the state it
/// leaves behind depends on where the offending probe sorts. The defect this
/// was written against read `.selected` and dropped `.refusal`, and the two
/// orderings therefore returned opposite verdicts over one broken corpus: a
/// probe sorting last left a partial selection and published a rate over a
/// silently reduced denominator, and one sorting first left an empty selection
/// and advised deleting the committed result. Neither named the probe.
fn a_refused_plan_grades_nothing(scratch: &str, probe: &str) {
    let at = copied(scratch);

    // The healthy pair, committed. A refusal has to be visible over a corpus
    // that was green a moment ago, because that is the corpus a reader has.
    let first = plan_over(&at);
    assert_eq!(
        verdict_over_the_result(&write(&at, &first)),
        &Verdict::Written
    );

    std::fs::write(at.join("runs/probes").join(probe), MALFORMED).expect("the probe lands");

    let refused = plan_over(&at);
    assert!(
        !refused
            .outputs
            .iter()
            .any(|output| output.kind == headwater_generate::Kind::ProbeResult),
        "a corpus whose plan is refused still wrote {:?}",
        refused
            .outputs
            .iter()
            .filter(|output| output.kind == headwater_generate::Kind::ProbeResult)
            .map(|output| &output.path)
            .collect::<Vec<_>>()
    );
    let declined = refused
        .unwritten
        .iter()
        .find(|unwritten| unwritten.kind == headwater_generate::Kind::ProbeResult)
        .expect("the declaration reports itself");
    assert!(
        declined.reason.contains(probe) && declined.reason.contains("probe_category"),
        "the reason does not name the probe that stopped the plan: {}",
        declined.reason
    );

    // And the gate does not go green over it. `generate` is the remedy the
    // failing run prints, so the run after that remedy is the one that would
    // hide this.
    let held = check(&at, &refused);
    assert!(
        held.has_errors(),
        "a refused plan left the gate green:\n{}",
        held.render(ColorMode::Plain)
    );
    write(&at, &refused);
    let after = check(&at, &plan_over(&at));
    assert!(
        after.has_errors(),
        "running the printed remedy made the gate green over a refused plan:\n{}",
        after.render(ColorMode::Plain)
    );
}

/// A run this corpus could not have afforded still grades, and grades the same.
///
/// The other arm of [`headwater_probe::plan::Refusal::stops_a_grade`], and the
/// arm a fix that stopped on every refusal would break in silence: the result
/// would simply stop being written, and every assertion about a refused plan
/// would still pass. The bytes are compared against the ones the affordable
/// envelope produces, because a ceiling is a fact about a run that has not
/// happened and this one has.
#[test]
fn a_ceiling_the_run_would_have_exceeded_leaves_the_grade_alone() {
    let at = copied("unaffordable");
    let priced = plan_priced(&at, UNAFFORDABLE);
    let over = priced
        .outputs
        .iter()
        .find(|output| output.path == RESULT)
        .unwrap_or_else(|| {
            panic!(
                "a run that was too expensive to take stopped a grade of one already taken: {:?}",
                priced
                    .unwritten
                    .iter()
                    .map(|unwritten| format!("{}: {}", unwritten.at, unwritten.reason))
                    .collect::<Vec<_>>()
            )
        });
    let (_, affordable) = result_bytes(&at);
    assert_eq!(
        over.bytes, affordable,
        "the declared ceiling moved the bytes of a result over a run that already happened"
    );
}

#[test]
fn a_probe_that_sorts_last_and_stops_the_plan_writes_no_result() {
    a_refused_plan_grades_nothing("refused-last", "0003-malformed.md");
}

#[test]
fn a_probe_that_sorts_first_and_stops_the_plan_writes_no_result() {
    a_refused_plan_grades_nothing("refused-first", "0000-malformed.md");
}

/// The one type a grading caller may build a selection into refuses one that a
/// plan did not finish composing.
///
/// The end-to-end cases above assert this through the bytes a projection wrote,
/// which is the right grain for the projection and the wrong grain for the
/// rule. This asserts the rule where it lives, so a regression names
/// `Runs::graded_against` rather than a missing file.
///
/// It is the second half of a fix that is otherwise structural. `Runs` keeps
/// its selection, its digest and its refusal private, so `graded_against` is
/// the only writer of any of them and the defect this replaced — a caller
/// assigning `plan.selected` and dropping the refusal beside it — is now
/// unwritable outside this crate rather than merely wrong
/// ([#174](https://github.com/headwater-ai/headwater/issues/174)).
#[test]
fn a_plan_that_stopped_partway_hands_a_grading_caller_no_selection() {
    let at = copied("partial-selection");
    std::fs::write(at.join("runs/probes/0003-malformed.md"), MALFORMED).expect("the probe lands");
    let built = Built::over(&at);
    let runs = runs_over(&built, &at, ENVELOPE);
    assert!(
        runs.selected().is_empty(),
        "a caller was handed the probes a planner reached before it gave up: {:?}",
        runs.selected()
            .iter()
            .map(|selected| &selected.id)
            .collect::<Vec<_>>()
    );
    assert!(
        runs.refusal().is_some(),
        "the refusal beside the selection was dropped, so nothing can say why"
    );
}

/// A transcript planned against another taxonomy fails the run, and a matching
/// one reports nothing.
///
/// The pair, because neither half is a test on its own. An absence assertion is
/// satisfied by a walk that reached no transcript at all, and a presence
/// assertion is satisfied by a rule that fires on every transcript forever.
///
/// The defect this holds is the one `f615fb86` landed in the repository above:
/// a transcript whose `lock` member names a taxonomy this tree no longer
/// carries is refused whole by the first of the five confirmations
/// [the recorder contract](../../../../docs/spec/the-recorder-contract.md#what-the-engine-confirms-and-what-it-records-without-confirming)
/// states, the refusal text *is* the derived output, so `generate --check`
/// regenerates it faithfully and stays green, and no check rule reads a probe
/// result. The corpus then published three measurements taken off a result
/// that carries zero verdicts of four, and nothing anywhere reported it.
///
/// So the assertion is on the run and not on the bytes. The bytes were already
/// right.
#[test]
fn a_transcript_planned_against_another_taxonomy_fails_the_run() {
    let matched = copied("probe-result-lock-matches");
    let held = write(&matched, &plan_over(&matched));
    // The walk reached a transcript, before anything is asserted about what it
    // did not find. An empty refusal list is what a run over a corpus with no
    // transcript in it also produces, and a negative arm that cannot tell the
    // two apart tests the subject and not the instrument.
    let wrote = held
        .wrote
        .iter()
        .find(|wrote| wrote.path == RESULT)
        .expect("the run wrote a result, so it reached the transcript that result comes from");
    assert!(
        !wrote.verdict.is_error(),
        "the run reached the transcript and then failed over it: {:?}",
        wrote.verdict
    );
    assert!(
        std::fs::read_to_string(matched.join(RESULT))
            .expect("the result reads")
            .contains("## The verdicts"),
        "the matching arm grades: a result with no verdicts section would satisfy every \
         assertion below and measure nothing"
    );
    assert!(
        held.refused.is_empty(),
        "a transcript this tree's taxonomy matches is refused by nothing"
    );
    assert_eq!(
        held.remedy(),
        None,
        "a transcript this tree's taxonomy matches does not fail the run"
    );

    let moved = copied("probe-result-lock-moved");
    refuse_the_lock(&moved);
    let plan = plan_over(&moved);
    let report = write(&moved, &plan);

    let refused = match report.refused.as_slice() {
        [one] => one,
        other => panic!(
            "the run reported {} refused transcripts, not one",
            other.len()
        ),
    };
    assert_eq!(refused.transcript, TRANSCRIPT);
    assert_eq!(refused.output, RESULT);
    assert_eq!(
        refused.confirmation,
        headwater_probe::intake::CONFIRMATIONS[0],
        "the report names the confirmation that failed, from the closed set rather than a literal"
    );
    assert!(
        refused.why.contains("sha256:another-taxonomy") && refused.why.contains("sha256:fixture"),
        "the report names both digests, and it names neither: {}",
        refused.why
    );
    assert!(
        report
            .render(ColorMode::Plain)
            .contains("refused transcripts"),
        "the run prints the refusal where a reader of the run sees it, rather than only inside \
         the generated document"
    );
    assert!(
        report.remedy().is_some(),
        "a transcript planned against another taxonomy leaves a result with no verdict in it, \
         and the run that wrote it exits 0"
    );
}

/// Move the transcript's lock, and its selection to one that is not a part of
/// this tree's, so that this tree composes no read set over it and the first
/// confirmation refuses it.
///
/// A lock move alone is graded since #1338, marked where the read set moved,
/// so the selection is what leaves the refusal a producer.
fn refuse_the_lock(at: &Path) {
    edit(
        at,
        TRANSCRIPT,
        "lock: sha256:fixture",
        "lock: sha256:another-taxonomy",
    );
    edit(
        at,
        TRANSCRIPT,
        "selection: sha256:c6f58f5bd22dfb4b353528edb188b7de55e447426fd4ad335559d172e000a9f9",
        "selection: sha256:a-selection-this-tree-does-not-compose",
    );
}

/// One tree whose transcript is refused, standing at the state named.
///
/// The lock edit is the one
/// [`a_transcript_planned_against_another_taxonomy_fails_the_run`] makes, so
/// every tree below is refused by the first of the five confirmations and the
/// state is the only thing that differs between them.
fn refused_at(scratch: &str, state: &str) -> (PathBuf, headwater_generate::Report) {
    let at = copied(scratch);
    refuse_the_lock(&at);
    if state != "current" {
        edit(
            &at,
            TRANSCRIPT,
            "status: current",
            &format!("status: {state}"),
        );
    }
    let plan = plan_over(&at);
    let report = write(&at, &plan);
    (at, report)
}

/// The refusal this run reported over the fixture transcript, and nothing else.
fn only_refusal(report: &headwater_generate::Report) -> &headwater_generate::RefusedTranscript {
    match report.refused.as_slice() {
        [one] => one,
        other => panic!(
            "the run reported {} refused transcripts, not one",
            other.len()
        ),
    }
}

/// What the state a refused transcript stands in decides, over every answer a
/// role can give.
///
/// [#814](https://github.com/headwater-ai/headwater/issues/814) is the report.
/// The predicate used to be "this document is not a draft", and the two are not
/// the same question: the standard lifecycle has no transition back to `draft`,
/// so a promoted recording could never be allowed to go stale and every change
/// that moved the lock owed four fresh sessions before it could merge. Two
/// verified branches were blocked on it the day this was filed.
///
/// The table is the whole rule. A role that says nothing relies on the document
/// releases the refusal, and everything else holds it — including the two
/// readings where this engine cannot tell what the document claims, which is
/// the silent pass `probe_result` exists to close. Nothing here names a state
/// value that the engine reads; the values are the fixture taxonomy's and the
/// decision is over the role beside each one.
#[test]
fn only_the_role_on_a_state_decides_whether_a_refusal_fails_the_run() {
    for (state, holds, why) in [
        (
            "current",
            true,
            "`live` is the role that says a reader may rely on the document, and a refused \
             recording relied on is the case this gate exists for",
        ),
        (
            "draft",
            false,
            "`initial` is a recording somebody is still working on, and the remedy for a \
             refusal is a fresh recording rather than an edit",
        ),
        (
            "deprecated",
            false,
            "a `terminal-` role keeps the document as a record and lets nothing new rest on \
             it, so a stale recording contradicts nothing this corpus asserts",
        ),
        (
            "filed",
            true,
            "a value the vocabulary declares with no role says nothing about reliance, and a \
             recording may not be released by a state this engine cannot read",
        ),
        (
            "retired",
            true,
            "a value the vocabulary does not admit is no state at all, and a recording may not \
             escape the gate by declaring one",
        ),
    ] {
        let (at, report) = refused_at(&format!("refused-at-{state}"), state);
        let refused = only_refusal(&report);
        assert_eq!(
            refused.transcript, TRANSCRIPT,
            "the run reported a refusal over some other file at `{state}`"
        );
        assert_eq!(
            refused.held, holds,
            "a transcript at `{state}` holds the refusal {holds}: {why}"
        );
        assert_eq!(
            report.remedy().is_some(),
            holds,
            "the run over a transcript at `{state}` fails {holds}: {why}. It printed:\n{}",
            report.render(ColorMode::Plain)
        );

        assert!(
            report
                .render(ColorMode::Plain)
                .contains("refused transcripts"),
            "the run over a transcript at `{state}` did not report the refusal to a reader"
        );
        // A refusal the state holds fails the run before its first write, so
        // the run writes nothing at all (#1466). The fixture tree holds no
        // result, so there is still none after the run.
        assert_eq!(
            report.withheld, holds,
            "the run over a transcript at `{state}` withholds its writes {holds}: {why}"
        );
        if holds {
            assert!(
                !at.join(RESULT).exists(),
                "a run over a transcript at `{state}` refused and still wrote the result"
            );
            continue;
        }
        // A refusal the state releases is not a refusal of the run, so the
        // result is written, and it carries the refusal and no verdict. A
        // state that released the refusal by writing no file would take the
        // measurement out of the corpus rather than mark it stale.
        let written = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
        assert!(
            written.contains("sha256:another-taxonomy"),
            "the result written for a transcript at `{state}` does not carry the refusal:\n\
             {written}"
        );
        assert!(
            !written.contains("## The verdicts"),
            "the result written for a transcript at `{state}` carries verdicts, and a refused \
             transcript reaches no grader:\n{written}"
        );
    }
}

/// Promotion is what fails, and it fails on the promotion alone.
///
/// The table above reads five trees that differ in their state. This reads one
/// tree twice, so that nothing but the promotion can account for the change:
/// green at `draft`, red at `current`, over the same refused recording.
#[test]
fn promoting_a_refused_transcript_turns_a_green_run_red() {
    let (at, report) = refused_at("refused-then-promoted", "draft");
    assert_eq!(
        report.remedy(),
        None,
        "a refused transcript at `draft` failed the run before anything promoted it:\n{}",
        report.render(ColorMode::Plain)
    );

    edit(&at, TRANSCRIPT, "status: draft", "status: current");
    let promoted = write(&at, &plan_over(&at));
    assert!(
        only_refusal(&promoted).held,
        "promoting a refused transcript to a state a reader may rely on left the refusal \
         released"
    );
    let remedy = promoted
        .remedy()
        .expect("promoting a refused transcript fails the run");
    assert!(
        remedy.contains(TRANSCRIPT) && remedy.contains("Record the session again"),
        "the remedy for a promoted refusal names the transcript and the recording: {remedy}"
    );
}

/// The note that links the result, which is the reader a refusal has.
const CITING: &str = "runs/notes/citing.md";

/// The note that links nothing, which is the file the list may not name.
const UNRELATED: &str = "runs/notes/scratch.md";

/// A refusal a role released is still reported to every document that reads it.
///
/// [HW-DR-0062](../../../../docs/decisions/0062-a-refused-recording-is-held-by-the-reliance-its-state-claims-and-not-by-promotion.md)
/// releases the gate where the state a recording stands in says that no reader
/// relies on it. A document that links the recording, or the result derived
/// from it, is a reader the state of the recording knows nothing about. That is
/// the case this corpus met on `0149a92c`: a transcript moved to `deprecated`,
/// the run went green, and two obligation records went on stating a rate the
/// result does not carry.
///
/// So the run reports the readers and fails on none of them, which is the
/// posture the ruling takes for a released refusal. The list goes into the
/// result as well as into the run, because a reader of a committed result is
/// not the person who ran the verb, and `generate --check` then holds the list
/// to the corpus: a document that starts citing a refused result moves these
/// bytes and stops a merge.
///
/// The fixture note links the result and the transcript, so one reader is named
/// once rather than twice. The unrelated note links neither, and a list that
/// named it would be a list of the corpus rather than of the readers.
#[test]
fn a_released_refusal_names_every_document_that_reads_it() {
    let (at, report) = refused_at("refused-with-a-reader", "deprecated");
    let refused = only_refusal(&report);
    assert!(
        !refused.held,
        "a `terminal-` role releases the refusal, and this case is about what it still reports"
    );
    assert_eq!(
        refused.readers,
        vec![CITING.to_string()],
        "the run names the documents that read a refused recording, once each"
    );

    let printed = report.render(ColorMode::Plain);
    assert!(
        printed.contains(CITING),
        "the run reports the reader where a reader of the run meets it:\n{printed}"
    );
    assert!(
        !printed.contains(UNRELATED),
        "the run named a document that links neither the transcript nor its result:\n{printed}"
    );

    let written = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    assert!(
        written.contains(CITING),
        "the result a refused transcript wrote does not name the document that reads it:\n\
         {written}"
    );
    assert!(
        !written.contains(UNRELATED),
        "the result named a document that links neither it nor its transcript:\n{written}"
    );
    // #1058: the list stays and its count goes, because a count of the readers
    // is a fold that a text merge of two branches gets wrong.
    assert!(
        !written.contains("1 document of this corpus"),
        "the result stores a count of the documents that read it:\n{written}"
    );
}

/// A refused recording that nothing reads says so, rather than printing an
/// empty list a reader has to interpret.
///
/// The two directions matter together. A list that is always empty and a list
/// that always names something are both useless, and both look the same from a
/// green run. This is the corpus the case above would be wrong about.
#[test]
fn a_refused_recording_with_no_reader_says_that_nothing_reads_it() {
    let at = copied("refused-with-no-reader");
    std::fs::remove_file(at.join(CITING)).expect("the citing note is removed");
    refuse_the_lock(&at);
    edit(&at, TRANSCRIPT, "status: current", "status: deprecated");
    let report = write(&at, &plan_over(&at));

    assert!(
        only_refusal(&report).readers.is_empty(),
        "a corpus whose only reader was removed still reported one"
    );
    let written = std::fs::read_to_string(at.join(RESULT)).expect("the result reads");
    assert!(
        written.contains("No document of this corpus"),
        "the result of a refusal nothing reads does not say that nothing reads it:\n{written}"
    );
}
