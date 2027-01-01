// SPDX-License-Identifier: Apache-2.0
//! What the verb writes, what it refuses to write, and what it says about both.
//!
//! One recorded file holds the whole of it: the bytes of every generated
//! artifact, then the report of five runs over three different trees. The runs
//! are the branches that matter and each one is here for a property.
//!
//! 1. A write into an empty tree. Every output is new.
//! 2. A second write over the first. The bytes do not move, which is what makes
//!    `--check` a gate rather than a coin toss.
//! 3. `--check` over that tree. Everything is unchanged.
//! 4. `--check` over an empty tree. Everything is missing, and the run fails.
//! 5. A write into a tree where an authored file already holds one of the output
//!    paths. That one is refused and the authored bytes are still there
//!    afterwards, which is the property [the engine architecture](../../../../docs/spec/engine-architecture.md) gives the marker.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-generate --test main fixtures::
//!
//! Read the diff before committing it. A blessed fixture is the change.

use headwater_census::census::{self, Census};
use headwater_census::resolve::{shelf_for, ShelfMatch};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::paint::ColorMode;
use headwater_check::Shape;
use headwater_generate::{
    check, descriptor, plan, publish, write, Emitter, Identity, Kind, Plan, Projections, Report,
    Runs, Verdict,
};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_query::Surface;
use headwater_yaml::Mapping;
use saphyr::{LoadableYamlNode, YamlOwned};
use std::path::{Path, PathBuf};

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
    fn over(corpus: &Corpus, root: &Mapping) -> Self {
        let taxonomy = Taxonomy::read(root).expect("the taxonomy reads");
        let relations = Declarations::read(root).expect("the declarations read");
        let shape = Shape::read(root).expect("the shape reads");
        let census = census::take(corpus, &taxonomy);
        // The resolver set a run of the verb assembles, and not the corpus
        // set alone. `main.rs` adds `headwater_check::anchors::Rules` beside
        // `source-tree`, so a fixture that took `Resolvers::over` alone would
        // build a graph in which every `check_rule` target of this repository
        // resolves to nothing, and would then report the committed artifact as
        // wrong. See #411. `comment-scan` joins on the condition `main.rs`
        // sets, a declared anchor kind that names it with a pattern, and reads
        // from the corpus base as the verb reads from the repository root.
        // Without it every `test_site` edge of this repository records no
        // resolver, and the export differs from the one the CLI wrote (#1097).
        let resolvers = Resolvers::over(corpus)
            .with(Box::new(headwater_check::anchors::Rules::shipped()))
            .expect("the check-rule resolver is the only one of its name");
        let resolvers = match relations
            .anchors
            .iter()
            .find(|anchor| anchor.resolver == "comment-scan")
            .and_then(|anchor| anchor.pattern.clone())
        {
            Some(pattern) => resolvers
                .with(Box::new(headwater_graph::anchors::CommentScan::new(
                    &corpus.base,
                    pattern,
                    headwater_graph::anchors::CommentScan::claimed(&corpus.base),
                )))
                .expect("the comment-scan resolver is the only one of its name"),
            None => resolvers,
        };
        let graph = Graph::build(&census, &relations, &resolvers, corpus, &Config::default());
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

fn fixture_tree() -> (Built, Mapping) {
    let corpus = Corpus::new(fixtures_dir(), "generate");
    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    (Built::over(&corpus, &root), root)
}

/// The identity the fixture corpus states about itself.
///
/// Fixed strings, and one exclusion, because the descriptor prints all of them
/// and a recorded fixture that read them from this repository's own lock would
/// move every time somebody re-resolved the taxonomy.
fn fixture_identity() -> Identity {
    Identity {
        corpus_roots: vec!["generate".to_string()],
        exclusions: vec![(
            "generate/drafts/**".to_string(),
            "drafts, and not governed content".to_string(),
        )],
        sites: Vec::new(),
        package: "headwater/fixture".to_string(),
        version: "1.0.0".to_string(),
        lock: "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string(),
        lock_file: None,
    }
}

/// A fresh empty directory under Cargo's own temporary tree.
///
/// Never the fixture tree. A test that wrote its outputs beside its inputs would
/// leave a generated file that the next run's census walks, which is the exact
/// interaction this crate has to be careful about.
fn empty_tree(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("a temporary tree");
    path
}

/// The soundness of `headwater_generate::unclaimed` over one plan
/// (HW-OBL-0038): every path the plan writes is claimed, and so is every path
/// at which the plan declines that the census holds. If either failed,
/// `generated.marker.unclaimed` would report a file that `generate` writes.
/// And the unclaimed set is a subset of the orphaned one.
fn assert_sound(surface: &Surface<'_>, census: &Census, projections: &Projections, plan: &Plan) {
    let claimed = headwater_generate::unclaimed::claimed(surface, census, projections);
    for output in &plan.outputs {
        assert!(
            claimed.contains(&output.path),
            "{} is written and not claimed",
            output.path
        );
    }
    for unwritten in &plan.unwritten {
        if census.rows.iter().any(|row| row.path == unwritten.at) {
            assert!(
                claimed.contains(&unwritten.at),
                "{} is declined and not claimed",
                unwritten.at
            );
        }
    }
    for unclaimed in headwater_generate::unclaimed::unclaimed(surface, census, projections) {
        assert!(
            plan.orphaned
                .iter()
                .any(|orphaned| orphaned.path == unclaimed.path),
            "{} is unclaimed and not orphaned",
            unclaimed.path
        );
    }
}

fn section(out: &mut String, title: &str, report: &Report) {
    out.push_str(&format!("\n--- {title} ---\n"));
    out.push_str(&report.render(ColorMode::Plain));
    out.push_str(&format!("fails the run: {}\n", report.has_errors()));
}

#[test]
fn the_fixture_tree_generates_the_recorded_projections() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    assert_sound(&surface, &built.census, &projections, &plan);

    let mut out = String::new();
    out.push_str("the plan\n");
    for output in &plan.outputs {
        out.push_str(&format!(
            "\n=== {} ({}) ===\n",
            output.path,
            output.kind.name()
        ));
        out.push_str(&output.bytes);
    }

    // 1 and 2: a write, then the same write again.
    let tree = empty_tree("first");
    let first = write(&tree, &plan);
    section(&mut out, "write into an empty tree", &first);
    let written: Vec<String> = plan
        .outputs
        .iter()
        .map(|output| std::fs::read_to_string(tree.join(&output.path)).expect("it was written"))
        .collect();
    let second = write(&tree, &plan);
    section(&mut out, "write again over the first", &second);
    for (output, before) in plan.outputs.iter().zip(&written) {
        let after = std::fs::read_to_string(tree.join(&output.path)).expect("it is still there");
        assert_eq!(
            before, &after,
            "{} moved between two writes of one plan",
            output.path
        );
    }

    // A hand edit to a generated file, marker and all. The gate reports the
    // difference, and a write repairs it. This is the loop the marker exists
    // for: the file is this engine's, so it is overwritten rather than refused.
    let first_path = tree.join(&plan.outputs[0].path);
    let edited = format!("{}\n- a line somebody added by hand\n", written[0]);
    std::fs::write(&first_path, &edited).expect("the hand edit");
    let drifted = check(&tree, &plan);
    section(
        &mut out,
        "check over a hand-edited generated file",
        &drifted,
    );
    assert!(drifted.has_errors(), "a hand edit has to fail the gate");
    let repaired = write(&tree, &plan);
    section(
        &mut out,
        "write over a hand-edited generated file",
        &repaired,
    );
    assert_eq!(
        std::fs::read_to_string(&first_path).expect("it is there"),
        written[0],
        "a write did not repair a hand edit to its own output"
    );

    // 3: the gate over the tree the write produced.
    let held = check(&tree, &plan);
    section(&mut out, "check over what was written", &held);
    assert!(
        !held.has_errors(),
        "a fresh write does not satisfy its own check"
    );

    // 4: the gate over a tree that committed nothing.
    let bare = empty_tree("bare");
    let missing = check(&bare, &plan);
    section(&mut out, "check over an empty tree", &missing);
    assert!(
        missing.has_errors(),
        "a missing projection has to fail the gate"
    );

    // 5: an authored file already holds an output path.
    let occupied = empty_tree("occupied");
    let target = plan
        .outputs
        .first()
        .expect("the fixture generates one")
        .path
        .clone();
    let authored = "# A heading somebody wrote\n\nNo marker, and not this engine's to destroy.\n";
    let at = occupied.join(&target);
    std::fs::create_dir_all(at.parent().expect("a parent")).expect("the directory");
    std::fs::write(&at, authored).expect("the authored file");
    let refused = write(&occupied, &plan);
    section(&mut out, "write where an authored file is", &refused);
    assert_eq!(
        std::fs::read_to_string(&at).expect("it is still there"),
        authored,
        "the engine destroyed an authored document"
    );
    assert!(refused.has_errors(), "an occupied path has to fail the run");

    compare(&fixtures_dir().join("generate.record"), &out);
}

/// The plan is a function of the corpus and the lock, and of nothing else.
///
/// Two plans built over one tree hold the same bytes. This is the property that
/// makes `--check` meaningful, and it is asserted rather than recorded because a
/// recorded copy would prove only that one run equals itself.
#[test]
fn two_plans_over_one_tree_agree() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let one = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let two = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    assert_eq!(one.outputs.len(), two.outputs.len());
    for (left, right) in one.outputs.iter().zip(&two.outputs) {
        assert_eq!(left.path, right.path);
        assert_eq!(left.bytes, right.bytes);
    }
}

/// A file this verb wrote is walked by the next census, and it comes back
/// `generated` rather than untyped.
///
/// The interaction this crate exists to be careful about, run for real rather
/// than reasoned about. A shelf index lands on the shelf it indexes, so the
/// write puts a file inside the corpus root and the next run walks it. The
/// property is the whole of issue #121: the artifact does not become a finding
/// against the corpus that produced it.
///
/// The second half is the same tree read a second way. This tree holds the
/// generated files and none of the documents they were generated from, so no
/// declaration produces them any more — which is exactly the state a corpus
/// reaches when a declaration is removed or its output path is repointed. Both
/// files are then orphaned, and the run fails. That failure is what stops the
/// marker from being a line an author can add to any document to exempt it from
/// every check.
#[test]
fn a_generated_file_is_censused_as_generated_and_orphaned_when_nothing_writes_it() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let first = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    assert!(
        first.orphaned.is_empty(),
        "the fixture tree holds no marked file that nothing writes: {:?}",
        first.orphaned
    );
    assert_sound(&surface, &built.census, &projections, &first);

    let tree = empty_tree("censused");
    let report = write(&tree, &first);
    assert!(!report.has_errors(), "{}", report.render(ColorMode::Plain));

    // Which of the outputs landed inside the corpus root. The others sit
    // outside it by construction, and the census never sees those.
    let inside: Vec<String> = first
        .outputs
        .iter()
        .filter(|output| output.path.starts_with("generate/"))
        .map(|output| output.path.clone())
        .collect();
    assert!(
        !inside.is_empty(),
        "no output lands in the corpus root, so this test proves nothing"
    );

    let walked = Corpus::new(&tree, "generate");
    let again = Built::over(&walked, &root);
    for path in &inside {
        let row = again
            .census
            .rows
            .iter()
            .find(|row| &row.path == path)
            .unwrap_or_else(|| panic!("{path} is not in the census of the tree it was written to"));
        assert_eq!(
            row.outcome.class(),
            "generated",
            "{path} came back as `{}`: {}",
            row.outcome.class(),
            row.outcome.detail()
        );
    }

    // Nothing on these shelves now, so no declaration writes an index, so every
    // index already there is stale.
    let surface = again.surface();
    let stale = plan(
        &surface,
        &again.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let mut orphaned: Vec<&str> = stale
        .orphaned
        .iter()
        .map(|orphaned| orphaned.path.as_str())
        .collect();
    orphaned.sort_unstable();
    let mut expected: Vec<&str> = inside.iter().map(String::as_str).collect();
    expected.sort_unstable();
    assert_eq!(orphaned, expected);
    assert_sound(&surface, &again.census, &projections, &stale);
    // The residual that `generate --check` holds and `check` does not: each
    // of these paths is one a declaration still names, for a shelf that holds
    // no document on this run, so no file of the four is unclaimed.
    assert!(
        headwater_generate::unclaimed::unclaimed(&surface, &again.census, &projections).is_empty(),
        "an index a declaration names and declined is not unclaimed"
    );
    // The report names what each file claims to be, read back out of whichever
    // of the two places its shape put the marker: the first line of a list, and
    // a member of the front-matter block of a document.
    let mut claimed: Vec<(&str, Option<&str>)> = stale
        .orphaned
        .iter()
        .map(|orphaned| (orphaned.path.as_str(), orphaned.kind.as_deref()))
        .collect();
    claimed.sort_unstable();
    assert_eq!(
        claimed,
        vec![
            ("generate/archive/RETIRED.md", Some("shelf_sections")),
            ("generate/decisions/README.md", Some("shelf_index")),
            ("generate/decisions/SECTIONS.md", Some("shelf_sections")),
            ("generate/guides/README.md", Some("shelf_index")),
        ],
        "the report names what the file claims to be"
    );
    assert!(
        check(&tree, &stale).has_errors(),
        "a marked file that no declaration writes has to fail the gate"
    );
}

/// A generated document is a document of its shelf, and an index of that shelf
/// names it.
///
/// The engine held two definitions of "is a document" and only one of them
/// moved when #132 made a generated file a node. `Outcome::node` admitted a
/// generated row that resolved a kind, so the identifier index and the edge
/// builder both held it. `Surface::documents` read `Outcome::Typed` alone, so
/// every read built on it dropped the same file: a shelf index left the row
/// out, the export called its node set "every node the census holds" while
/// emitting one fewer than the graph carries, and `explain` answered "no kind"
/// about a document that resolves one.
///
/// Nothing reported the drop. `docs/spec/README.md` went from 16 rows to 15 the
/// day a projection took `docs/spec/open-questions.md`, and the only
/// evidence was the byte diff of a generated file. This test is the evidence
/// there was none of.
///
/// The shape it runs over is the repository's own, in the fixture tree: the
/// `archive` shelf holds no authored document and one generated one, which is
/// `generate/archive/RETIRED.md` with the identity `GD-FIX-archive`. So the
/// index of that shelf is written or it is not, with nothing else to confuse
/// the reading.
#[test]
fn a_generated_document_is_a_document_of_its_shelf() {
    // The fixture tree, copied, so that a write lands beside the documents the
    // plan was derived from rather than in a tree that holds only outputs.
    let tree = empty_tree("shelved");
    copy_tree(&fixtures_dir().join("generate"), &tree.join("generate"));

    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    let before = Built::over(&Corpus::new(&tree, "generate"), &root);
    let projections = Projections::read(&root).expect("the projections read");
    let first = plan(
        &before.surface(),
        &before.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let report = write(&tree, &first);
    assert!(!report.has_errors(), "{}", report.render(ColorMode::Plain));

    // The tree now holds the generated document, so the census walks it.
    let after = Built::over(&Corpus::new(&tree, "generate"), &root);
    let surface = after.surface();
    const RETIRED: &str = "generate/archive/RETIRED.md";
    assert_eq!(
        after
            .census
            .rows
            .iter()
            .find(|row| row.path == RETIRED)
            .map(|row| row.outcome.class()),
        Some("generated"),
        "the fixture did not write the document this test is about"
    );

    // One: the read agrees with the graph about what a document is.
    let shelved = surface
        .documents()
        .into_iter()
        .find(|document| document.path == RETIRED)
        .expect("a generated document that declares an identity is a document");
    assert_eq!(shelved.kind, "guide");
    assert_eq!(shelved.id, Some("GD-FIX-archive"));

    // Two: `explain` answers about it, rather than reporting that nothing is
    // required of a file it can fully type.
    let explained = surface
        .explain(RETIRED)
        .expect("a generated document explains");
    assert_eq!(explained.kind.as_deref(), Some("guide"));
    assert_eq!(explained.id.as_deref(), Some("GD-FIX-archive"));

    // Three: the index of the shelf it sits on names it. On the reading this
    // test replaces, the `archive` shelf held no document, so the declaration
    // produced the reason below instead of a file.
    let second = plan(
        &surface,
        &after.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let index = second
        .outputs
        .iter()
        .find(|output| output.path == "generate/archive/README.md")
        .expect("an index of the shelf the generated document sits on");
    assert!(
        index.bytes.contains("[GD-FIX-archive](RETIRED.md)"),
        "{}",
        index.bytes
    );
    assert!(
        !second
            .unwritten
            .iter()
            .any(|unwritten| unwritten.at == "generate/archive/README.md"),
        "the shelf still reads as empty: {:?}",
        second.unwritten
    );
}

/// Copy a directory tree, so that a test may write into a corpus rather than
/// beside one.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination");
    for entry in std::fs::read_dir(from).expect("the source tree") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("a file type").is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the copy");
            }
        }
    }
}

/// Every generated file opens with the marker that lets the next run overwrite
/// it.
///
/// The property, over the plan rather than over one recorded artifact. A kind
/// added later gets this test for nothing, and an emitter that forgot the marker
/// would produce a file that the run after it refuses to touch.
#[test]
fn every_output_carries_its_own_marker() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    assert!(!plan.outputs.is_empty(), "the fixture generates something");
    for output in &plan.outputs {
        assert!(
            headwater_mark::carries_marker(&output.path, &output.bytes),
            "{} opens with no generated-file marker",
            output.path
        );
    }
}

/// This repository generates its twenty-four artifacts and one agent rule
/// for each document that governs code, and it says why for everything else.
///
/// A property and not a recording, for the reason the query crate states about
/// its own repository run: the corpus is prose somebody edits. What is asserted
/// is what a prose edit must not change.
///
/// **Nineteen of the twenty-four are shelf indexes, one per shelf that holds a
/// document.** The first is the decisions shelf, which the package has declared
/// since the first-run walkthrough and which produced a reason rather than a
/// file until #124 filled that shelf. The other eighteen are the overlay's own
/// entry, in the order its `for` list names them, and the specification index
/// leads it because that is the list the root README used to carry by hand.
/// #528 is why the seven after it are there: each of those shelf roots answered
/// 404 on the served site while every record under it was served, because a
/// shelf with no index declaration writes no page for MkDocs to render. The
/// tenth, `how_to`, is the same story as the decisions shelf's own #124: the
/// `for` list named it before #885 put a document on it, and until then it
/// produced a reason rather than a file, the same way `specifications` still
/// does below. The sixteenth, `process_explanations`, is on the list from the
/// change that declared it (#1005), because that change put its first document
/// on the shelf. Its sibling `explanations`, the fifteenth, gave a reason
/// rather than a file until #1231 put the account of how a release reaches
/// an adopter on it. The three after `process_decisions`, which are
/// `process_specs`, `process_evaluations` and `process_obligations`, are on the
/// list from the change that declared them (#1286), because that change moved
/// documents onto each of them. The seventeenth, `subsystems`, gave a reason
/// rather than a file until #1288 put the graph build subsystem spec on it.
///
/// **The other five are one each.** The traceability matrix of #2018
/// (HW-DR-0114), which the `requirement-verification` entry appends to the
/// projections after the package's own decisions index, so it is planned
/// second. The verb index #257 asked for, which reads the binary rather than the `interfaces`
/// shelf and is why that shelf is absent from the index list above. The
/// consumer surface page #1051 asked for, which reads the `surface` block of
/// the taxonomy and no shelf. The site navigation HW-DR-0036 and #418 name:
/// MkDocs's `nav:` over the reading order `by_precedence` derives. The
/// descriptor, at the path Q14 fixes.
///
/// **No probe result is among them, and no index of the two probe shelves.**
/// This list held one hundred and forty-six until #2227. The owner ruled on
/// 2026-12-04 that `docs/probe-runs/` and `docs/probe-results/` leave the
/// corpus, so the census types no transcript, the emitter grades none, and the
/// one hundred and nineteen result pages and the two shelf indexes stay on disk
/// as they were last written. HW-OBL-0276 records what stopped. A transcript
/// that lands on `docs/probe-runs/` now moves nothing here.
///
/// Two declarations produce a reason rather than a file. The package declares
/// an index for one shelf this tree holds no document on, and the register is a
/// function of the clock. Since #2227 three more do: the index of each probe
/// shelf, and the `probe_result` projection, which has no transcript to grade.
///
/// **The agent rules are counted from the disk, not from a literal.** The
/// overlay declares one `agent_rules` projection over every shelf (#2198, owner
/// RULING 2 on that issue), and it is planned third, after the traceability
/// matrix and before the overlay's shelf indexes. It writes one file under
/// `.claude/rules/` for each document with a `governs` edge, so any change that
/// adds such a document adds a file. A literal here would move with each of
/// them. So the test asserts that the rules form one block in that place, that
/// each one is under `.claude/rules/`, and that they are the files committed
/// there. The byte gate at the end holds each one.
///
/// **The order is the plan's order, and it is asserted.** A declared projection
/// is planned before the engine-defined descriptor, so a taxonomy that declares
/// a second index changes this list. That is the point: an emitter added or a
/// declaration removed fails here rather than in a reader's diff.
///
/// The gate at the end is the dogfood. It reads both committed files and
/// compares bytes, so a contributor who edits a `summary` and does not
/// regenerate fails this test before CI runs.
#[test]
fn this_repository_generates_its_twenty_four_artifacts_and_accounts_for_the_rest() {
    let root = repository_root();
    let resolved = headwater_resolve::repository(&root)
        .unwrap_or_else(|errors| panic!("{}", headwater_resolve::render_errors(&errors)));
    let lock = headwater_lock::at(&root).expect("the lock reads");
    let corpus = Corpus::declared(
        &root,
        &resolved.consumer.corpus_roots,
        &resolved.consumer.exclusions,
    );
    let built = Built::over(&corpus, &resolved.resolution.taxonomy);
    let surface = built.surface();
    let projections =
        Projections::read(&resolved.resolution.taxonomy).expect("the projections read");
    let identity = Identity {
        corpus_roots: resolved.consumer.corpus_roots.clone(),
        exclusions: resolved.consumer.exclusions.clone(),
        sites: resolved.consumer.sites.clone(),
        package: lock.package.clone(),
        version: lock.version.clone(),
        lock: lock.digest.clone(),
        lock_file: None,
    };
    let mut runs = Runs::default();
    for row in &built.census.rows {
        let headwater_census::census::Outcome::Typed { kind, .. } = &row.outcome else {
            continue;
        };
        if kind != headwater_probe::intake::KIND {
            continue;
        }
        if let Ok(source) = std::fs::read_to_string(root.join(&row.path)) {
            runs.transcripts.push(headwater_generate::Transcript {
                path: row.path.clone(),
                source,
            });
        }
    }
    let declaration = std::fs::read_to_string(root.join(headwater_probe::budget::PATH))
        .expect("the probe budget declaration reads");
    let budgets = headwater_probe::Budgets::read(&declaration).expect("the probe budgets read");
    runs.graded_against(&headwater_probe::Plan::over(
        &built.census,
        &built.graph,
        &built.config,
        &built.shape,
        &budgets,
        &lock.digest,
        headwater_probe::Tier::Regression,
        &headwater_probe::plan::Narrowing::default(),
    ));
    let plan: Plan = plan(
        &surface,
        &built.census,
        &projections,
        &identity,
        &runs,
        headwater_verbs::VERBS,
    );
    assert_sound(&surface, &built.census, &projections, &plan);
    assert!(
        headwater_generate::unclaimed::unclaimed(&surface, &built.census, &projections).is_empty(),
        "this repository holds no marked file at a path no declaration can write"
    );

    let all: Vec<&str> = plan.outputs.iter().map(|o| o.path.as_str()).collect();
    let rules: Vec<&str> = all
        .iter()
        .copied()
        .filter(|path| path.starts_with(".claude/rules/"))
        .collect();
    let first_rule = all
        .iter()
        .position(|path| path.starts_with(".claude/rules/"))
        .expect("this repository declares an `agent_rules` projection (#2198)");
    assert_eq!(
        first_rule, 1,
        "the agent rules are planned after the traceability matrix, because the overlay \
         takes the decisions index out of the base and declares it again below them \
         (HW-DR-0154)"
    );
    assert!(
        all[first_rule..first_rule + rules.len()]
            .iter()
            .all(|path| path.starts_with(".claude/rules/")),
        "the agent rules are one block of the plan"
    );
    let mut committed: Vec<String> = std::fs::read_dir(root.join(".claude/rules"))
        .expect("the committed agent rules read")
        .map(|entry| {
            format!(
                ".claude/rules/{}",
                entry.expect("an entry reads").file_name().to_string_lossy()
            )
        })
        .collect();
    committed.sort();
    let mut planned: Vec<String> = rules.iter().map(|path| (*path).to_owned()).collect();
    planned.sort();
    assert_eq!(
        planned, committed,
        "the plan writes exactly the agent rules committed under `.claude/rules/`"
    );
    // The committed outputs, and then the uncommitted ones. A shelf index
    // declared `committed: false` is two outputs at one path: the pointer page
    // the tree holds, and the full list `headwater export --into` writes
    // (HW-DR-0154).
    let outside_rules = |committed: bool| -> Vec<&str> {
        plan.outputs
            .iter()
            .filter(|output| output.committed == committed)
            .map(|output| output.path.as_str())
            .filter(|path| !path.starts_with(".claude/rules/"))
            .collect()
    };
    assert_eq!(
        outside_rules(true),
        vec![
            "docs/requirements/traceability.md",
            "docs/spec/README.md",
            "docs/evaluations/README.md",
            "docs/probes/README.md",
            "docs/reviews/README.md",
            "docs/tutorials/README.md",
            "docs/how-to/README.md",
            "docs/process/specs/README.md",
            "docs/process/evaluations/README.md",
            "docs/explanations/README.md",
            "docs/process/explanations/README.md",
            "docs/process/how-to/README.md",
            "docs/subsystems/README.md",
            "docs/decisions/README.md",
            "docs/obligations/README.md",
            "docs/requirements/README.md",
            "docs/acceptance-criteria/README.md",
            "docs/verifications/README.md",
            "docs/process/decisions/README.md",
            "docs/process/obligations/README.md",
            "docs/interfaces/README.md",
            "docs/interfaces/consumer-surface.md",
            descriptor::PATH
        ],
        "this repository commits the traceability matrix, an index for each of the nineteen \
         shelves that hold a document and that a shelf index covers, the seven numbered ones \
         as pointer pages, then \
         the verb index, the consumer surface page and the descriptor, in \
         that order. The redirect map at `docs/spec/open-questions.md` is authored since \
         HW-DR-0154 and no projection writes it"
    );
    assert_eq!(
        outside_rules(false),
        vec![
            "docs/decisions/README.md",
            "docs/obligations/README.md",
            "docs/requirements/README.md",
            "docs/acceptance-criteria/README.md",
            "docs/verifications/README.md",
            "docs/process/decisions/README.md",
            "docs/process/obligations/README.md",
            ".headwater/nav.yml",
        ],
        "this repository builds the full index of each numbered shelf and the site navigation \
         at publish time, and stores neither (HW-DR-0154)"
    );
    // One declared shelf holds no document: `specifications`. `subsystems`
    // (HW-DR-0098) held none until #1288 wrote its first spec, which moved
    // this literal from 7 to 6. `explanations` held none from #1005, which
    // put its first account on the process shelf, until #1231 put the
    // release account on it, which moved this literal from 8 to 7. The
    // `process_decisions` shelf held none for one commit, which put this
    // literal at 8 and left `docs/process/decisions/README.md` out of the
    // list above, and `how_to` held none from the taxonomy that declared it
    // until #885 put a document on it, which held this literal at 7 for one
    // commit. The register is the third declaration that produces a reason
    // rather than a file. Nothing is passed over: a projection that produced
    // no file states a reason. The other two are the declarable kinds this
    // engine does not emit and this corpus does not declare — `template` and
    // `transcription` — which a run states whether or not a declaration named
    // them, because the reason is a property of this engine rather than of the
    // corpus. `relation_view` was the fourth until #2018 gave it an emitter and
    // this corpus a declaration, which moved this literal from 8 to 7, and
    // `agent_rules` the third until #2089 gave it an emitter, which moved it
    // from 7 to 6. #2198 declared this corpus's `agent_rules`, which writes
    // every rule it plans and so moved nothing here. The last two are the shelves no `shelf_index`
    // declaration names (#1988), which moved this literal from 6 to 8:
    // `interfaces`, which a `verb_index` indexes instead, and
    // `library_doctrine`. #2227 moved it from 6 to 9: the two probe shelves
    // hold no document once their folders leave the corpus, so each index
    // states a reason, and the `probe_result` projection states that the
    // corpus holds no transcript (HW-OBL-0276).
    assert_eq!(
        plan.unwritten.len(),
        9,
        "a projection produced neither a file nor a reason"
    );
    let uncovered: Vec<&str> = plan
        .unwritten
        .iter()
        .filter(|unwritten| unwritten.at.starts_with("shelf `"))
        .map(|unwritten| unwritten.at.as_str())
        .collect();
    assert_eq!(
        uncovered,
        ["shelf `interfaces`", "shelf `library_doctrine`"],
        "the shelves no `shelf_index` declaration names, in the taxonomy's shelf order"
    );
    for unwritten in &plan.unwritten {
        assert!(
            !unwritten.reason.is_empty(),
            "{} produced no file and no reason",
            unwritten.at
        );
    }

    let held = check(&root, &plan);
    assert!(
        !held.has_errors(),
        "a committed artifact is not what this corpus and this lock produce. \
         Run `headwater generate` and commit the result"
    );
    assert!(
        held.wrote
            .iter()
            .all(|wrote| !matches!(wrote.verdict, Verdict::Occupied { .. })),
        "a declared output path is held by an authored document"
    );
}

/// The redirect map at `docs/spec/open-questions.md` is an authored page, and
/// no projection writes it (HW-DR-0154).
///
/// The file is a tombstone. The twenty-one design-phase questions closed, each
/// one is a document on the decisions shelf, and more than a hundred citations
/// in this corpus name an anchor in this file. Until #2328 a `shelf_sections`
/// projection wrote one heading for each decision, so every pull request that
/// added a decision moved this file, and two such pull requests conflicted on
/// it in the merge queue. The set of anchors that citations name is closed, so
/// the page is now written once by hand. Four properties hold.
///
/// 1. **The plan writes nothing at the path.** A projection that came back
///    would move the file again for each new decision, and `generate` would
///    overwrite the authored page or refuse it as occupied.
/// 2. **The committed file is authored.** It carries no marker, so the census
///    reads it as a governed document and the language rules reach it.
/// 3. **The file declares the identity other documents name**, and the
///    reciprocal half of the `supersedes` edge into it.
/// 4. **Every anchor a citation names is a heading of the file.** A heading is
///    the only thing that makes an anchor. The anchors are computed here rather
///    than listed, so a heading renamed by hand fails this test at the citation
///    rather than in a reader's browser.
#[test]
fn the_redirect_map_is_authored_and_keeps_every_anchor_that_this_corpus_cites_into_it() {
    let root = repository_root();
    let resolved = headwater_resolve::repository(&root)
        .unwrap_or_else(|errors| panic!("{}", headwater_resolve::render_errors(&errors)));
    let corpus = Corpus::declared(
        &root,
        &resolved.consumer.corpus_roots,
        &resolved.consumer.exclusions,
    );
    let built = Built::over(&corpus, &resolved.resolution.taxonomy);
    let projections =
        Projections::read(&resolved.resolution.taxonomy).expect("the projections read");
    let plan: Plan = plan(
        &built.surface(),
        &built.census,
        &projections,
        &Identity::default(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );

    // 1: no projection writes the path.
    assert!(
        plan.outputs
            .iter()
            .all(|output| output.path != "docs/spec/open-questions.md"),
        "a projection writes `docs/spec/open-questions.md`, so each new decision moves it again"
    );

    // 2 and 3: the committed file, read as the census reads it.
    let map = std::fs::read_to_string(root.join("docs/spec/open-questions.md"))
        .expect("the redirect map is committed");
    assert!(
        !headwater_mark::carries_marker("docs/spec/open-questions.md", &map),
        "the redirect map carries a generated marker, but no projection writes it"
    );
    assert!(
        map.starts_with("---\n"),
        "a document that declares an identity opens with the fence"
    );
    for member in [
        "id: HW-REG-open-questions",
        "doc_type: decision_register",
        "status: superseded",
        "  superseded_by:",
        "    - HW-REG-open-obligations",
    ] {
        assert!(
            map.contains(member),
            "the redirect map's block states no `{member}`"
        );
    }

    // 4: every anchor cited into the file, against every heading it carries.
    let headings: Vec<String> = map
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(slug)
        .collect();
    let mut cited = Vec::new();
    for path in ["docs", ".headwater", "README.md"] {
        collect_citations(&root.join(path), "open-questions.md", &mut cited);
    }
    assert!(
        cited.len() > 100,
        "only {} citations into the redirect map, so this test is reading the wrong tree",
        cited.len()
    );
    let mut missing: Vec<&str> = cited
        .iter()
        .map(String::as_str)
        .filter(|anchor| !headings.contains(&anchor.to_string()))
        .collect();
    missing.sort_unstable();
    missing.dedup();
    assert_eq!(
        missing,
        Vec::<&str>::new(),
        "an anchor this corpus cites reaches no heading of the redirect map"
    );
}

/// GitHub's heading slug: lower case, drop everything that is not a letter, a
/// digit, a hyphen or an underscore, and map each space to one hyphen. Runs of
/// spaces are not collapsed, which is why `Q1 — Implementation language` gives
/// `q1--implementation-language`.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// Every `file#fragment` citation of one file name, anywhere under a directory
/// except `docs/probe-runs`. A transcript there holds the calls a session made,
/// verbatim, and a session can cite an anchor that no heading carries (#1659
/// recorded one for Q8). That text is a record of what a session typed and not
/// a link this corpus makes, so it is no citation to hold to a heading.
fn collect_citations(at: &Path, file: &str, out: &mut Vec<String>) {
    if at.ends_with("docs/probe-runs") {
        return;
    }
    if at.is_file() {
        let Ok(text) = std::fs::read_to_string(at) else {
            return;
        };
        for (_, rest) in text.match_indices(&format!("{file}#")).map(|(at, _)| {
            let rest = &text[at + file.len() + 1..];
            (at, rest)
        }) {
            let anchor: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !anchor.is_empty() {
                out.push(anchor);
            }
        }
        return;
    }
    let Ok(entries) = std::fs::read_dir(at) else {
        return;
    };
    for entry in entries.flatten() {
        collect_citations(&entry.path(), file, out);
    }
}

/// An authored file at the descriptor's path is refused, and JSON is the reason
/// this needs its own test.
///
/// The marker rule reads the first line of a commented format, and the first
/// line of a JSON object is the brace. A rule that only read lines would answer
/// "no marker" for this engine's own descriptor and refuse to overwrite it, or
/// answer "marker" for anything at all and destroy an authored file. Both
/// failures are here.
#[test]
fn the_descriptor_path_obeys_the_marker_rule() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let written = plan
        .outputs
        .iter()
        .find(|output| output.path == descriptor::PATH)
        .expect("the descriptor is planned");

    // This engine's own output is recognized, so a second run overwrites it.
    assert!(
        headwater_mark::carries_marker(&written.path, &written.bytes),
        "the descriptor does not carry a marker this engine can find"
    );

    // An adopter's hand-written descriptor is not, so it survives.
    let tree = empty_tree("descriptor");
    let authored = "{\n  \"corpora\": []\n}\n";
    let at = tree.join(descriptor::PATH);
    std::fs::create_dir_all(at.parent().expect("a parent")).expect("the directory");
    std::fs::write(&at, authored).expect("the authored descriptor");
    let refused = write(&tree, &plan);
    assert_eq!(
        std::fs::read_to_string(&at).expect("it is still there"),
        authored,
        "the engine destroyed a hand-written descriptor"
    );
    assert!(
        refused.wrote.iter().any(|w| w.path == descriptor::PATH
            && matches!(w.verdict, Verdict::Occupied { declared: None, .. })),
        "a hand-written descriptor was not reported as occupied"
    );
}

/// The native export carries the graph with no loss, and the round trip is what
/// proves it.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#an-export-is-a-projection-and-it-declares-what-it-dropped):
/// "The native export keeps its round-trip test, because an empty loss set is
/// exactly what a round trip proves." So this reads the emitted bytes back with
/// the loader that reads every other file in this engine, and holds what it
/// finds against the graph the emitter read.
///
/// It compares the members rather than the byte count. A test that asserted a
/// length would pass over an emitter that wrote every document twice.
#[test]
fn the_native_export_round_trips_the_graph() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let profile = projections.profile("default").expect("the default profile");
    let emission = headwater_generate::export::emit(&surface, profile, Emitter::Json, None)
        .expect("the native export emits");

    assert!(
        emission.census.nodes.in_graph > 0 && emission.census.edges.in_graph > 0,
        "a round trip over an empty graph proves nothing"
    );
    assert_eq!(
        emission.census.nodes.carried, emission.census.nodes.in_graph,
        "the native export dropped a node, and it declares no loss"
    );
    assert_eq!(
        emission.census.edges.carried, emission.census.edges.in_graph,
        "the native export dropped an edge, and it declares no loss"
    );

    let read = headwater_yaml::load(&emission.bytes).expect("the export reads back");
    let map = read.value.as_map().expect("an object");
    let graph = map
        .get("graph")
        .and_then(|node| node.value.as_map())
        .expect("a graph");

    let documents = graph
        .get("documents")
        .and_then(|node| node.value.as_seq())
        .expect("documents");
    let mut seen: Vec<String> = Vec::new();
    for document in documents {
        let entry = document.value.as_map().expect("a document object");
        let path = entry
            .get("path")
            .and_then(|node| node.value.as_scalar())
            .expect("a path")
            .text
            .clone();
        assert!(!seen.contains(&path), "{path} was exported twice");
        seen.push(path);
    }
    let mut expected: Vec<String> = surface
        .documents()
        .iter()
        .map(|document| document.path.to_string())
        .collect();
    seen.sort();
    expected.sort();
    assert_eq!(
        seen, expected,
        "the export and the corpus hold different documents"
    );

    // Every facet the document wrote is on the far side, as the text it wrote.
    // This is the part a lossy emitter gets wrong and a count would not catch.
    for document in &surface.documents() {
        let entry = documents
            .iter()
            .find_map(|item| {
                let map = item.value.as_map()?;
                let path = map.get("path")?.value.as_scalar()?;
                (path.text == document.path).then_some(map)
            })
            .expect("the document is there");
        let facets = entry
            .get("facets")
            .and_then(|node| node.value.as_map())
            .expect("facets");
        for facet in document.facets {
            assert!(
                facets.get(&facet.key.value).is_some(),
                "{}: the facet `{}` did not survive the export",
                document.path,
                facet.key.value
            );
        }
    }

    let edges = graph
        .get("edges")
        .and_then(|node| node.value.as_seq())
        .expect("edges");
    assert_eq!(
        edges.len(),
        surface.graph().edges.len(),
        "the export and the graph hold different edge counts"
    );

    // An empty loss set, stated in the artifact rather than only in the census.
    let losses = map
        .get("loss_set")
        .and_then(|node| node.value.as_seq())
        .expect("a loss set");
    assert!(losses.is_empty(), "the native export declared a loss");
}

/// A list anchor travels with its member patterns, and a single pattern with none.
///
/// [#1247](https://github.com/headwater-ai/headwater/issues/1247). A `governs`
/// entry written as a flow list is one anchor over the union of its members
/// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)),
/// and its `id` is the length-prefixed identity the graph encodes. A consumer
/// of the export that read `id` as a path saw a path that matches no file, and
/// one that split a joined string read the wrong members. So the anchor node
/// and every edge onto it carry `patterns`, the sorted normalized members,
/// beside the unchanged `id`. A single-pattern anchor carries no `patterns`,
/// because its `id` is already its one pattern.
///
/// The second list holds `src/a, b.txt`, whose name holds `, `, the separator
/// of the joined display string. An emitter that wrote the display string
/// split on `, ` reads three members there and goes red.
///
/// HW-VER-0003 states this test's design and governs its fixture tree, and
/// this sentence binds that verification's `cited_in` edge.
#[test]
fn the_native_export_carries_the_members_of_a_list_anchor() {
    let base = fixtures_dir().join("listanchor");
    let corpus = Corpus::new(&base, "docs");
    let root = load_map(&fixtures_dir().join("listanchor.taxonomy.yml"));
    let built = Built::over(&corpus, &root);
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let profile = projections.profile("default").expect("the default profile");
    let emission = headwater_generate::export::emit(&surface, profile, Emitter::Json, None)
        .expect("the native export emits");
    let read = headwater_yaml::load(&emission.bytes).expect("the export reads back");
    let map = read.value.as_map().expect("an object");
    let graph = map
        .get("graph")
        .and_then(|node| node.value.as_map())
        .expect("a graph");

    let text = |entry: &Mapping, key: &str| -> Option<String> {
        Some(entry.get(key)?.value.as_scalar()?.text.clone())
    };
    let patterns = |entry: &Mapping| -> Option<Vec<String>> {
        Some(
            entry
                .get("patterns")?
                .value
                .as_seq()?
                .iter()
                .map(|item| item.value.as_scalar().expect("a pattern").text.clone())
                .collect(),
        )
    };
    let cases: [(&str, Option<Vec<&str>>); 4] = [
        ("src/c.rs", None),
        ("8:src/a.rs8:src/b.rs", Some(vec!["src/a.rs", "src/b.rs"])),
        (
            "12:src/a, b.txt8:src/c.rs",
            Some(vec!["src/a, b.txt", "src/c.rs"]),
        ),
        // Three members, written out of order. An emitter that writes members
        // for a list of exactly two, rather than for more than one, drops it.
        (
            "8:src/a.rs8:src/b.rs8:src/c.rs",
            Some(vec!["src/a.rs", "src/b.rs", "src/c.rs"]),
        ),
    ];

    let anchors: Vec<&Mapping> = graph
        .get("anchors")
        .and_then(|node| node.value.as_seq())
        .expect("anchors")
        .iter()
        .map(|item| item.value.as_map().expect("an anchor object"))
        .collect();
    assert_eq!(
        anchors.len(),
        cases.len(),
        "four governs entries are four anchor nodes, so the case is not vacuous"
    );
    let targets: Vec<&Mapping> = graph
        .get("edges")
        .and_then(|node| node.value.as_seq())
        .expect("edges")
        .iter()
        .filter_map(|item| item.value.as_map()?.get("target")?.value.as_map())
        .filter(|target| text(target, "bound").as_deref() == Some("anchor"))
        .collect();
    assert_eq!(targets.len(), cases.len(), "one governs edge per entry");

    for (id, members) in &cases {
        let expected: Option<Vec<String>> = members
            .as_ref()
            .map(|list| list.iter().map(|member| member.to_string()).collect());
        for (place, entries) in [("graph.anchors[]", &anchors), ("edges[].target", &targets)] {
            let entry = entries
                .iter()
                .find(|entry| text(entry, "id").as_deref() == Some(*id))
                .unwrap_or_else(|| panic!("{place} holds no entry with id `{id}`"));
            assert_eq!(
                patterns(entry),
                expected,
                "{place} `{id}` carries the wrong `patterns`"
            );
        }
    }
}

/// A filter withholds a document whole, and every edge that names it.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md)'s claim about a filtered export: it "contains no document that its
/// declared filter withholds, and no artifact inside the profile derives from
/// one". An edge into a withheld document states that the document exists and
/// what it is called, so it goes too.
#[test]
fn a_filtered_profile_withholds_a_document_and_its_edges() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let profile = projections.profile("partner").expect("the partner profile");
    let emission = headwater_generate::export::emit(&surface, profile, Emitter::Json, None)
        .expect("the filtered export emits");

    assert!(
        emission.census.nodes.accounted > 0,
        "the filter withheld nothing, so this proves nothing"
    );
    assert!(
        !emission.census.is_defective(),
        "a withholding is a loss reason, and this census did not account for one"
    );
    assert!(
        !emission.bytes.contains("GD-FIX-recovery"),
        "the withheld document reached the artifact"
    );
    assert!(
        !emission.bytes.contains("recovery.md"),
        "the path of the withheld document reached the artifact"
    );

    // The tombstone carries the rule identifier and never the document. Distribution and federation (docs/spec/distribution-and-federation.md):
    // "The rule identifier is what a reader needs to ask for access, and it is
    // all that they get."
    assert!(
        emission.bytes.contains("partner.exclude.status"),
        "the tombstone does not name the rule that withheld anything"
    );
    // And the view says out loud that it is not total.
    assert!(
        emission.bytes.contains("\"filtered\": true"),
        "a filtered view presented itself as total"
    );
    // Under `counted`, the tombstone also carries the digest of each withheld
    // identifier, so a tier that already holds the identifier can tell a
    // withheld document from a typo. The identifier itself stays out.
    assert!(
        emission
            .bytes
            .contains(&headwater_hash::digest(b"GD-FIX-recovery")),
        "the counted tombstone does not carry the digest of the withheld identifier\n{}",
        emission.bytes
    );
}

/// Under `sealed`, the view states that it is filtered and nothing else.
#[test]
fn a_sealed_grain_states_the_filtering_and_no_count() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let mut profile = projections
        .profile("partner")
        .expect("the partner profile")
        .clone();
    profile.tombstone = headwater_generate::Grain::Sealed;
    let emission = headwater_generate::export::emit(&surface, &profile, Emitter::Json, None)
        .expect("the sealed export emits");

    assert!(
        emission.bytes.contains("\"filtered\": true"),
        "a sealed view has to say that it is filtered: a reader who concludes \
         absence from silence is the harm the rule prevents"
    );
    assert!(
        !emission.bytes.contains("tombstones"),
        "a sealed view reported a tombstone"
    );
    assert!(
        !emission.bytes.contains("GD-FIX-recovery"),
        "the withheld document reached the artifact"
    );
    assert!(
        !emission
            .bytes
            .contains(&headwater_hash::digest(b"GD-FIX-recovery")),
        "a sealed view carried the digest of a withheld identifier, and under \
         `sealed` existence is the secret"
    );
}

/// The census fails a projector that dropped something with no reason.
///
/// This is the failing fixture for the rule [distribution and federation](../../../../docs/spec/distribution-and-federation.md) states: "An omission that no
/// reason covers is a projector defect, and it fails the run." It runs the
/// census against a projector that carried nothing and declared no loss, which
/// is the emitter this whole apparatus exists to catch, and then against one
/// that carried everything.
#[test]
fn the_census_fails_a_projector_that_dropped_a_node_with_no_reason() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let profile = projections.profile("default").expect("the default profile");

    let dropped = headwater_generate::export::audit(&surface, &[], &[], &[], &[]);
    assert!(
        dropped.is_defective(),
        "a projector that carried nothing and declared no loss passed the census"
    );
    assert_eq!(dropped.nodes.carried, 0);
    assert_eq!(
        dropped.unaccounted.len(),
        dropped.nodes.in_graph + dropped.edges.in_graph,
        "the census failed to name every omission"
    );

    // The same census over a projector that carried the lot. The keys are the
    // emitter's own, so this also holds the key scheme: a census that could not
    // match a carried node against a graph node would report every node missing.
    let emission = headwater_generate::export::emit(&surface, profile, Emitter::Json, None)
        .expect("the native export emits");
    assert!(
        !emission.census.is_defective(),
        "the native export failed its own census"
    );
}

/// A JSON Schema carries constraints and no instance, and it says so.
///
/// The two check families that clear [the check layer](../../../../docs/spec/check-layer.md)'s equivalence bar are here, and the
/// third construction that would not clear it is deliberately absent: the kind
/// is selected by a discriminator under `if`/`then`, never by a root `oneOf`
/// that reports an error where the native check has none.
#[test]
fn the_schema_export_carries_constraints_and_accounts_for_every_instance() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let profile = projections.profile("default").expect("the default profile");
    let emission = headwater_generate::export::emit(&surface, profile, Emitter::JsonSchema, None)
        .expect("the schema emits");

    assert_eq!(
        emission.census.nodes.carried, 0,
        "a JSON Schema carried an instance"
    );
    assert_eq!(
        emission.census.nodes.accounted, emission.census.nodes.in_graph,
        "a node of the corpus fell outside both the output and the loss set"
    );
    assert_eq!(
        emission.census.edges.accounted, emission.census.edges.in_graph,
        "an edge fell outside both the output and the loss set"
    );
    assert!(!emission.census.is_defective());

    assert!(
        !emission.bytes.contains("\"oneOf\""),
        "a root `oneOf` reports an error where the native check has none, because an \
         abstract kind and the kind that descends from it accept the same front matter"
    );
    let read = headwater_yaml::load(&emission.bytes).expect("the schema reads back");
    let map = read.value.as_map().expect("an object");
    let defs = map
        .get("$defs")
        .and_then(|node| node.value.as_map())
        .expect("definitions");
    let decision = defs
        .get("decision")
        .and_then(|node| node.value.as_map())
        .expect("a definition for `decision`");
    let required: Vec<String> = decision
        .get("required")
        .and_then(|node| node.value.as_seq())
        .expect("required")
        .iter()
        .filter_map(|item| item.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .collect();
    for facet in surface.shape().required_facets("decision") {
        assert!(
            required.contains(&facet),
            "the schema does not require `{facet}`, and the native check does"
        );
    }
    // A facet with a declared value set becomes an enum over exactly that set,
    // under a guard that admits a mapping and reads a list item by item, and a
    // facet with none gets no constraint. A `type: string` here would be the emitter inventing a rule
    // the native check does not enforce, and a bare `enum` would be the emitter
    // enforcing one harder than the check does: `facet.value.not_permitted`
    // declines a value it cannot read as a scalar, and the guard is what makes
    // the two agree. The differential owns that argument
    // (`tests/differential.rs`); this line only holds the shape.
    let properties = decision
        .get("properties")
        .and_then(|node| node.value.as_map())
        .expect("properties");
    let status = properties
        .get("status")
        .and_then(|node| node.value.as_map())
        .expect("the status property");
    let guarded = status
        .get("anyOf")
        .and_then(|node| node.value.as_seq())
        .expect("the guard on a value set");
    // Three branches since #1873: a mapping, a list whose every scalar item is
    // enumerated, and a scalar enumerated.
    assert_eq!(guarded.len(), 3, "the guard is not a three-branch choice");
    assert!(
        guarded[2]
            .value
            .as_map()
            .and_then(|branch| branch.get("enum"))
            .is_some(),
        "an enum facet lost its values"
    );
    assert!(
        guarded[1]
            .value
            .as_map()
            .and_then(|branch| branch.get("items"))
            .is_some(),
        "a list of an enum facet is no longer read item by item"
    );
    let since = properties
        .get("status_since")
        .and_then(|node| node.value.as_map())
        .expect("the status_since property");
    assert_eq!(
        since.len(),
        0,
        "the schema invented a constraint for a facet whose type no declaration states"
    );
}

/// An emitter this release does not build reports the consumer it waits on.
///
/// Q13 stages six emitters and puts every one after the second behind a named
/// external consumer. None exists, so five of the seven targets parse and emit
/// nothing, and the message says which and why. An empty artifact would be a
/// worse answer than a refusal.
///
/// The first two assertions below are substrings, so they hold that the refusal
/// happens and names its emitter, and hold nothing about the wording.
/// `docs/spec/taxonomy-model.md` quotes that wording verbatim, and
/// `tests/taxonomy_model_emitters.rs` is what compares the two byte for byte. Reword
/// the message and this case stays green; that one reddens.
///
/// The third assertion is the one that fires on a change to this engine rather
/// than to the document. The refusal names the emitters that ship, and a third
/// emitter marked built and left out of that sentence makes the sentence false
/// in the engine and in [the taxonomy model](../../../../docs/spec/taxonomy-model.md) at once — which is the state a comparison
/// between the two cannot see, because both sides are wrong in the same words.
#[test]
fn an_unbuilt_emitter_refuses_and_says_what_it_waits_on() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let profile = projections.profile("default").expect("the default profile");
    for emitter in Emitter::ALL {
        let outcome = headwater_generate::export::emit(&surface, profile, emitter, None);
        match emitter.is_built() {
            true => assert!(
                outcome.is_ok(),
                "{} is built and did not emit",
                emitter.name()
            ),
            false => {
                let reason = outcome.expect_err("an unbuilt emitter refuses").reason();
                assert!(
                    reason.contains(emitter.name()) && reason.contains("consumer"),
                    "{} refused without naming what it waits on",
                    emitter.name()
                );
                for shipped in Emitter::ALL.into_iter().filter(|one| one.is_built()) {
                    assert!(
                        reason.contains(&format!("`{}`", shipped.name())),
                        "the refusal for {} says which emitters ship and does not name {}, which \
                         this engine builds. The sentence is quoted in \
                         docs/spec/taxonomy-model.md, so a list that goes stale takes that \
                         document with it:\n{reason}",
                        emitter.name(),
                        shipped.name()
                    );
                }
            }
        }
    }
}

/// An exporter that cannot evaluate its filter emits nothing.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md), on principle 7 read for an exporter: "It never emits an unfiltered
/// artifact, and it never emits a partly filtered one." A clause over a facet
/// that the taxonomy does not declare withholds nothing at all, so the failure
/// it produces is the one an export may not have.
#[test]
fn a_filter_over_a_facet_that_does_not_exist_emits_nothing() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let mut profile = projections
        .profile("partner")
        .expect("the partner profile")
        .clone();
    profile.filter.exclude = vec![headwater_generate::Clause {
        facet: "confidentiality".to_string(),
        values: vec!["internal".to_string()],
    }];
    let outcome = headwater_generate::export::emit(&surface, &profile, Emitter::Json, None);
    let reason = outcome
        .expect_err("an unevaluable filter emits nothing")
        .reason();
    assert!(
        reason.contains("confidentiality"),
        "the refusal does not name the clause that could not be evaluated"
    );
}

/// One audience has one filter, and two entries that disagree are refused.
///
/// The confluence rule of [`headwater_generate::profile`]. Without it one of the
/// two filters wins, the winner is whichever the reader reached last, and the
/// artifact that lost carries more than the profile permits.
#[test]
fn two_entries_of_one_profile_may_not_declare_two_filters() {
    let source = "\
projections:
  - kind: graph_export
    profile: partner
    output: exports/one.json
    filter: {exclude: {status: [draft]}}
  - kind: graph_export
    profile: partner
    output: exports/two.json
    filter: {exclude: {status: [superseded]}}
";
    let root = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let errors = Projections::read(&root).expect_err("two filters for one audience are refused");
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("one filter")),
        "the refusal does not say why: {errors:?}"
    );
}

/// A `graph_export` declared the way `.headwater/overlay.yml` declares one —
/// one profile, no filter, no `format` — held to regeneration through
/// `plan()`, `write()` and `check()`, the same functions `generate` and
/// `generate --check` call.
///
/// The two tests above call `export::emit()` directly against a hand-built
/// `Profile`, so neither one reaches `plan()`'s `Kind::GraphExport` arm. This
/// one does, over the crate's own `fixture_tree()`: it fails before the file
/// exists, fails after a hand edit that strips the marker, fails after a
/// deletion, and passes again once `write()` regenerates it — the four
/// branches the issue's own "generate fixture suite covers the new emitter"
/// bar names.
#[test]
fn a_declared_graph_export_is_held_to_regeneration() {
    let (built, _root) = fixture_tree();
    let surface = built.surface();
    let source = "\
projections:
  - kind: graph_export
    profile: site
    output: exports/site.json
";
    let root = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let projections = Projections::read(&root).expect("the projections read");
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let output = plan
        .outputs
        .iter()
        .find(|output| output.path == "exports/site.json")
        .expect("the declaration produced an output");
    assert_eq!(output.kind, Kind::GraphExport);
    // A declaration that states no `committed` leaves the descriptor's export
    // row as it was before the member existed.
    let described = plan
        .outputs
        .iter()
        .find(|output| output.path == descriptor::PATH)
        .expect("the plan writes the descriptor");
    assert!(
        described.bytes.contains("\"exports\"") && !described.bytes.contains("\"committed\""),
        "a committed export's row carries a `committed` member:\n{}",
        described.bytes
    );

    // (a) before the file exists, the plan's own check would write it.
    let tree = empty_tree("graph-export-missing");
    let missing = check(&tree, &plan);
    assert!(
        missing.has_errors(),
        "an ungenerated graph_export has to fail the gate before it is ever written"
    );

    let first = write(&tree, &plan);
    assert!(
        !first.has_errors(),
        "the first write failed: {}",
        first.render(ColorMode::Plain)
    );
    let bytes_after_write =
        std::fs::read_to_string(tree.join("exports/site.json")).expect("it was written");
    let clean = check(&tree, &plan);
    assert!(
        !clean.has_errors(),
        "a fresh write does not satisfy its own check: {}",
        clean.render(ColorMode::Plain)
    );

    // (b) a hand edit strips the marker, and the gate has to catch it.
    std::fs::write(tree.join("exports/site.json"), "{\"tampered\": true}\n")
        .expect("the hand edit");
    let tampered = check(&tree, &plan);
    assert!(
        tampered.has_errors(),
        "a hand-edited graph_export with no marker has to fail the gate"
    );

    // (c) a deletion is the same failure the missing-file case above is.
    std::fs::remove_file(tree.join("exports/site.json")).expect("the deletion");
    let deleted = check(&tree, &plan);
    assert!(
        deleted.has_errors(),
        "a deleted graph_export has to fail the gate"
    );

    // (d) regeneration restores byte-identical output and a clean check.
    let second = write(&tree, &plan);
    assert!(
        !second.has_errors(),
        "regeneration failed: {}",
        second.render(ColorMode::Plain)
    );
    let bytes_after_regen =
        std::fs::read_to_string(tree.join("exports/site.json")).expect("it is there again");
    assert_eq!(
        bytes_after_write, bytes_after_regen,
        "regeneration did not restore byte-identical output"
    );
    let restored = check(&tree, &plan);
    assert!(
        !restored.has_errors(),
        "check does not pass again after regeneration: {}",
        restored.render(ColorMode::Plain)
    );
}

/// A `graph_export` declared `committed: false` is built at publish time by
/// `headwater export`, and the tree does not hold it
/// ([#1261](https://github.com/headwater-ai/headwater/issues/1261)).
///
/// The gate must neither require the file nor compare a copy that a local
/// export left behind. `generate` must not write it, and `headwater export`
/// must still write it, because that is the publish step. A marked copy at the
/// declared path is claimed by the plan, so the orphan rule does not report
/// it. The committed twin of this case is
/// `a_declared_graph_export_is_held_to_regeneration` above, which fails on the
/// same absent file and the same stale copy.
#[test]
fn a_graph_export_declared_uncommitted_is_neither_required_nor_compared() {
    const AT: &str = "generate/exports/site.json";
    let source = "\
projections:
  - kind: graph_export
    profile: site
    output: generate/exports/site.json
    committed: false
";
    let declared = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let projections = Projections::read(&declared).expect("the projections read");

    // A copy of the fixture corpus, so that a file written at the declared
    // path is inside the corpus root and the census walks it.
    let tree = empty_tree("graph-export-uncommitted");
    copy_tree(&fixtures_dir().join("generate"), &tree.join("generate"));
    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    let planned = |built: &Built| {
        plan(
            &built.surface(),
            &built.census,
            &projections,
            &fixture_identity(),
            &Runs::default(),
            headwater_verbs::VERBS,
        )
    };
    let verdict = |report: &Report| {
        report
            .wrote
            .iter()
            .find(|wrote| wrote.path == AT)
            .map(|wrote| wrote.verdict.clone())
    };
    let before = Built::over(&Corpus::new(&tree, "generate"), &root);
    let first = planned(&before);
    assert!(
        first.outputs.iter().any(|output| output.path == AT),
        "the plan does not claim the uncommitted path, so the orphan rule would report a \
         local export"
    );
    // The descriptor tells a cold reader that the bytes are not in the tree.
    let descriptor = |plan: &Plan| {
        plan.outputs
            .iter()
            .find(|output| output.path == descriptor::PATH)
            .map(|output| output.bytes.clone())
            .expect("the plan writes the descriptor")
    };
    assert!(
        descriptor(&first).contains("\"committed\": false"),
        "the descriptor's export row does not say the export is built at publish time:\n{}",
        descriptor(&first)
    );

    // (c) `generate` writes every other output and not this one.
    let generated = write(&tree, &first);
    assert!(
        !generated.has_errors(),
        "{}",
        generated.render(ColorMode::Plain)
    );
    assert!(
        !tree.join(AT).exists(),
        "`generate` wrote a graph_export declared as built at publish time"
    );
    assert_eq!(verdict(&generated), Some(Verdict::Uncommitted));

    // (a) The file is absent, and the gate does not require it.
    let absent = check(&tree, &first);
    assert!(
        !absent.has_errors(),
        "an uncommitted graph_export is required by the gate: {}",
        absent.render(ColorMode::Plain)
    );
    assert_eq!(verdict(&absent), Some(Verdict::Uncommitted));
    assert!(
        absent.render(ColorMode::Plain).contains("headwater export"),
        "the report does not say where the file is built: {}",
        absent.render(ColorMode::Plain)
    );

    // (d) `headwater export` writes it, because that is the publish step.
    let exported = headwater_generate::export_plan(
        &before.surface(),
        &projections,
        None,
        None,
        &headwater_generate::export::Source::unstated(),
    )
    .expect("the export plan");
    let published = publish(&tree, &exported);
    assert!(
        !published.has_errors(),
        "{}",
        published.render(ColorMode::Plain)
    );
    assert_eq!(verdict(&published), Some(Verdict::Written));
    let bytes = std::fs::read_to_string(tree.join(AT)).expect("`headwater export` wrote it");

    // (b) A marked copy that no longer matches is not compared, and nothing
    // reports it orphaned. The census reads the marker on a JSON file, so the
    // copy is a `generated` row the orphan rule sees (#1344). The plan claims
    // the path (asserted above), and that claim is what keeps it unreported.
    std::fs::write(tree.join(AT), format!("{bytes}\n")).expect("the stale copy");
    let after = Built::over(&Corpus::new(&tree, "generate"), &root);
    let second = planned(&after);
    assert!(
        second.orphaned.iter().all(|orphaned| orphaned.path != AT),
        "a local export is reported orphaned: {:?}",
        second.orphaned
    );
    // The census moved, so the committed outputs are written again first, and
    // `generate` leaves the stale copy as it found it.
    let rewritten = write(&tree, &second);
    assert!(
        !rewritten.has_errors(),
        "{}",
        rewritten.render(ColorMode::Plain)
    );
    assert_eq!(
        std::fs::read_to_string(tree.join(AT)).expect("the stale copy is there"),
        format!("{bytes}\n"),
        "`generate` touched a local copy of an uncommitted graph_export"
    );
    let stale = check(&tree, &second);
    assert!(
        !stale.has_errors(),
        "a stale local copy of an uncommitted graph_export fails the gate: {}",
        stale.render(ColorMode::Plain)
    );
    let exported = headwater_generate::export_plan(
        &after.surface(),
        &projections,
        None,
        None,
        &headwater_generate::export::Source::unstated(),
    )
    .expect("the export plan");
    let export_check = check(&tree, &exported);
    assert!(
        !export_check.has_errors(),
        "`headwater export --check` compares an uncommitted graph_export: {}",
        export_check.render(ColorMode::Plain)
    );
}

/// A graph export is JSON, and its declared path can sit inside the corpus
/// root. When the declaration moves or goes away, the file it wrote stays in
/// the tree with the marker on it, and nothing writes it any more. That is the
/// orphan that
/// [projections and export](../../../../docs/subsystems/projections-and-export.md)
/// names: "a file from a declaration that was removed or moved". It is
/// reported in JSON as it is in Markdown (#1344). An unmarked JSON file beside it is an authored data file, and it
/// stays unreported.
#[test]
fn a_graph_export_left_behind_by_a_repointed_declaration_is_orphaned() {
    const AT: &str = "generate/exports/site.json";
    const DATA: &str = "generate/data.json";
    let projections_of = |source: &str| {
        let declared = headwater_yaml::load(source)
            .expect("it loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone();
        Projections::read(&declared).expect("the projections read")
    };
    let declared = projections_of(
        "\
projections:
  - kind: graph_export
    profile: site
    output: generate/exports/site.json
",
    );
    let repointed = projections_of(
        "\
projections:
  - kind: graph_export
    profile: site
    output: generate/exports/moved.json
",
    );
    let removed = projections_of("projections: []\n");

    let tree = empty_tree("graph-export-left-behind");
    copy_tree(&fixtures_dir().join("generate"), &tree.join("generate"));
    std::fs::write(tree.join(DATA), "{\n  \"authored\": true\n}\n").expect("the data file");
    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    let planned = |built: &Built, projections: &Projections| {
        plan(
            &built.surface(),
            &built.census,
            projections,
            &fixture_identity(),
            &Runs::default(),
            headwater_verbs::VERBS,
        )
    };

    // The declaration writes the export inside the corpus root.
    let before = Built::over(&Corpus::new(&tree, "generate"), &root);
    let first = planned(&before, &declared);
    let generated = write(&tree, &first);
    assert!(
        !generated.has_errors(),
        "{}",
        generated.render(ColorMode::Plain)
    );
    let bytes = std::fs::read_to_string(tree.join(AT)).expect("`generate` wrote the export");
    assert!(
        bytes.contains("\"headwater:generated\""),
        "the export carries no marker, so this test proves nothing:\n{bytes}"
    );

    let after = Built::over(&Corpus::new(&tree, "generate"), &root);
    for (arm, projections) in [("repointed", &repointed), ("removed", &removed)] {
        let stale = planned(&after, projections);
        let claimed: Vec<(&str, Option<&str>)> = stale
            .orphaned
            .iter()
            .map(|orphaned| (orphaned.path.as_str(), orphaned.kind.as_deref()))
            .collect();
        assert_eq!(
            claimed,
            vec![(AT, Some("graph_export"))],
            "{arm}: the export left behind is not the one orphan, or the unmarked {DATA} is one"
        );
        // No declaration can write the old path, so the claim test reaches
        // the same file without the plan (HW-OBL-0038).
        assert_sound(&after.surface(), &after.census, projections, &stale);
        let unclaimed =
            headwater_generate::unclaimed::unclaimed(&after.surface(), &after.census, projections);
        assert_eq!(
            unclaimed,
            vec![headwater_generate::unclaimed::Unclaimed {
                path: AT.to_string(),
                kind: Some("graph_export".to_string()),
            }],
            "{arm}: the export left behind is not the one unclaimed file"
        );
        assert!(
            check(&tree, &stale).has_errors(),
            "{arm}: `generate --check` passes a graph export that nothing writes"
        );
    }
}

/// `committed: false` is read on three kinds: a `graph_export`, a
/// `shelf_index` and a `site_nav` (HW-DR-0154). Every other kind is read in the
/// tree, so an absent file there breaks a reader, and a `verb_index` is one.
#[test]
fn committed_false_is_taken_by_a_shelf_index_and_a_navigation_and_refused_on_a_verb_index() {
    let read = |source: &str| {
        let root = headwater_yaml::load(source)
            .expect("it loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone();
        Projections::read(&root)
    };
    for (kind, extra) in [("shelf_index", "    for: [decisions]\n"), ("site_nav", "")] {
        let source = format!(
            "projections:\n  - kind: {kind}\n{extra}    output: generate/out.{}\n    committed: false\n",
            match kind {
                "site_nav" => "yml",
                _ => "md",
            }
        );
        let projections = read(&source)
            .unwrap_or_else(|errors| panic!("a {kind} takes `committed: false`: {errors:?}"));
        assert!(
            projections
                .declared
                .iter()
                .all(|declaration| !declaration.committed),
            "the {kind} declaration reads as uncommitted"
        );
    }
    let errors = read(
        "projections:\n  - kind: verb_index\n    output: generate/verbs.md\n    committed: false\n",
    )
    .expect_err("an uncommitted verb index is refused");
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("verb_index")
                && error.message.contains("graph_export")
                && error.message.contains("shelf_index")
                && error.message.contains("site_nav")),
        "the refusal does not name the kind and the three kinds that take the member: {errors:?}"
    );
}

/// A shelf index and a site navigation declared `committed: false`
/// (HW-DR-0154, #2328).
///
/// The tree holds a pointer page at the index's path, whose bytes name no
/// document, so adding a document to the shelf leaves `generate --check` green
/// with nothing regenerated: that is what lets two pull requests that each add
/// the next document merge. The tree holds no navigation. `headwater export
/// --into` builds both in full under another directory, with the marker that
/// says no gate compares them, and the navigation there links the index.
#[test]
fn an_uncommitted_shelf_index_keeps_a_pointer_page_and_the_lists_are_built_at_publish() {
    const INDEX: &str = "generate/decisions/README.md";
    const NAV: &str = "generate/nav.yml";
    let source = "\
projections:
  - kind: shelf_index
    for: [decisions]
    output: generate/decisions/README.md
    committed: false
  - kind: site_nav
    output: generate/nav.yml
    committed: false
";
    let declared = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let projections = Projections::read(&declared).expect("the projections read");
    let tree = empty_tree("shelf-index-uncommitted");
    copy_tree(&fixtures_dir().join("generate"), &tree.join("generate"));
    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    let planned = |built: &Built| {
        plan(
            &built.surface(),
            &built.census,
            &projections,
            &fixture_identity(),
            &Runs::default(),
            headwater_verbs::VERBS,
        )
    };
    let before = Built::over(&Corpus::new(&tree, "generate"), &root);
    let first = planned(&before);
    let written = write(&tree, &first);
    assert!(
        !written.has_errors(),
        "{}",
        written.render(ColorMode::Plain)
    );
    let pointer = std::fs::read_to_string(tree.join(INDEX)).expect("`generate` writes a page");
    assert!(
        pointer.starts_with("<!-- headwater:generated shelf_index.")
            && !pointer.contains("0001-store-the-graph")
            && pointer.contains("headwater export --into"),
        "the page in the tree is a pointer that names no document and says how to build \
         the list:\n{pointer}"
    );
    assert!(
        !tree.join(NAV).exists(),
        "`generate` wrote a navigation declared `committed: false`"
    );

    // A third decision, and nothing regenerated: the gate still passes.
    std::fs::write(
        tree.join("generate/decisions/0003-a-third.md"),
        std::fs::read_to_string(tree.join("generate/decisions/0002-rebuild-the-graph.md"))
            .expect("a decision reads")
            .replace("0002", "0003"),
    )
    .expect("a third decision writes");
    let after = Built::over(&Corpus::new(&tree, "generate"), &root);
    let second = planned(&after);
    let held = check(&tree, &second);
    assert!(
        !held.has_errors(),
        "a new document moved the pointer page, so two branches would conflict on it: {}",
        held.render(ColorMode::Plain)
    );

    // The publish step writes the full lists under another directory, and
    // nothing in the tree.
    let site = empty_tree("shelf-index-uncommitted-site");
    let built = headwater_generate::published(&second, &Plan::default());
    assert!(
        !built.outputs.is_empty() && built.outputs.iter().all(|output| !output.committed),
        "the publish plan holds a committed output, which the tree already holds: {:?}",
        built
            .outputs
            .iter()
            .map(|output| (&output.path, output.committed))
            .collect::<Vec<_>>()
    );
    let published = publish(&site, &built);
    assert!(
        !published.has_errors(),
        "{}",
        published.render(ColorMode::Plain)
    );
    let full = std::fs::read_to_string(site.join(INDEX)).expect("the full index is built");
    assert!(
        full.contains("(0001-store-the-graph.md)") && full.contains("(0003-a-third.md)"),
        "the full index lists every decision:\n{full}"
    );
    assert!(
        headwater_mark::built_at_publish(INDEX, &full),
        "the full index says it is built at publish time:\n{full}"
    );
    let nav = std::fs::read_to_string(site.join(NAV)).expect("the navigation is built");
    assert!(
        nav.matches("decisions/README.md").count() == 1
            && headwater_mark::built_at_publish(NAV, &nav),
        "the navigation links the index once, though the plan holds two outputs at its path, \
         and says it is built at publish time:\n{nav}"
    );
    assert_eq!(
        std::fs::read_to_string(tree.join(INDEX)).expect("the pointer is there"),
        pointer,
        "the publish step wrote over the pointer page in the tree"
    );
}

/// An identity makes a shelf index a document of the corpus, which is read in
/// the tree, so it does not combine with `committed: false`, and the plan says
/// so rather than writing a pointer page with no front matter.
#[test]
fn an_uncommitted_shelf_index_with_an_identity_is_not_written() {
    let source = "\
projections:
  - kind: shelf_index
    for: [decisions]
    output: generate/decisions/README.md
    committed: false
    identity: {id: GD-FIX-index, kind: guide}
";
    let declared = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let projections = Projections::read(&declared).expect("the projections read");
    let tree = empty_tree("shelf-index-uncommitted-identity");
    copy_tree(&fixtures_dir().join("generate"), &tree.join("generate"));
    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    let built = Built::over(&Corpus::new(&tree, "generate"), &root);
    let planned = plan(
        &built.surface(),
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    assert!(
        planned
            .outputs
            .iter()
            .all(|output| output.kind != Kind::ShelfIndex),
        "an uncommitted index with an identity was planned"
    );
    assert!(
        planned.unwritten.iter().any(|unwritten| unwritten
            .reason
            .contains("`committed: false` and an `identity`")),
        "the plan does not say why: {:?}",
        planned.unwritten
    );
}

/// Each kind writes its own content format whatever the extension, and the
/// census reads the marker by the extension. A graph export is JSON, so at a
/// `.yml` or `.md` path its marker is a member that the census does not read
/// there, and a copy left behind would be an orphan nothing reports (#1344).
/// So `generate` refuses to write an output that the census would not read
/// back as generated, and it writes the one at `.json`.
#[test]
fn an_output_whose_marker_the_census_would_not_read_is_not_written() {
    const YML: &str = "generate/exports/g.yml";
    const MD: &str = "generate/exports/g.md";
    const JSON: &str = "generate/exports/g.json";
    let source = "\
projections:
  - kind: graph_export
    profile: site
    output: generate/exports/g.yml
  - kind: graph_export
    profile: site
    output: generate/exports/g.md
  - kind: graph_export
    profile: site
    output: generate/exports/g.json
";
    let declared = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let projections = Projections::read(&declared).expect("the extensions are all admitted");
    let tree = empty_tree("output-the-census-would-not-read");
    copy_tree(&fixtures_dir().join("generate"), &tree.join("generate"));
    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    let built = Built::over(&Corpus::new(&tree, "generate"), &root);
    let planned = plan(
        &built.surface(),
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let report = write(&tree, &planned);
    let verdict = |at: &str| {
        report
            .wrote
            .iter()
            .find(|wrote| wrote.path == at)
            .map(|wrote| wrote.verdict.clone())
            .expect("the output is reported")
    };
    for at in [YML, MD] {
        assert!(
            verdict(at).is_error(),
            "{at}: an output the census would not read is not an error: {}",
            report.render(ColorMode::Plain)
        );
        assert!(!tree.join(at).exists(), "{at} was written");
    }
    // The `.json` output is one this run could write, and the two above refuse
    // the run before its first write, so it is withheld and not written
    // (#1466). The withholding is not an error by itself.
    assert_eq!(
        verdict(JSON),
        Verdict::Withheld,
        "{}",
        report.render(ColorMode::Plain)
    );
    assert!(!verdict(JSON).is_error());
    assert!(
        !tree.join(JSON).exists(),
        "a run that refused still wrote the export at `.json`"
    );
    assert!(
        report.render(ColorMode::Plain).contains("census"),
        "the report does not say why: {}",
        report.render(ColorMode::Plain)
    );
    let check = check(&tree, &planned);
    assert!(
        check.has_errors(),
        "`generate --check` passes an output the census would not read"
    );
}

/// Every output the fixture corpus declares is one the census reads back as
/// generated, whatever its kind. This is the property the orphan rule needs of
/// every emitter (#1344).
#[test]
fn every_output_the_fixture_writes_is_censused_as_generated() {
    let tree = empty_tree("every-output-censused");
    copy_tree(&fixtures_dir().join("generate"), &tree.join("generate"));
    let root = load_map(&fixtures_dir().join("generate.taxonomy.yml"));
    let projections = Projections::read(&root).expect("the fixture's projections read");
    let built = Built::over(&Corpus::new(&tree, "generate"), &root);
    let planned = plan(
        &built.surface(),
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let report = write(&tree, &planned);
    assert!(!report.has_errors(), "{}", report.render(ColorMode::Plain));
    let after = Built::over(&Corpus::new(&tree, "generate"), &root);
    let inside: Vec<&str> = planned
        .outputs
        .iter()
        .filter(|output| output.committed && output.path.starts_with("generate/"))
        .map(|output| output.path.as_str())
        .collect();
    assert!(
        !inside.is_empty(),
        "no output lands inside the corpus root, so this proves nothing"
    );
    for path in inside {
        let row = after
            .census
            .rows
            .iter()
            .find(|row| row.path == path)
            .unwrap_or_else(|| panic!("{path} is not censused"));
        assert!(
            matches!(
                row.outcome,
                headwater_census::census::Outcome::Generated { .. }
            ),
            "{path} is written and censused as {:?}",
            row.outcome
        );
    }
}

/// The census reads the marker only in a format a projection writes, which
/// `headwater_mark::marks_format` names. A projection declared at any other
/// extension would write a marked file that the census reads as not a
/// document, and a copy left behind by a repointed declaration would then be
/// an orphan that nothing reports (#1344). So the declaration is refused.
#[test]
fn a_projection_output_in_a_format_the_census_does_not_read_is_refused() {
    let source = "\
projections:
  - kind: site_nav
    output: docs/nav.txt
  - kind: graph_export
    profile: site
    output: docs/exports/graph.JSON
  - kind: graph_export
    profile: site
    output: docs/exports/graph.json
";
    let root = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let errors = Projections::read(&root).expect_err("an output the census cannot read is refused");
    let refused: Vec<&str> = [
        "docs/nav.txt",
        "docs/exports/graph.JSON",
        "docs/exports/graph.json",
    ]
    .into_iter()
    .filter(|path| errors.iter().any(|error| error.message.contains(path)))
    .collect();
    assert_eq!(
        refused,
        vec!["docs/nav.txt", "docs/exports/graph.JSON"],
        "the refusal names each output outside the census's formats, and no other: {errors:?}"
    );
    assert!(
        errors.iter().all(|error| error.message.contains(".json")),
        "the refusal does not name the formats that are accepted: {errors:?}"
    );
}

/// The meta-schema refuses a `committed` that is not a boolean over the
/// sources, and the reader refuses it over a lock, so a word that reads as a
/// no is never taken for the default.
#[test]
fn committed_that_is_not_a_boolean_is_refused() {
    let source = "\
projections:
  - kind: graph_export
    output: exports/site.json
    committed: \"no\"
";
    let root = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let errors = Projections::read(&root).expect_err("a word in place of a boolean is refused");
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("committed")),
        "the refusal does not name the member: {errors:?}"
    );
}

/// A `site_nav` declared the way `.headwater/overlay.yml` declares one — no
/// `for`, no `filter` — held to regeneration through `plan()`, `write()` and
/// `check()`. The direct analog of `a_declared_graph_export_is_held_to_
/// regeneration` above, over the same four branches.
///
/// It also parses the emitted bytes with `saphyr`, a YAML parser this engine
/// did not write, rather than trusting the bytes by eye, and checks the
/// `nav` sequence's order against the documents' paths directly, which is the
/// order `site_nav.rs` sorts them into, read back through a second
/// implementation.
#[test]
fn a_declared_site_nav_is_held_to_regeneration() {
    let (built, _root) = fixture_tree();
    let surface = built.surface();
    let source = "\
projections:
  - kind: site_nav
    output: nav.yml
";
    let root = headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let projections = Projections::read(&root).expect("the projections read");
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    let output = plan
        .outputs
        .iter()
        .find(|output| output.path == "nav.yml")
        .expect("the declaration produced an output");
    assert_eq!(output.kind, Kind::SiteNav);

    // (a) before the file exists, the plan's own check would write it.
    let tree = empty_tree("site-nav-missing");
    let missing = check(&tree, &plan);
    assert!(
        missing.has_errors(),
        "an ungenerated site_nav has to fail the gate before it is ever written"
    );

    let first = write(&tree, &plan);
    assert!(
        !first.has_errors(),
        "the first write failed: {}",
        first.render(ColorMode::Plain)
    );
    let bytes_after_write = std::fs::read_to_string(tree.join("nav.yml")).expect("it was written");
    let clean = check(&tree, &plan);
    assert!(
        !clean.has_errors(),
        "a fresh write does not satisfy its own check: {}",
        clean.render(ColorMode::Plain)
    );

    // (b) a hand edit strips the marker, and the gate has to catch it.
    std::fs::write(tree.join("nav.yml"), "nav: []\n").expect("the hand edit");
    let tampered = check(&tree, &plan);
    assert!(
        tampered.has_errors(),
        "a hand-edited site_nav with no marker has to fail the gate"
    );

    // (c) a deletion is the same failure the missing-file case above is.
    std::fs::remove_file(tree.join("nav.yml")).expect("the deletion");
    let deleted = check(&tree, &plan);
    assert!(
        deleted.has_errors(),
        "a deleted site_nav has to fail the gate"
    );

    // (d) regeneration restores byte-identical output and a clean check.
    let second = write(&tree, &plan);
    assert!(
        !second.has_errors(),
        "regeneration failed: {}",
        second.render(ColorMode::Plain)
    );
    let bytes_after_regen =
        std::fs::read_to_string(tree.join("nav.yml")).expect("it is there again");
    assert_eq!(
        bytes_after_write, bytes_after_regen,
        "regeneration did not restore byte-identical output"
    );
    let restored = check(&tree, &plan);
    assert!(
        !restored.has_errors(),
        "check does not pass again after regeneration: {}",
        restored.render(ColorMode::Plain)
    );

    // Stronger than eyeballing: an independent parser, and the order checked
    // against path order rather than assumed.
    let docs =
        YamlOwned::load_from_str(&bytes_after_write).expect("the emitted file is valid YAML");
    let doc = docs.first().expect("one YAML document");
    let nav = doc
        .as_mapping_get("nav")
        .expect("a top-level `nav` key")
        .as_sequence()
        .expect("`nav` is a sequence");

    // `decisions` and `guides` both hold a document; `archive` holds none and
    // is left out, so `nav` covers exactly two of the fixture tree's three
    // shelves.
    assert_eq!(nav.len(), 2, "an empty shelf should not appear in `nav`");

    for group in nav {
        let mapping = group
            .as_mapping()
            .expect("each nav entry is a one-key mapping");
        let (shelf_key, entries) = mapping.iter().next().expect("exactly one key");
        let shelf_name = shelf_key.as_str().expect("the shelf name is a string");

        let on_shelf: Vec<_> = surface
            .documents()
            .into_iter()
            .filter(|document| {
                matches!(
                    shelf_for(document.path, surface.taxonomy()),
                    ShelfMatch::Matched { shelf, .. } if shelf.name == shelf_name
                )
            })
            .collect();
        let mut expected: Vec<_> = on_shelf
            .iter()
            .map(|document| surface.pointer(document))
            .collect();
        expected.sort_by(|a, b| a.path.cmp(&b.path));

        let entries = entries
            .as_sequence()
            .expect("the shelf's entries are a sequence");
        assert_eq!(
            entries.len(),
            expected.len(),
            "{shelf_name} has the wrong number of entries"
        );
        for (entry, pointer) in entries.iter().zip(&expected) {
            let entry_map = entry.as_mapping().expect("each entry is a one-key mapping");
            let (_, path_value) = entry_map.iter().next().expect("exactly one key");
            let path = path_value.as_str().expect("the path is a string");
            // MkDocs resolves a `nav:` path against `docs_dir`, and `docs_dir`
            // is the corpus root, so the entry names the document from the
            // root rather than from the repository. `fixture_identity` roots
            // this corpus at `generate`, and the prefix is stripped here by
            // hand rather than through the emitter's own helper, so that the
            // test states the expected form instead of restating the
            // transform.
            let expected_path = pointer
                .path
                .strip_prefix("generate/")
                .expect("every fixture document sits under the fixture corpus root");
            assert_eq!(
                path, expected_path,
                "{shelf_name}'s order is not path order"
            );
        }
    }
}

/// The same nav, over a corpus that also declares a shelf index — the case
/// [#528](https://github.com/headwater-ai/headwater/issues/528) is about.
///
/// A generated index carries no front matter, holds no identifier and is no
/// node of the graph, so the emitter above could never list one and ten served
/// pages sat outside the navigation of this repository's own site. This case
/// is the sibling of `a_declared_site_nav_is_held_to_regeneration` and differs
/// from it in exactly one input: the source declares a `shelf_index` beside the
/// `site_nav`. That one is deliberately left declaring a `site_nav` alone, so
/// the pair states both halves of the rule — a group whose shelf has an index
/// opens with it, and a group whose shelf has none still lists documents only.
///
/// `archive` is declared for the index and holds no document, so it produces
/// neither an index nor a group: a shelf with no group gets no index entry.
///
/// **The nav is declared above the index, and that is not cosmetic.** The
/// emitter reads the plan's other outputs, so `plan()` runs every `site_nav`
/// in a second pass after every other declaration rather than in its own turn.
/// `.headwater/overlay.yml` declares `site_nav` last, so a case written in
/// that order passes whether the second pass is there or not — reverting it
/// left all 70 cases of this crate green. Only a nav declared *above* the
/// index it lists separates the two. The case asserts the property as well as
/// the arrangement: two sources differing only in declaration order emit the
/// same bytes.
#[test]
fn a_site_nav_opens_each_group_with_that_shelf_s_generated_index() {
    let (built, _root) = fixture_tree();
    let surface = built.surface();
    // Written with explicit newlines rather than a `"\` continuation, because
    // that form strips the leading whitespace of every line it continues onto
    // and a YAML sequence item needs its indentation.
    let index = concat!(
        "  - kind: shelf_index\n",
        "    for: [decisions, guides, archive]\n",
        "    output: \"{shelf}/README.md\"\n",
    );
    let nav = concat!("  - kind: site_nav\n", "    output: nav.yml\n");
    let build = |source: String| {
        let root = headwater_yaml::load(&source)
            .expect("it loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone();
        let projections = Projections::read(&root).expect("the projections read");
        plan(
            &surface,
            &built.census,
            &projections,
            &fixture_identity(),
            &Runs::default(),
            headwater_verbs::VERBS,
        )
    };

    // THE NAV IS DECLARED FIRST, WHICH IS WHAT HOLDS THE SECOND PASS
    //
    // `plan()` runs every `site_nav` after every other declaration, rather
    // than in its own turn, so that this file is a function of the plan's
    // outputs and not of the order the overlay lists its projections in.
    // `.headwater/overlay.yml` happens to declare `site_nav` last, so a
    // source that does the same holds nothing: an emitter that read the
    // outputs in its declaration turn would find the same two indexes there
    // and pass. This source declares the nav above the index it lists, which
    // is the one arrangement where the two implementations disagree.
    let plan = build(format!("projections:\n{nav}{index}"));

    // And the property itself, rather than the one arrangement that shows it.
    // Two sources that differ only in declaration order emit the same bytes.
    let reversed = build(format!("projections:\n{index}{nav}"));
    let bytes_of = |plan: &Plan| {
        plan.outputs
            .iter()
            .find(|output| output.path == "nav.yml")
            .expect("the declaration produced an output")
            .bytes
            .clone()
    };
    assert_eq!(
        bytes_of(&plan),
        bytes_of(&reversed),
        "the emitted nav depends on the order the projections are declared in"
    );

    let output = plan
        .outputs
        .iter()
        .find(|output| output.path == "nav.yml")
        .expect("the declaration produced an output");
    assert_eq!(output.kind, Kind::SiteNav);

    // The two indexes the first declaration writes. `archive` writes none,
    // because a shelf index of an empty shelf is declined rather than written.
    let indexes: Vec<&str> = plan
        .outputs
        .iter()
        .filter(|output| output.kind == Kind::ShelfIndex)
        .map(|output| output.path.as_str())
        .collect();
    assert_eq!(
        indexes,
        vec!["generate/decisions/README.md", "generate/guides/README.md"],
        "the fixture corpus has to produce exactly the two indexes this case reads"
    );

    let docs = YamlOwned::load_from_str(&output.bytes).expect("the emitted file is valid YAML");
    let doc = docs.first().expect("one YAML document");
    let nav = doc
        .as_mapping_get("nav")
        .expect("a top-level `nav` key")
        .as_sequence()
        .expect("`nav` is a sequence");
    assert_eq!(nav.len(), 2, "an empty shelf should not appear in `nav`");

    for group in nav {
        let mapping = group
            .as_mapping()
            .expect("each nav entry is a one-key mapping");
        let (shelf_key, entries) = mapping.iter().next().expect("exactly one key");
        let shelf_name = shelf_key.as_str().expect("the shelf name is a string");
        let entries = entries
            .as_sequence()
            .expect("the shelf's entries are a sequence");

        // The first entry is the shelf's own generated index, under the shelf
        // it indexes. The label is what MkDocs serves as that page's `<title>`
        // and as its search-index entry, so a constant here makes every shelf
        // index indistinguishable in a browser tab, a bookmark and a search
        // result. #567 is where that was measured over ten pages.
        let (first_label, first_path) = {
            let entry = entries
                .first()
                .expect("the group holds at least the index")
                .as_mapping()
                .expect("each entry is a one-key mapping");
            let (key, value) = entry.iter().next().expect("exactly one key");
            (
                key.as_str().expect("the label is a string").to_string(),
                value.as_str().expect("the path is a string").to_string(),
            )
        };
        assert_eq!(
            first_path,
            format!("{shelf_name}/README.md"),
            "{shelf_name} does not open with its own generated index"
        );
        assert_eq!(
            first_label, shelf_name,
            "{shelf_name}'s index entry is not labeled with the shelf it indexes"
        );

        // Everything after it is still the documents of the shelf, in the
        // path order, unmoved by the index in front.
        let on_shelf: Vec<_> = surface
            .documents()
            .into_iter()
            .filter(|document| {
                matches!(
                    shelf_for(document.path, surface.taxonomy()),
                    ShelfMatch::Matched { shelf, .. } if shelf.name == shelf_name
                )
            })
            .collect();
        let mut expected: Vec<_> = on_shelf
            .iter()
            .map(|document| surface.pointer(document))
            .collect();
        expected.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(
            entries.len(),
            expected.len() + 1,
            "{shelf_name} has the wrong number of entries"
        );
        for (entry, pointer) in entries.iter().skip(1).zip(&expected) {
            let entry_map = entry.as_mapping().expect("each entry is a one-key mapping");
            let (_, path_value) = entry_map.iter().next().expect("exactly one key");
            let path = path_value.as_str().expect("the path is a string");
            let expected_path = pointer
                .path
                .strip_prefix("generate/")
                .expect("every fixture document sits under the fixture corpus root");
            assert_eq!(
                path, expected_path,
                "{shelf_name}'s order is not path order"
            );
        }
    }
}

/// The emitted `nav.yml` of one `site_nav` source over the fixture corpus,
/// with the shelf index declared beside it so each group opens with its index.
fn site_nav_bytes(nav: &str) -> Result<String, String> {
    let (built, _root) = fixture_tree();
    let surface = built.surface();
    let source = format!(
        "projections:\n  - kind: shelf_index\n    for: [decisions, guides, archive]\n    output: \"{{shelf}}/README.md\"\n{nav}"
    );
    let root = headwater_yaml::load(&source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let projections = Projections::read(&root).map_err(|errors| {
        format!(
            "{:?}",
            errors.iter().map(|e| &e.message).collect::<Vec<_>>()
        )
    })?;
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );
    if let Some(unwritten) = plan.unwritten.iter().find(|u| u.kind == Kind::SiteNav) {
        return Err(unwritten.reason.clone());
    }
    Ok(plan
        .outputs
        .iter()
        .find(|output| output.path == "nav.yml")
        .expect("the declaration produced an output")
        .bytes
        .clone())
}

/// The block of one top-level entry of an emitted `nav:` list, from its
/// `  - "<label>":` line to the line before the next top-level entry.
fn top_level_block<'a>(bytes: &'a str, label: &str) -> Option<&'a str> {
    let head = format!("\n  - \"{label}\":\n");
    let start = bytes.find(&head)? + 1;
    let body = start + head.len() - 1;
    let rest = &bytes[body..];
    let end = [rest.find("\n  - \""), rest.find("\n\nextra:")]
        .into_iter()
        .flatten()
        .min()
        .map_or(rest.len(), |at| at + 1);
    Some(&bytes[start..body + end])
}

/// A shelf that a `site_nav` names under `precedence` reads in the derived
/// reading order, and every other shelf keeps path order (#2137, HW-DR-0117).
///
/// The fixture's `decisions` shelf holds the pair that tells the two orders
/// apart: DR-FIX-0002 supersedes DR-FIX-0001, so precedence reads 0002 first
/// and path order reads 0001 first. The shelf index of the same corpus prints
/// 0002 first, and the sidebar of a shelf under `precedence` agrees with it.
#[test]
fn a_shelf_the_site_nav_names_under_precedence_reads_in_relation_order() {
    let at = |bytes: &str, needle: &str| {
        bytes
            .find(needle)
            .unwrap_or_else(|| panic!("`{needle}` is not in the nav:\n{bytes}"))
    };

    let path_order =
        site_nav_bytes("  - kind: site_nav\n    output: nav.yml\n").expect("the plain nav writes");
    assert!(
        at(&path_order, "0001-store-the-graph.md") < at(&path_order, "0002-rebuild-the-graph.md"),
        "with no `precedence` the decisions shelf reads in path order:\n{path_order}"
    );

    let relation_order =
        site_nav_bytes("  - kind: site_nav\n    output: nav.yml\n    precedence: [decisions]\n")
            .expect("a nav with `precedence` writes");
    assert!(
        at(&relation_order, "0002-rebuild-the-graph.md")
            < at(&relation_order, "0001-store-the-graph.md"),
        "a shelf under `precedence` puts the superseding document first:\n{relation_order}"
    );
    // A shelf that `precedence` does not name keeps path order.
    assert!(
        at(&relation_order, "guides/first-run.md") < at(&relation_order, "guides/recovery.md"),
        "a shelf outside `precedence` keeps path order:\n{relation_order}"
    );
    // Only the order moves: the same entries, the same labels.
    let mut a: Vec<&str> = path_order.lines().collect();
    let mut b: Vec<&str> = relation_order.lines().collect();
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(
        a, b,
        "`precedence` changed what the nav lists, not only its order"
    );

    // A name that is not a declared shelf is refused, as `for` refuses one.
    let refused =
        site_nav_bytes("  - kind: site_nav\n    output: nav.yml\n    precedence: [nowhere]\n")
            .expect_err("an undeclared shelf under `precedence` is refused");
    assert!(
        refused.contains("nowhere"),
        "the refusal names the shelf: {refused}"
    );

    // Only a `site_nav` takes the member.
    let wrong_kind = site_nav_bytes(
        "  - kind: shelf_index\n    for: [guides]\n    output: other.md\n    precedence: [guides]\n",
    )
    .expect_err("`precedence` on a shelf_index is refused");
    assert!(
        wrong_kind.contains("precedence"),
        "the refusal names the member: {wrong_kind}"
    );
}

/// A `site_nav` that declares `sections` nests each named shelf under one
/// labeled top-level entry, and leaves every other shelf where it was (#1681).
///
/// The fixture corpus is an adopter's, with shelves called `decisions`,
/// `guides` and `archive`, so nothing here reads this repository's shelf names.
/// That is the fourth Done-when clause of #1681. `archive` is empty, so it is
/// the case of a named shelf that holds no document.
#[test]
fn a_site_nav_section_nests_its_shelves_under_one_labeled_top_level_entry() {
    let plain = site_nav_bytes("  - kind: site_nav\n    output: nav.yml\n").expect("plain nav");
    let sectioned = site_nav_bytes(concat!(
        "  - kind: site_nav\n",
        "    output: nav.yml\n",
        "    sections:\n",
        "      - title: Internal\n",
        "        for: [guides, archive]\n",
        "        noindex: true\n",
    ))
    .expect("a nav with one section");

    // (a) One top-level entry labeled with the section's title, and the
    // `guides` group, index first, one level deeper under it.
    let internal = top_level_block(&sectioned, "Internal")
        .unwrap_or_else(|| panic!("no top-level `Internal` entry in:\n{sectioned}"));
    assert!(
        internal.starts_with("  - \"Internal\":\n      - \"guides\":\n          - \"guides\": \"guides/README.md\"\n"),
        "the guides group is not nested under the section with its index first:\n{internal}"
    );
    // The guides group under the section is the plain group indented by four.
    let plain_guides = top_level_block(&plain, "guides").expect("guides in the plain nav");
    let indented: String = plain_guides
        .lines()
        .map(|line| format!("    {line}\n"))
        .collect();
    assert!(
        internal.contains(&indented),
        "the nested guides group is not the plain group one level deeper"
    );
    // An empty shelf inside a section is left out, as it is at the top level.
    assert!(!internal.contains("archive"), "an empty shelf appeared");

    // (b) `guides` is gone from the top level, and `decisions` is there with
    // the bytes the plain emission writes.
    assert!(
        top_level_block(&sectioned, "guides").is_none(),
        "guides is still a top-level group"
    );
    assert_eq!(
        top_level_block(&sectioned, "decisions"),
        top_level_block(&plain, "decisions"),
        "a shelf that no section names moved"
    );
    // The ungrouped shelves come first, then the sections.
    assert!(
        sectioned.find("  - \"decisions\":") < sectioned.find("  - \"Internal\":"),
        "the section is not written after the ungrouped shelves"
    );

    // (c) The noindex list holds the directory of `guides` and `archive`, the
    // two shelves of the noindex section, and nothing else.
    let docs = YamlOwned::load_from_str(&sectioned).expect("the emitted file is valid YAML");
    let doc = docs.first().expect("one YAML document");
    let noindex: Vec<&str> = doc
        .as_mapping_get("extra")
        .and_then(|extra| extra.as_mapping_get("headwater_noindex"))
        .and_then(|list| list.as_sequence())
        .unwrap_or_else(|| panic!("no `extra.headwater_noindex` list in:\n{sectioned}"))
        .iter()
        .map(|item| item.as_str().expect("a string"))
        .collect();
    assert_eq!(noindex, vec!["guides/", "archive/"]);

    // (d) The source with no `sections` writes no `extra` key and no section
    // level: the plain shape, which every other nav case already pins.
    assert!(
        !plain.contains("extra:"),
        "a nav with no sections wrote `extra`"
    );
    assert!(top_level_block(&plain, "guides").is_some());

    // A section that is not noindex writes no `extra` key at all.
    let indexed = site_nav_bytes(concat!(
        "  - kind: site_nav\n",
        "    output: nav.yml\n",
        "    sections:\n",
        "      - title: Internal\n",
        "        for: [guides]\n",
    ))
    .expect("a nav with one indexed section");
    assert!(
        !indexed.contains("extra:"),
        "an indexed section wrote `extra`"
    );
    assert_eq!(
        top_level_block(&indexed, "Internal"),
        top_level_block(&sectioned, "Internal")
    );

    // A section, or a group, whose every shelf is empty is left out, as an
    // empty shelf is. Its `noindex` directory is still listed, so a page that
    // later lands on the shelf is not indexed in the meantime.
    let empty = site_nav_bytes(concat!(
        "  - kind: site_nav\n",
        "    output: nav.yml\n",
        "    sections:\n",
        "      - title: Empty\n",
        "        noindex: true\n",
        "        for: [archive]\n",
        "      - title: Grouped\n",
        "        groups:\n",
        "          - title: Hollow\n",
        "            for: [guides]\n",
        "          - title: Void\n",
        "            for: []\n",
    ))
    .expect("a nav with empty sections");
    assert!(!empty.contains("\"Empty\""), "an empty section was written");
    assert!(!empty.contains("\"Void\""), "an empty group was written");
    assert!(empty.contains("    - \"archive/\"\n"), "{empty}");
}

/// A section holds groups of shelves, each group labeled, in the order the
/// declaration lists them and not in the order of the taxonomy (#1681).
#[test]
fn a_site_nav_section_with_groups_nests_section_group_shelf_in_declared_order() {
    let plain = site_nav_bytes("  - kind: site_nav\n    output: nav.yml\n").expect("plain nav");
    let bytes = site_nav_bytes(concat!(
        "  - kind: site_nav\n",
        "    output: nav.yml\n",
        "    sections:\n",
        "      - title: Reference\n",
        "        groups:\n",
        "          - title: Learn\n",
        "            for: [guides]\n",
        "          - title: Look up\n",
        "            for: [decisions]\n",
    ))
    .expect("a nav with grouped sections");
    let reference = top_level_block(&bytes, "Reference").expect("the section");
    let learn = reference.find("      - \"Learn\":\n          - \"guides\":\n");
    let look_up = reference.find("      - \"Look up\":\n          - \"decisions\":\n");
    assert!(
        learn.is_some(),
        "no Learn group holding guides:\n{reference}"
    );
    assert!(
        look_up.is_some(),
        "no Look up group holding decisions:\n{reference}"
    );
    // The taxonomy lists `decisions` first, and the declaration lists `guides`
    // first. The declaration wins.
    assert!(learn < look_up, "the groups are not in declared order");
    // Each shelf group is the plain one, two levels deeper.
    let plain_decisions = top_level_block(&plain, "decisions").expect("decisions");
    let indented: String = plain_decisions
        .lines()
        .map(|line| format!("        {line}\n"))
        .collect();
    assert!(
        reference.contains(&indented),
        "decisions changed shape under a group"
    );
    // Every shelf is in a section, so nothing is at the top level but it.
    assert!(bytes.trim_end().ends_with(reference.trim_end()));
    assert_eq!(bytes.matches("\n  - \"").count(), 1);

    // A shelf is named in one place, and a section takes `for` or `groups`.
    for (source, says) in [
        (
            "    sections:\n      - title: A\n        for: [guides]\n      - title: B\n        for: [guides]\n",
            "names the shelf `guides` twice",
        ),
        (
            "    for: [guides]\n    sections:\n      - title: A\n        for: [guides]\n",
            "names the shelf `guides` twice",
        ),
        (
            "    sections:\n      - title: A\n        for: [guides]\n        groups:\n          - title: G\n            for: [decisions]\n",
            "takes `for` or `groups`, not both",
        ),
        (
            "    sections:\n      - title: A\n",
            "takes `for` or `groups`, not both",
        ),
        (
            "    sections:\n      - for: [guides]\n",
            "states no `title`",
        ),
        (
            "    sections:\n      - title: A\n        for: [guides]\n        noindex: maybe\n",
            "noindex` is not `true` or `false`",
        ),
    ] {
        let err = site_nav_bytes(&format!("  - kind: site_nav\n    output: nav.yml\n{source}"))
            .expect_err(source);
        assert!(err.contains(says), "{source}: expected `{says}`, got {err}");
    }
    // A shelf the taxonomy does not declare is refused, not silently dropped.
    let err = site_nav_bytes(
        "  - kind: site_nav\n    output: nav.yml\n    sections:\n      - title: A\n        for: [guidse]\n",
    )
    .expect_err("an unknown shelf");
    assert!(err.contains("`guidse`"), "{err}");
    // And only a `site_nav` takes `sections`.
    let err = site_nav_bytes(
        "  - kind: shelf_index\n    output: \"x/{shelf}.md\"\n    sections:\n      - title: A\n        for: [guides]\n",
    )
    .expect_err("sections on a shelf index");
    assert!(err.contains("only a `site_nav` takes `sections`"), "{err}");
}

/// A committed descriptor whose emitter set is not this engine's stops the
/// `--check` verdict from naming a remedy, and the report names both numbers.
///
/// # What this is evidence of, and what it would be evidence of without care
///
/// [The contract](../../../../docs/interfaces/headwater-generate.md) says that
/// `--check` reads the producer identity before it compares any projection's
/// bytes, and that on a difference it withholds the instruction to regenerate.
/// Ask what this run prints if the guard is absent: it prints a stale list and
/// the regenerate line, in **both** states. So an assertion on a non-zero exit,
/// or on a projection reported as stale, passes whether the guard ran or not
/// ([#211](https://github.com/headwater-ai/headwater/issues/211) names that
/// defect). The two decisive assertions here are the *absence* of the remedy
/// this command cannot honestly give, and the presence of both numbers.
///
/// The tree is written by this engine first, so every artifact in it is exactly
/// what this engine produces. The only thing that moves afterwards is the
/// recorded emitter set. That makes the corpus and the emitters the only two
/// candidate causes of the difference, which is the situation the guard is for.
#[test]
fn a_committed_descriptor_from_another_emitter_set_withholds_the_remedy() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );

    let tree = empty_tree("producer-identity");
    let written = write(&tree, &plan);
    assert!(
        !written.has_errors(),
        "the tree did not write clean: {}",
        written.render(ColorMode::Plain)
    );

    // Clause 4 of the issue: what this engine writes, this engine trusts. A
    // round trip in one engine reports no producer difference and exits zero.
    let round_trip = check(&tree, &plan);
    assert_eq!(
        round_trip.producer,
        None,
        "{}",
        round_trip.render(ColorMode::Plain)
    );
    assert!(
        !round_trip.has_errors(),
        "a round trip in one engine failed: {}",
        round_trip.render(ColorMode::Plain)
    );
    assert_eq!(round_trip.remedy(), None);

    // Now the only difference in the tree is which emitters wrote it.
    let current = headwater_generate::emitters::EMITTER_SET;
    let stale = current + 1;
    let at = tree.join(descriptor::PATH);
    let committed = std::fs::read_to_string(&at).expect("the written descriptor");
    let moved = committed.replacen(
        &format!("\"emitter_set\": {current}"),
        &format!("\"emitter_set\": {stale}"),
        1,
    );
    assert_ne!(moved, committed, "the descriptor records no emitter set");
    std::fs::write(&at, &moved).expect("the moved descriptor");

    let report = check(&tree, &plan);
    assert_eq!(
        report.producer,
        Some(headwater_generate::Producer {
            recorded: stale,
            current,
        }),
        "{}",
        report.render(ColorMode::Plain)
    );

    let remedy = report.remedy().expect("a failing run states why");
    assert!(
        remedy.contains(&stale.to_string()) && remedy.contains(&current.to_string()),
        "the sentence does not name both numbers: {remedy}"
    );
    assert!(
        !remedy.contains("headwater generate"),
        "the run told a reader to regenerate over a producer difference: {remedy}"
    );
    assert!(
        report.render(ColorMode::Plain).contains(&stale.to_string()),
        "the report does not state the recorded emitter set: {}",
        report.render(ColorMode::Plain)
    );
    assert!(report.has_errors(), "a producer difference passed the run");
}

/// A committed descriptor that records no emitter set is one an earlier engine
/// wrote, and absence is not disagreement.
///
/// The distinction matters at exactly one moment: the first run of an engine
/// that carries the member over a repository whose descriptor predates it. If
/// absence read as a difference, every adopter would meet the guard on upgrade
/// with no second number to compare and no way to clear it. The contract says
/// the run behaves as it always did, and this holds it to that.
#[test]
fn a_descriptor_that_records_no_emitter_set_is_not_a_producer_difference() {
    let (built, root) = fixture_tree();
    let surface = built.surface();
    let projections = Projections::read(&root).expect("the projections read");
    let plan = plan(
        &surface,
        &built.census,
        &projections,
        &fixture_identity(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );

    let tree = empty_tree("producer-identity-absent");
    write(&tree, &plan);
    let at = tree.join(descriptor::PATH);
    let committed = std::fs::read_to_string(&at).expect("the written descriptor");
    let older: String = committed
        .lines()
        .filter(|line| !line.contains("\"emitter_set\""))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_ne!(older, committed, "the descriptor records no emitter set");
    std::fs::write(&at, &older).expect("the older descriptor");

    let report = check(&tree, &plan);
    assert_eq!(report.producer, None, "{}", report.render(ColorMode::Plain));
    let remedy = report.remedy().expect("the descriptor itself is now stale");
    assert!(
        remedy.contains("headwater generate"),
        "an ordinary stale projection lost its remedy: {remedy}"
    );
}

/// No label a generating emitter writes is identifier-shaped.
///
/// This is the property [#627](https://github.com/headwater-ai/headwater/issues/627)
/// exists to hold. A projection that takes over the path of a document declares
/// an `identity`, and until that block could carry the `name`-role facet the
/// document's own kind requires, every emitter that labels a document fell
/// through to its identifier. A visitor to `/spec/` was then offered a row
/// reading `HW-REG-open-questions`, and the same string reached the sidebar and
/// the browser tab, because `crate::label` reads `pointer.name` first and there
/// was no name to read.
///
/// # Two surfaces, one property, derived from the plan
///
/// The nav leaves of `.headwater/nav.yml` and the rows of every generated
/// `shelf_index` page. Both are read out of the plan rather than out of the
/// served HTML, for two measured reasons. `tools/site/check-site-fragments.py` does
/// not capture anchor text, so a served-HTML property would be new state on the
/// parser that the fragment pass shares; and 881 of 100,337 served anchors
/// carry identifier link text, every one a legitimate prose citation, so the
/// same property over served anchors fires on 881 true anchors on a clean tree.
/// A generated artifact holds emitter output alone, so the property is exact
/// here and needs no parser.
///
/// # Both denominators are printed
///
/// A property over an empty set reports as a pass, and this one is written over
/// two sets that a refactor could empty. The assertion names the population it
/// read, and a lower bound on each one fails the day an extractor stops
/// matching.
///
/// # Watched failing
///
/// At `origin/main` before this change it failed at 3 identifier-shaped nav
/// leaves of 333 (`HW-RESULT-…`, `HW-RUN-…`, `HW-REG-open-questions`) and 3
/// identifier-shaped shelf-index rows of 300 across 12 generated index pages.
#[test]
fn no_label_a_generating_emitter_writes_is_identifier_shaped() {
    let root = repository_root();
    let resolved = headwater_resolve::repository(&root)
        .unwrap_or_else(|errors| panic!("{}", headwater_resolve::render_errors(&errors)));
    let corpus = Corpus::declared(
        &root,
        &resolved.consumer.corpus_roots,
        &resolved.consumer.exclusions,
    );
    let built = Built::over(&corpus, &resolved.resolution.taxonomy);
    let projections =
        Projections::read(&resolved.resolution.taxonomy).expect("the projections read");
    let plan: Plan = plan(
        &built.surface(),
        &built.census,
        &projections,
        &Identity::default(),
        &Runs::default(),
        headwater_verbs::VERBS,
    );

    // The navigation. A leaf is `- "<label>": "<path>.md"`; a group key carries
    // no path and labels a shelf rather than a document.
    let nav = plan
        .outputs
        .iter()
        .find(|output| output.path == ".headwater/nav.yml")
        .map(|output| output.bytes.clone())
        .expect("the navigation is planned");
    let mut nav_leaves = Vec::new();
    for line in nav.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("- \"") else {
            continue;
        };
        let Some((label, path)) = rest.split_once("\": \"") else {
            continue;
        };
        if path.ends_with(".md\"") {
            nav_leaves.push(label.to_string());
        }
    }
    let nav_identifiers: Vec<&String> = nav_leaves
        .iter()
        .filter(|label| is_identifier_shaped(label))
        .collect();

    // Every generated shelf index. A row is `- [<label>](<path>)`.
    let mut index_pages = 0usize;
    let mut index_rows: Vec<String> = Vec::new();
    for output in &plan.outputs {
        if output.kind != Kind::ShelfIndex {
            continue;
        }
        index_pages += 1;
        for line in output.bytes.lines() {
            let Some(rest) = line.trim().strip_prefix("- [") else {
                continue;
            };
            let Some((label, _)) = rest.split_once("](") else {
                continue;
            };
            index_rows.push(label.to_string());
        }
    }
    let index_identifiers: Vec<&String> = index_rows
        .iter()
        .filter(|label| is_identifier_shaped(label))
        .collect();

    assert!(
        nav_leaves.len() > 300 && index_pages > 5 && index_rows.len() > 150,
        "this case read {} nav leaves and {} rows across {index_pages} generated index pages, \
         which is too few to be this corpus. The extractor is reading the wrong shape.",
        nav_leaves.len(),
        index_rows.len()
    );
    assert!(
        nav_identifiers.is_empty(),
        "{} of {} nav leaves are labelled with an identifier: {:?}. A generated label falls \
         through to the identifier when the document declares no `name`-role facet.",
        nav_identifiers.len(),
        nav_leaves.len(),
        nav_identifiers
    );
    assert!(
        index_identifiers.is_empty(),
        "{} of {} shelf-index rows across {index_pages} generated index pages are labelled with \
         an identifier: {:?}.",
        index_identifiers.len(),
        index_rows.len(),
        index_identifiers
    );
}

/// Whether a label is an identifier of this corpus rather than a name.
///
/// Every identifier scheme of this repository mints `HW-<SCHEME>-<rest>`, and
/// no name a person writes opens that way. The test above quotes the labels it
/// rejects, so a false positive names itself.
fn is_identifier_shaped(label: &str) -> bool {
    let Some(rest) = label.strip_prefix("HW-") else {
        return false;
    };
    let Some((scheme, _)) = rest.split_once('-') else {
        return false;
    };
    !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_uppercase())
}

/// `plan` and `export_plan` both carry a `graph_export` that states
/// `committed: false`, so `published` takes it from the export plan alone.
/// A publish plan that held it twice would write one path twice, and the
/// second write would decide the bytes (#2328).
#[test]
fn an_uncommitted_graph_export_is_published_once() {
    let export = headwater_generate::Output {
        path: "dist/corpus.jsonld".to_string(),
        kind: Kind::GraphExport,
        bytes: "{}\n".to_string(),
        committed: false,
        declared: Some("dist/corpus.jsonld".to_string()),
    };
    let full = Plan {
        outputs: vec![export.clone()],
        ..Plan::default()
    };
    let exports = Plan {
        outputs: vec![export],
        ..Plan::default()
    };
    let built = headwater_generate::published(&full, &exports);
    let paths: Vec<&str> = built
        .outputs
        .iter()
        .map(|output| output.path.as_str())
        .collect();
    assert_eq!(
        paths,
        vec!["dist/corpus.jsonld"],
        "the publish plan holds the graph export once"
    );
}

/// Paths share a line of the report only where the plan says that their reason
/// speaks for all of them, and only within one kind (HW-DR-0207).
#[test]
fn paths_share_a_line_only_for_a_reason_that_speaks_for_several() {
    let line = |at: &str, kind, reason: &str| headwater_generate::Unwritten {
        at: at.to_string(),
        kind,
        reason: reason.to_string(),
    };
    let plan = Plan {
        unwritten: vec![
            line("a/README.md", Kind::ShelfIndex, "empty in both"),
            line("b/README.md", Kind::ShelfIndex, "empty in both"),
            line("c/README.md", Kind::ShelfSections, "empty in both"),
            line("d/README.md", Kind::ShelfSections, "said of each"),
            line("e/README.md", Kind::ShelfSections, "said of each"),
        ],
        one_line: ["empty in both".to_string()].into(),
        ..Plan::default()
    };
    let site = empty_tree("one-line");
    let said = publish(&site, &plan).render(ColorMode::Plain);
    let (_, said) = said.split_once("and why\n").expect("the part");
    assert_eq!(
        said,
        "  shelf_index a/README.md, b/README.md
    empty in both
  shelf_sections c/README.md
    empty in both
  shelf_sections d/README.md
    said of each
  shelf_sections e/README.md
    said of each
"
    );
}

/// An export that `export_plan` could not write stays in the publish plan, so
/// `export --into` reports it rather than dropping it (#2328).
#[test]
fn an_export_not_written_is_reported_under_publish() {
    let exports = Plan {
        unwritten: vec![headwater_generate::Unwritten {
            at: "dist/corpus.jsonld".to_string(),
            kind: Kind::GraphExport,
            reason: "names the profile `jsonld`, and no entry assembled one".to_string(),
        }],
        ..Plan::default()
    };
    let built = headwater_generate::published(&Plan::default(), &exports);
    let site = empty_tree("published-unwritten-site");
    let said = publish(&site, &built).render(ColorMode::Plain);
    assert!(
        said.contains("dist/corpus.jsonld") && said.contains("no entry assembled one"),
        "the publish report drops the export it could not write:\n{said}"
    );
}
