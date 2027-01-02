// SPDX-License-Identifier: Apache-2.0
//! A change that adds a file inside the governed scope and no `governance`
//! edge reaches it (#1573).
//!
//! The ratchet's baseline is the change itself, so nothing is stored and no
//! figure is compared across branches (HW-DR-0049). A file the change adds is
//! new debt. A file the change edits and that already stood ungoverned is old
//! debt, and the rule leaves it alone.
//!
//! The tree under `fixtures/scope-ratchet/` is the corpus, and it holds one
//! document that governs `a.rs` and `new_governed.rs`. The files under
//! `fixtures/scope-ratchet-src/` are the scope, which no census row holds,
//! exactly as a source file of this repository is held by none. The version of
//! `old_ungoverned.rs` that stood before the change is under
//! `fixtures/scope-ratchet-before/`.
//!
//! The decisive line is the edited file. Binding collapses an `added` line and
//! a `prior` line for a path with no census row into one shape, and a rule
//! that read that shape would refuse every edit to a file that already stood
//! ungoverned. That is a gate on existing debt and not a ratchet.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::change::{Change, Unbound};
use headwater_check::{Cache, Context, Date, Declared, Outcome, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const PINNED: &str = "2026-08-12";

const RULE: &str = headwater_check::scope_ratchet::RULE;

const LOCK: &str = "sha256:scope-ratchet-fixture";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The one document of the corpus. A manifest is bound against this set, as
/// the CLI binds it against the census, which holds no row for a source file.
const HELD: [&str; 1] = ["scope-ratchet/governing.md"];

const NEW_UNGOVERNED: &str = "scope-ratchet-src/new_ungoverned.rs";
const NEW_GOVERNED: &str = "scope-ratchet-src/new_governed.rs";
const OLD_UNGOVERNED: &str = "scope-ratchet-src/old_ungoverned.rs";

/// The `prior` line for the edited file that already stood ungoverned.
fn edited() -> String {
    format!(
        "prior\t{OLD_UNGOVERNED}\t{}\n",
        fixtures_dir()
            .join("scope-ratchet-before")
            .join("old_ungoverned.rs")
            .display()
    )
}

/// The three lines of the decisive case.
fn three_lines() -> String {
    format!(
        "added\t{NEW_UNGOVERNED}\nadded\t{NEW_GOVERNED}\n{}",
        edited()
    )
}

fn unbound(lines: &str) -> Unbound {
    let manifest = format!("headwater change 1\n{lines}");
    Unbound::read(&manifest, |path| std::fs::read(path)).expect("the manifest reads")
}

fn change_of(lines: &str) -> Change {
    unbound(lines).bind(|path| HELD.contains(&path))
}

fn run_with(ctx: &Context, cache: &mut Cache) -> Run {
    run_in("scope-ratchet", ctx, cache)
}

/// A run over one fixture corpus: `fixtures/<name>/` with the taxonomy
/// `fixtures/<name>.taxonomy.yml`.
fn run_in(name: &str, ctx: &Context, cache: &mut Cache) -> Run {
    run_over(name, &taxonomy_text(name), ctx, cache)
}

/// The fixture taxonomy `fixtures/<name>.taxonomy.yml`, as written.
fn taxonomy_text(name: &str) -> String {
    std::fs::read_to_string(fixtures_dir().join(format!("{name}.taxonomy.yml")))
        .expect("the fixture taxonomy")
}

/// A run over the fixture corpus `fixtures/<name>/` with the taxonomy `source`,
/// which a case may have rewritten from the one beside the corpus.
fn run_over(name: &str, source: &str, ctx: &Context, cache: &mut Cache) -> Run {
    run_rooted(&[name], name, source, ctx, cache)
}

/// A run over the fixture corpus under each of `roots`, with the taxonomy
/// `source`. The source path the run names is `fixtures/<name>.taxonomy.yml`.
fn run_rooted(roots: &[&str], name: &str, source: &str, ctx: &Context, cache: &mut Cache) -> Run {
    let corpus = Corpus::rooted(fixtures_dir(), roots);
    run_corpus(&corpus, name, source, ctx, cache)
}

/// As [`run_rooted`], over a corpus the case made, which can name its roots.
fn run_corpus(corpus: &Corpus, name: &str, source: &str, ctx: &Context, cache: &mut Cache) -> Run {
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
    let taken = census::take(corpus, &taxonomy);
    let config = Config::default();
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(corpus),
        corpus,
        &config,
    );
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
            source: &format!("engine/crates/check/fixtures/{name}.taxonomy.yml"),
        },
        &headwater_check::claim::Claims::empty(),
        ctx,
        cache,
    )
}

fn context(change: Change) -> Context {
    Context::over(Date::parse(PINNED).expect("the pinned date"), change)
}

fn over(lines: &str) -> Run {
    run_with(&context(change_of(lines)), &mut Cache::disabled())
}

/// The findings of this rule, as `(path, message)`.
fn findings(run: &Run) -> Vec<(&str, &str)> {
    run.findings
        .iter()
        .filter(|finding| finding.rule == RULE)
        .map(|finding| (finding.path.as_str(), finding.message.as_str()))
        .collect()
}

fn paths(run: &Run) -> Vec<&str> {
    findings(run).into_iter().map(|(path, _)| path).collect()
}

/// The one instance of this rule, whatever the run.
fn instance(run: &Run) -> &headwater_check::Instance {
    let mut found = run.instances.iter().filter(|one| one.rule == RULE);
    let one = found.next().expect("the rule generates an instance");
    assert!(
        found.next().is_none(),
        "a corpus-grained rule has one instance"
    );
    one
}

/// The decisive case: an ungoverned add is reported, a governed add is not,
/// and an edit to a file that already stood ungoverned is not.
#[test]
fn an_added_ungoverned_file_in_scope_is_reported_and_an_edited_one_is_not() {
    let run = over(&three_lines());
    let found = findings(&run);
    assert_eq!(
        paths(&run),
        [NEW_UNGOVERNED],
        "the one added file no edge reaches, and not the governed add or the edit: {found:?}"
    );
    let (_, message) = found[0];
    assert!(
        message.contains("scope-ratchet-src/**"),
        "the finding names the pattern that admits the path: {message}"
    );
    let finding = run
        .findings
        .iter()
        .find(|finding| finding.rule == RULE)
        .expect("the finding");
    assert_eq!(
        finding.severity,
        headwater_check::Severity::Warn,
        "the remedy is a rewrite, so the rule warns and posture decides whether it blocks"
    );
}

/// A corpus whose census holds a row at every path binds the added file to
/// that row, so the change carries it as an addition the census holds. The
/// rule reads an addition either way.
#[test]
fn an_added_file_that_a_census_row_holds_is_read_the_same_way() {
    let change = unbound(&three_lines()).bind(|_| true);
    let run = run_with(&context(change), &mut Cache::disabled());
    assert_eq!(paths(&run), [NEW_UNGOVERNED]);
}

/// An added path outside every scope pattern is no part of the ratchet.
#[test]
fn an_added_file_outside_the_scope_is_not_reported() {
    let run = over("added\tscope-ratchet-elsewhere/new.rs\n");
    assert!(paths(&run).is_empty(), "{:?}", findings(&run));
    assert!(matches!(instance(&run).outcome, Outcome::Passed));
}

/// A run with no change has no additions to read, so the instance is skipped
/// with the reason [the check layer](../../../../docs/spec/check-layer.md) fixes rather than passed.
#[test]
fn a_run_without_a_change_skips_the_rule() {
    let run = run_with(
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        &mut Cache::disabled(),
    );
    match &instance(&run).outcome {
        Outcome::Skipped(reason) => assert!(
            reason.starts_with("change-scoped-only"),
            "the reason the check layer fixes: {reason}"
        ),
        other => panic!("a run with no change skips the rule, and it was {other:?}"),
    }
}

/// A scratch path that is removed when this value is dropped, so a test that
/// panics leaves no tree in the temporary directory (#2164).
struct Scratch(std::path::PathBuf);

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

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A scratch root for the cache, one per case, keyed on the case's name as
/// well as the pid, because cargo runs the cases of a target as threads of one
/// process.
fn scratch(label: &str) -> Scratch {
    let root = Scratch(std::env::temp_dir().join(format!(
        "headwater-scope-ratchet-{label}-{}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("the scratch root is made");
    root
}

/// A cached pass does not survive a later change that adds an ungoverned
/// file. The added path is not a census row, so the read set holds it only
/// because the rule put it there, and without it the second run would key
/// exactly as the first and be served its pass.
#[test]
fn a_cached_pass_does_not_survive_an_ungoverned_add() {
    let root = scratch("cache");
    let mut cold = Cache::at(&root, LOCK, "rules");
    let first = run_with(&context(change_of(&edited())), &mut cold);
    assert!(paths(&first).is_empty(), "the edit alone is clean");
    cold.write(&root).expect("the cache writes");

    // The same change again is served from the cache, so the case below
    // reads a cache that serves this rule and is not vacuous.
    let mut warm = Cache::at(&root, LOCK, "rules");
    let again = run_with(&context(change_of(&edited())), &mut warm);
    assert!(paths(&again).is_empty());
    assert!(
        warm.report().hits > 0,
        "the second run of one change is served from the cache: {:?}",
        warm.report()
    );

    let mut warm = Cache::at(&root, LOCK, "rules");
    let added = format!("added\t{NEW_UNGOVERNED}\n{}", edited());
    let second = run_with(&context(change_of(&added)), &mut warm);
    assert_eq!(
        paths(&second),
        [NEW_UNGOVERNED],
        "the add moved the key, so the rule ran again and found it"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// An added path that a row carrying a document already lists joins the read
/// set once, and an added source file joins it with a digest. A path listed
/// twice would be one input with two digests, and a source file listed with
/// none would leave the instance unkeyed.
#[test]
fn an_added_path_joins_the_read_set_once_and_with_a_digest() {
    let lines = format!("added\t{}\nadded\t{NEW_UNGOVERNED}\n", HELD[0]);
    let change = unbound(&lines).bind(|_| true);
    let run = run_with(&context(change), &mut Cache::disabled());
    let reads = &instance(&run).reads;
    for path in [HELD[0], NEW_UNGOVERNED] {
        let listed: Vec<_> = reads.iter().filter(|input| input.path == path).collect();
        assert_eq!(listed.len(), 1, "{path} is listed once: {reads:?}");
        assert!(listed[0].digest.is_some(), "{path} carries a digest");
    }
}

// The removal half (#1573, clause 4's first disjunct).
//
// A change that drops or narrows a `governs` entry, or deletes the document
// that held one, can leave a file that stands in the scope reached by no
// governance edge. The rule reads the prior version of each document the
// change carries, takes every governance target that version wrote onto a
// scoped anchor kind, and reports each in-scope file such a target matched
// that no edge reaches now.
//
// The corpus is `fixtures/scope-ratchet-removal/`, and its taxonomy and
// tree are described in `fixtures/scope-ratchet-removal.taxonomy.yml`.

const REMOVAL: &str = "scope-ratchet-removal";

/// The two documents of the removal corpus. `departing.md` is not here: the
/// change deletes it, so no census row holds it.
const REMOVAL_HELD: [&str; 2] = [
    "scope-ratchet-removal/narrowing.md",
    "scope-ratchet-removal/other.md",
];

const NARROWING: &str = "scope-ratchet-removal/narrowing.md";
const DEPARTING: &str = "scope-ratchet-removal/departing.md";
const DROPPED: &str = "scope-ratchet-removal-src/dropped.rs";
const NARROWED2: &str = "scope-ratchet-removal-src/narrowed2.rs";
const DEPARTED: &str = "scope-ratchet-removal-src/departed.rs";
const BEFORE: &str = "scope-ratchet-removal-before";

/// A `prior` line for a document of the removal corpus, read from `dir`.
fn prior_line(path: &str, dir: &str) -> String {
    let file = Path::new(path).file_name().expect("a file name");
    format!(
        "prior\t{path}\t{}\n",
        fixtures_dir().join(dir).join(file).display()
    )
}

/// The decisive manifest: `narrowing.md` narrowed, `departing.md` deleted.
fn removal_lines() -> String {
    format!(
        "{}{}",
        prior_line(NARROWING, BEFORE),
        prior_line(DEPARTING, BEFORE)
    )
}

fn removal_run(lines: &str, cache: &mut Cache) -> Run {
    let change = unbound(lines).bind(|path| REMOVAL_HELD.contains(&path));
    run_in(REMOVAL, &context(change), cache)
}

fn sorted_paths(run: &Run) -> Vec<&str> {
    let mut got = paths(run);
    got.sort_unstable();
    got
}

/// The decisive case. Three files lose their last governance edge, and each
/// finding names the document whose prior entry reached the file. No finding
/// on `kept.rs` (still governed), `shared.rs` (another document governs it),
/// `gone.rs` (the change deletes it, so it is in no scope now), `stray.rs`
/// (only a `cites` reached it) or `old_debt.rs` (it stood ungoverned and no
/// prior entry reached it).
#[test]
fn a_change_that_removes_the_last_governance_edge_onto_a_scoped_file_is_reported() {
    let run = removal_run(&removal_lines(), &mut Cache::disabled());
    let found = findings(&run);
    assert_eq!(
        sorted_paths(&run),
        [DEPARTED, DROPPED, NARROWED2],
        "the three files the change leaves ungoverned: {found:?}"
    );
    for (path, message) in &found {
        let document = if *path == DEPARTED {
            DEPARTING
        } else {
            NARROWING
        };
        assert!(
            message.contains(document),
            "the finding on {path} names {document}: {message}"
        );
        assert!(
            message.contains("scope-ratchet-removal-src/**"),
            "the finding names the admitting pattern: {message}"
        );
    }
    for finding in run.findings.iter().filter(|finding| finding.rule == RULE) {
        assert_eq!(finding.severity, headwater_check::Severity::Warn);
        assert!(finding.patch.is_none(), "the remedy is a rewrite");
    }
}

// The corpus is `fixtures/scope-ratchet-root/`, and its taxonomy and tree
// are described in `fixtures/scope-ratchet-root.taxonomy.yml` (#2497).

const ROOTED: &str = "scope-ratchet-root";
const ROOTED_GOVERNING: &str = "scope-ratchet-root/governing.md";
const ROOTED_LOST: &str = "scope-ratchet-root/code/lost.rs";

/// A run over the root corpus, with `governing.md`'s prior read from `dir`,
/// under each of `roots`.
fn rooted_run(roots: &[&str], dir: &str, cache: &mut Cache) -> Run {
    let change = unbound(&prior_line(ROOTED_GOVERNING, dir)).bind(|path| path == ROOTED_GOVERNING);
    run_rooted(
        roots,
        ROOTED,
        &taxonomy_text(ROOTED),
        &context(change),
        cache,
    )
}

/// The decisive case of #2497. The prior version governed `{root}/code/**`,
/// and the current one governs `{root}/code/kept.rs`. The removal half fills
/// the prior `{root}` from the corpus root, as the resolver filled the
/// current one (HW-DR-0074), so `lost.rs` is one finding that names the
/// document. Read as a literal folder, the prior pattern matched nothing.
#[test]
fn a_removed_governs_edge_that_opens_with_root_is_read_from_the_corpus_root() {
    let run = rooted_run(
        &[ROOTED],
        "scope-ratchet-root-before",
        &mut Cache::disabled(),
    );
    let found = findings(&run);
    assert_eq!(
        sorted_paths(&run),
        [ROOTED_LOST],
        "the one file the change leaves ungoverned: {found:?}"
    );
    assert!(
        found[0].1.contains(ROOTED_GOVERNING),
        "the finding names the document whose prior entry reached the file: {found:?}"
    );
}

/// A prior pattern for the consumers governed each file it matched here, so
/// its removal is reported as the removal of any other (HW-DR-0210).
#[test]
fn a_removed_pattern_for_the_consumers_is_read_without_its_mark() {
    let run = rooted_run(
        &[ROOTED],
        "scope-ratchet-consumer-before",
        &mut Cache::disabled(),
    );
    assert_eq!(sorted_paths(&run), [ROOTED_LOST], "{:?}", findings(&run));
}

/// The control. A prior that is the current version, `{root}` and all, gives
/// no finding, so the decisive case reads the prior and not the tree.
#[test]
fn a_root_prior_equal_to_the_current_version_reports_nothing() {
    let run = rooted_run(&[ROOTED], ROOTED, &mut Cache::disabled());
    assert!(paths(&run).is_empty(), "{:?}", findings(&run));
}

/// A prior that wrote `./{root}/code/**`. `{root}` must be the whole first
/// segment, and it is filled before the target is normalized (HW-DR-0074), so
/// the leading `./` leaves it misplaced. The target is refused and reaches
/// nothing. Normalized first, it would read as `{root}/code/**` and report
/// `lost.rs`.
#[test]
fn a_root_prior_behind_a_leading_dot_segment_matches_nothing() {
    let run = rooted_run(
        &[ROOTED],
        "scope-ratchet-root-dotted",
        &mut Cache::disabled(),
    );
    assert!(paths(&run).is_empty(), "{:?}", findings(&run));
}

/// The same prior under two roots. `{root}` stands for no one path there, so
/// the prior target fills to nothing and matches nothing (HW-DR-0074), and
/// the rule neither reports `lost.rs` nor panics. The current target is
/// refused the same way, so a fill that took the first root would report both
/// files.
#[test]
fn a_root_prior_under_several_roots_matches_nothing() {
    let run = rooted_run(
        &[ROOTED, "scope-ratchet-root-before"],
        "scope-ratchet-root-before",
        &mut Cache::disabled(),
    );
    assert!(paths(&run).is_empty(), "{:?}", findings(&run));
}

/// The two roots of a named case, in the order that a declaration gives.
const NAMED_ROOTS: [&str; 2] = [ROOTED, "scope-ratchet-root-before"];

/// A run over `roots` with the identifiers `ids`, whose prior governed
/// `{root:here}/code/**`.
fn named_run(roots: &[&str], ids: &[&str], cache: &mut Cache) -> Run {
    let corpus = Corpus::rooted(fixtures_dir(), roots)
        .identified(ids.iter().map(ToString::to_string).collect());
    let line = prior_line(ROOTED_GOVERNING, "scope-ratchet-root-named");
    let change = unbound(&line).bind(|path| path == ROOTED_GOVERNING);
    run_corpus(
        &corpus,
        ROOTED,
        &taxonomy_text(ROOTED),
        &context(change),
        cache,
    )
}

/// A prior `{root:here}/code/**` is read from the root that has the identifier
/// `here` now (#2842, HW-DR-0207). The current target is `{root}`, which two
/// roots leave unresolved, so the change ungoverned both files. A prior that
/// names a root no identifier has matches nothing.
///
/// The two identifiers then change places. Each path stays, and so does every
/// document, the lock and the change, so the `roots` line of the key is the one
/// thing that moves. The warm run gives what a run with no cache gives.
#[test]
fn a_named_root_prior_follows_its_identifier_through_a_warm_cache() {
    let both = ["scope-ratchet-root/code/kept.rs", ROOTED_LOST];
    let root = scratch("named-root-cache");
    let mut cold = Cache::at(&root, LOCK, "rules");
    let first = named_run(&NAMED_ROOTS, &["here", "there"], &mut cold);
    assert_eq!(sorted_paths(&first), both, "{:?}", findings(&first));
    cold.write(&root).expect("the cache writes");

    let mut warm = Cache::at(&root, LOCK, "rules");
    assert_eq!(
        sorted_paths(&named_run(&NAMED_ROOTS, &["here", "there"], &mut warm)),
        both
    );
    assert!(warm.report().hits > 0, "{:?}", warm.report());

    for ids in [&["there", "here"], &["a", "b"]] {
        let mut warm = Cache::at(&root, LOCK, "rules");
        let moved = named_run(&NAMED_ROOTS, ids, &mut warm);
        assert!(paths(&moved).is_empty(), "{ids:?}: {:?}", findings(&moved));
    }

    // The two paths change places, and the identifiers keep their order.
    let exchanged = [NAMED_ROOTS[1], NAMED_ROOTS[0]];
    let mut warm = Cache::at(&root, LOCK, "rules");
    let moved = named_run(&exchanged, &["here", "there"], &mut warm);
    let uncached = named_run(&exchanged, &["here", "there"], &mut Cache::disabled());
    assert_eq!(findings(&moved), findings(&uncached));
    assert!(paths(&moved).is_empty(), "{:?}", findings(&moved));
    let _ = std::fs::remove_dir_all(&root);
}

/// One root has an identifier too, and a renamed one moves the key. The path,
/// every document, the lock and the change stay.
#[test]
fn a_renamed_identifier_of_the_one_root_moves_the_cached_verdict() {
    let root = scratch("one-named-root-cache");
    let mut cold = Cache::at(&root, LOCK, "rules");
    let first = named_run(&[ROOTED], &["here"], &mut cold);
    assert_eq!(
        sorted_paths(&first),
        [ROOTED_LOST],
        "{:?}",
        findings(&first)
    );
    cold.write(&root).expect("the cache writes");

    let mut warm = Cache::at(&root, LOCK, "rules");
    let renamed = named_run(&[ROOTED], &["other"], &mut warm);
    let uncached = named_run(&[ROOTED], &["other"], &mut Cache::disabled());
    assert_eq!(findings(&renamed), findings(&uncached));
    assert!(paths(&renamed).is_empty(), "{:?}", findings(&renamed));
    let _ = std::fs::remove_dir_all(&root);
}

/// The control. The same tree, and a manifest whose prior for `narrowing.md`
/// is its current version, gives no finding. So the rule reads the prior
/// version and not the tree.
#[test]
fn a_change_whose_prior_governs_what_the_tree_governs_is_not_reported() {
    let run = removal_run(&prior_line(NARROWING, REMOVAL), &mut Cache::disabled());
    assert!(paths(&run).is_empty(), "{:?}", findings(&run));
    assert!(matches!(instance(&run).outcome, Outcome::Passed));
}

/// Each half of the decisive manifest alone gives its own findings: the
/// committed prior of a document the census still holds, and the prior of a
/// document the change deleted.
#[test]
fn a_narrowed_document_and_a_deleted_one_are_each_read() {
    let narrowed = removal_run(&prior_line(NARROWING, BEFORE), &mut Cache::disabled());
    assert_eq!(
        sorted_paths(&narrowed),
        [DROPPED, NARROWED2],
        "{:?}",
        findings(&narrowed)
    );

    let deleted = removal_run(&prior_line(DEPARTING, BEFORE), &mut Cache::disabled());
    assert_eq!(paths(&deleted), [DEPARTED], "{:?}", findings(&deleted));
}

/// A file the change adds and that a prior entry reached is the added half's
/// finding, and it is reported once, with the added half's message.
#[test]
fn a_path_the_change_adds_is_reported_once_by_the_added_half() {
    let lines = format!("added\t{DROPPED}\n{}", removal_lines());
    let run = removal_run(&lines, &mut Cache::disabled());
    let found = findings(&run);
    let on_dropped: Vec<_> = found.iter().filter(|(path, _)| *path == DROPPED).collect();
    assert_eq!(on_dropped.len(), 1, "one finding on {DROPPED}: {found:?}");
    assert!(
        on_dropped[0].1.contains("This change adds"),
        "the added half reports it: {}",
        on_dropped[0].1
    );
}

/// A cached pass does not survive a change that names a prior that governed
/// more. The tree is the same in both runs, and so is every document's
/// current digest, so only the prior digest in the key tells them apart.
/// HW-OBL-0117 is the edge-grain record of the same defect.
#[test]
fn a_cached_pass_does_not_survive_a_prior_that_governed_more() {
    let root = scratch("removal-cache");
    let control = prior_line(NARROWING, REMOVAL);
    let mut cold = Cache::at(&root, LOCK, "rules");
    let first = removal_run(&control, &mut cold);
    assert!(paths(&first).is_empty(), "the control is clean");
    cold.write(&root).expect("the cache writes");

    let mut warm = Cache::at(&root, LOCK, "rules");
    let again = removal_run(&control, &mut warm);
    assert!(paths(&again).is_empty());
    assert!(
        warm.report().hits > 0,
        "the second run of one change is served from the cache: {:?}",
        warm.report()
    );

    let mut warm = Cache::at(&root, LOCK, "rules");
    let second = removal_run(&prior_line(NARROWING, BEFORE), &mut warm);
    assert_eq!(
        sorted_paths(&second),
        [DROPPED, NARROWED2],
        "the prior moved the key, so the rule ran again and found them"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// The cache over the `{root}` case. A warm run of the control is served
/// from the cache, and a prior that governed `{root}/code/**` moves the key
/// through its digest, so the rule runs again and fills the root.
#[test]
fn a_cached_pass_does_not_survive_a_root_prior_that_governed_more() {
    let root = scratch("root-cache");
    let mut cold = Cache::at(&root, LOCK, "rules");
    let first = rooted_run(&[ROOTED], ROOTED, &mut cold);
    assert!(paths(&first).is_empty(), "the control is clean");
    cold.write(&root).expect("the cache writes");

    let mut warm = Cache::at(&root, LOCK, "rules");
    let again = rooted_run(&[ROOTED], ROOTED, &mut warm);
    assert!(paths(&again).is_empty());
    assert!(
        warm.report().hits > 0,
        "the second run of one change is served from the cache: {:?}",
        warm.report()
    );

    let mut warm = Cache::at(&root, LOCK, "rules");
    let second = rooted_run(&[ROOTED], "scope-ratchet-root-before", &mut warm);
    assert_eq!(
        sorted_paths(&second),
        [ROOTED_LOST],
        "the prior moved the key, so the rule ran again and filled the root"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// A scope entry that names the kinds whose edges satisfy it (#2459).
//
// The corpus is `fixtures/scope-reached-by/`, and its taxonomy and tree are
// described in `fixtures/scope-reached-by.taxonomy.yml`. The entry lists
// `spec_fixture`. A standard governs every file under the scope and a spec
// governs `a/` alone, so under the list `b/B.java` is ungoverned. Each case
// that rewrites the entry replaces its one line, so the corpus, the tree and
// the change stay the same and only the entry differs.

const REACHED_BY: &str = "scope-reached-by";

/// The two documents of the corpus.
const REACHED_BY_HELD: [&str; 2] = [
    "scope-reached-by/specs/spec.md",
    "scope-reached-by/standards/standard.md",
];

const SPEC: &str = "scope-reached-by/specs/spec.md";
const STANDARD: &str = "scope-reached-by/standards/standard.md";
const A_JAVA: &str = "scope-reached-by-src/a/A.java";
const B_JAVA: &str = "scope-reached-by-src/b/B.java";
const REACHED_BY_BEFORE: &str = "scope-reached-by-before";

/// The one line of the fixture taxonomy that declares the scope entry.
const LISTED: &str = "      - {pattern: scope-reached-by-src/**, reached_by: [spec_fixture]}\n";

/// The fixture taxonomy with the scope entry written as `entry`, one line of
/// the `scope` sequence.
fn entry_as(entry: &str) -> String {
    let text = taxonomy_text(REACHED_BY);
    assert_eq!(
        text.matches(LISTED).count(),
        1,
        "the fixture declares the entry once"
    );
    text.replacen(LISTED, &format!("      - {entry}\n"), 1)
}

fn reached_by_run(source: &str, lines: &str) -> Run {
    let change = unbound(lines).bind(|path| REACHED_BY_HELD.contains(&path));
    run_over(REACHED_BY, source, &context(change), &mut Cache::disabled())
}

/// The change of the adopter's reproduction: it adds a file under `a/`, which
/// the spec governs, and one under `b/`, which only the standard governs.
fn both_added() -> String {
    format!("added\t{A_JAVA}\nadded\t{B_JAVA}\n")
}

/// The decisive case (#2459). Under `reached_by: [spec_fixture]`, the
/// standard's edge onto every file reaches none of the scope, so the file the
/// change adds under `b/` is ungoverned and the one under `a/` is not. The
/// same taxonomy with the entry written as a plain string gives no finding,
/// so the list decides the result and not the fixture.
#[test]
fn a_scope_entry_that_lists_kinds_counts_only_their_edges() {
    let listed = reached_by_run(&taxonomy_text(REACHED_BY), &both_added());
    assert_eq!(
        sorted_paths(&listed),
        [B_JAVA],
        "only the file no spec governs: {:?}",
        findings(&listed)
    );
    let plain = reached_by_run(&entry_as("scope-reached-by-src/**"), &both_added());
    assert_eq!(
        sorted_paths(&plain),
        Vec::<&str>::new(),
        "a plain entry counts the standard's edge: {:?}",
        findings(&plain)
    );
}

/// A listed abstract kind admits every kind that descends from it, as a
/// relation endpoint does, and still refuses a kind outside it.
#[test]
fn a_listed_abstract_kind_admits_the_kinds_below_it() {
    let parent = entry_as("{pattern: scope-reached-by-src/**, reached_by: [component_fixture]}");
    let run = reached_by_run(&parent, &both_added());
    assert_eq!(
        sorted_paths(&run),
        [B_JAVA],
        "the spec's edge reaches a/, the standard's reaches nothing: {:?}",
        findings(&run)
    );
}

/// A list of two kinds admits an edge from either one. Each document here is
/// of one listed kind, so a test that asked every listed kind of one document
/// would admit no edge and report both files (#2459).
#[test]
fn a_list_of_two_kinds_admits_an_edge_from_either() {
    let both = entry_as(
        "{pattern: scope-reached-by-src/**, reached_by: [spec_fixture, standard_fixture]}",
    );
    let run = reached_by_run(&both, &both_added());
    assert_eq!(
        sorted_paths(&run),
        Vec::<&str>::new(),
        "the standard's edge governs b/: {:?}",
        findings(&run)
    );
}

/// The removal half reads a prior entry toward a listed scope entry only where
/// the prior document's kind is admitted. The prior standard governed every
/// file, as it does now, and `b/` has no spec, so `b/B.java` stood ungoverned
/// under the list before the change too: no finding. A rule that counted the
/// standard's prior entry would report a file the change did not touch.
#[test]
fn a_prior_entry_of_an_unlisted_kind_is_no_removal() {
    let run = reached_by_run(
        &taxonomy_text(REACHED_BY),
        &prior_line(STANDARD, REACHED_BY_BEFORE),
    );
    assert_eq!(
        sorted_paths(&run),
        Vec::<&str>::new(),
        "{:?}",
        findings(&run)
    );
}

/// The removal half: the spec's prior version also governed `b/`, and the
/// change drops it, so `b/B.java` loses the one edge of a listed kind.
#[test]
fn a_dropped_entry_of_a_listed_kind_is_a_removal() {
    let run = reached_by_run(
        &taxonomy_text(REACHED_BY),
        &prior_line(SPEC, REACHED_BY_BEFORE),
    );
    let found = findings(&run);
    assert_eq!(sorted_paths(&run), [B_JAVA], "{found:?}");
    assert!(
        found[0].1.contains(SPEC),
        "the finding names the spec: {found:?}"
    );
}

/// A deleted document has no census row, so the removal half classifies its
/// prior version with the taxonomy. A standard the change deletes is a
/// `standard_fixture` by its shelf, and is no removal. A document at a path no
/// shelf places cannot be classified, so its prior entry counts, as every
/// prior entry did before kind lists.
#[test]
fn a_deleted_document_is_classified_by_the_taxonomy_and_counts_where_it_cannot_be() {
    let retired = format!(
        "prior\tscope-reached-by/standards/retired.md\t{}\n",
        fixtures_dir()
            .join(REACHED_BY_BEFORE)
            .join("retired.md")
            .display()
    );
    let run = reached_by_run(&taxonomy_text(REACHED_BY), &retired);
    assert_eq!(
        sorted_paths(&run),
        Vec::<&str>::new(),
        "a deleted standard: {:?}",
        findings(&run)
    );
    let loose = format!(
        "prior\tscope-reached-by-elsewhere/loose.md\t{}\n",
        fixtures_dir()
            .join(REACHED_BY_BEFORE)
            .join("loose.md")
            .display()
    );
    let run = reached_by_run(&taxonomy_text(REACHED_BY), &loose);
    assert_eq!(
        sorted_paths(&run),
        [B_JAVA],
        "a deleted document no shelf places: {:?}",
        findings(&run)
    );
}

// A scope entry with a folder marker (#2460).
//
// The corpus is `fixtures/scope-marker/`, and its taxonomy and tree are
// described in `fixtures/scope-marker.taxonomy.yml`. The entry declares
// `marker: pom.xml`, so the unit of a file is the deepest folder above it that
// holds a `pom.xml`. Each case that rewrites the entry replaces its one line,
// so the corpus, the tree and the change stay the same and only the entry
// differs.

const MARKER: &str = "scope-marker";

/// The one document of the corpus.
const MARKER_HELD: [&str; 1] = ["scope-marker/specs/spec.md"];

const MARKER_SPEC: &str = "scope-marker/specs/spec.md";
const MARKER_BEFORE: &str = "scope-marker-before";

/// The one line of the fixture taxonomy that declares the scope entry.
const MARKED: &str = "      - {pattern: scope-marker-src/**, marker: pom.xml}\n";

/// The fixture taxonomy with the scope entry written as `entries`, one or
/// more lines of the `scope` sequence.
fn marker_entries(entries: &[&str]) -> String {
    let text = taxonomy_text(MARKER);
    assert_eq!(
        text.matches(MARKED).count(),
        1,
        "the fixture declares the entry once"
    );
    let lines: String = entries
        .iter()
        .map(|entry| format!("      - {entry}\n"))
        .collect();
    text.replacen(MARKED, &lines, 1)
}

/// The fixture taxonomy with the entry written as a plain pattern string.
fn unmarked() -> String {
    marker_entries(&["scope-marker-src/**"])
}

fn marker_run(source: &str, lines: &str) -> Run {
    let change = unbound(lines).bind(|path| MARKER_HELD.contains(&path));
    run_over(MARKER, source, &context(change), &mut Cache::disabled())
}

/// An `added` line for each file, under `scope-marker-src/`.
fn adds(files: &[&str]) -> String {
    files
        .iter()
        .map(|file| format!("added\tscope-marker-src/{file}\n"))
        .collect()
}

/// The change that adds the module `b/`: its marker and its two sources.
fn module_b() -> String {
    adds(&["b/pom.xml", "b/B1.java", "b/B2.java"])
}

/// The decisive case (#2460). A change that adds a module that nothing
/// reaches gives one finding for the module, at its folder, and not one for
/// each file. The same taxonomy with the entry written as a plain string
/// gives three, so the marker decides the count and not the fixture.
#[test]
fn a_new_module_that_nothing_reaches_is_one_finding_under_a_marker() {
    let marked = marker_run(&taxonomy_text(MARKER), &module_b());
    let found = findings(&marked);
    assert_eq!(sorted_paths(&marked), ["scope-marker-src/b"], "{found:?}");
    assert!(
        found[0].1.contains("`pom.xml`") && found[0].1.contains("3 files"),
        "the finding names the marker and counts the files: {found:?}"
    );
    let plain = marker_run(&unmarked(), &module_b());
    assert_eq!(
        sorted_paths(&plain),
        [
            "scope-marker-src/b/B1.java",
            "scope-marker-src/b/B2.java",
            "scope-marker-src/b/pom.xml"
        ],
        "a plain entry reads per file: {:?}",
        findings(&plain)
    );
}

/// A file added to a module that stood before the change, with nothing
/// reaching it, is old debt at module grain: no finding under the marker. The
/// plain entry reads it as new debt at file grain.
#[test]
fn a_file_added_to_a_standing_module_that_nothing_reaches_is_old_debt() {
    let lines = adds(&["c/C2.java"]);
    let marked = marker_run(&taxonomy_text(MARKER), &lines);
    assert_eq!(
        sorted_paths(&marked),
        Vec::<&str>::new(),
        "{:?}",
        findings(&marked)
    );
    let plain = marker_run(&unmarked(), &lines);
    assert_eq!(
        sorted_paths(&plain),
        ["scope-marker-src/c/C2.java"],
        "{:?}",
        findings(&plain)
    );
}

/// A file added to a module that an edge reaches in part is read per file, as
/// it is with no marker.
#[test]
fn a_file_added_to_a_partly_reached_module_is_read_per_file() {
    let run = marker_run(&taxonomy_text(MARKER), &adds(&["d/D2.java"]));
    assert_eq!(
        sorted_paths(&run),
        ["scope-marker-src/d/D2.java"],
        "{:?}",
        findings(&run)
    );
}

/// The removal half at module grain. The spec's prior version governed
/// `c/**`, and the change drops it, so the three files of `c/` lose their
/// last edge: one finding at the module, naming the spec. The plain entry
/// gives one finding for each file.
#[test]
fn a_module_that_loses_its_last_edge_is_one_finding_under_a_marker() {
    let lines = prior_line(MARKER_SPEC, MARKER_BEFORE);
    let marked = marker_run(&taxonomy_text(MARKER), &lines);
    let found = findings(&marked);
    assert_eq!(sorted_paths(&marked), ["scope-marker-src/c"], "{found:?}");
    assert!(
        found[0].1.contains(MARKER_SPEC),
        "names the spec: {found:?}"
    );
    let plain = marker_run(&unmarked(), &lines);
    assert_eq!(
        sorted_paths(&plain),
        [
            "scope-marker-src/c/C1.java",
            "scope-marker-src/c/C2.java",
            "scope-marker-src/c/pom.xml"
        ],
        "{:?}",
        findings(&plain)
    );
}

/// A nested module is its own unit. A change that adds `e/` and `e/sub/`,
/// each with its marker, gives one finding for each.
#[test]
fn a_nested_module_is_its_own_unit() {
    let lines = adds(&["e/pom.xml", "e/E.java", "e/sub/pom.xml", "e/sub/S.java"]);
    let run = marker_run(&taxonomy_text(MARKER), &lines);
    assert_eq!(
        sorted_paths(&run),
        ["scope-marker-src/e", "scope-marker-src/e/sub"],
        "{:?}",
        findings(&run)
    );
}

/// Where two admitting entries declare markers, the deepest unit wins. The
/// first entry makes `e/` a unit by `E.java`, and the second makes `e/sub/` a
/// unit by `pom.xml`, so `S.java` belongs to `e/sub` whatever the order.
#[test]
fn the_deepest_unit_of_two_marked_entries_wins() {
    let lines = adds(&["e/pom.xml", "e/E.java", "e/sub/pom.xml", "e/sub/S.java"]);
    for entries in [
        [
            "{pattern: scope-marker-src/e/**, marker: E.java}",
            "{pattern: scope-marker-src/**, marker: pom.xml}",
        ],
        [
            "{pattern: scope-marker-src/**, marker: pom.xml}",
            "{pattern: scope-marker-src/e/**, marker: E.java}",
        ],
    ] {
        let run = marker_run(&marker_entries(&entries), &lines);
        assert_eq!(
            sorted_paths(&run),
            ["scope-marker-src/e", "scope-marker-src/e/sub"],
            "{entries:?}: {:?}",
            findings(&run)
        );
    }
}

/// A unit that a change both adds and empties of its last edge is one
/// finding. The spec's prior version governed the two sources of `b/`, and the
/// change drops them and adds `b/pom.xml`, so the added half and the removal
/// half each read the unit `b`. The rule reports it once, as the added half.
#[test]
fn a_unit_that_both_halves_read_is_reported_once() {
    let lines = format!(
        "{}{}",
        adds(&["b/pom.xml"]),
        prior_line(MARKER_SPEC, "scope-marker-before-b")
    );
    let run = marker_run(&taxonomy_text(MARKER), &lines);
    let found = findings(&run);
    assert_eq!(sorted_paths(&run), ["scope-marker-src/b"], "{found:?}");
    assert!(
        found[0].1.contains("1 file"),
        "the added half reports it: {found:?}"
    );
}

/// A file's unit comes from an entry that admits the file. The second entry
/// admits `e/sub/pom.xml` alone, so it makes `e/sub` a unit of one file, and
/// `S.java`, which only the first entry admits, stays in the first entry's
/// unit `e`. A reader that asked every marked entry for a unit, admitted or
/// not, would move `S.java` into `e/sub`.
#[test]
fn a_unit_comes_from_an_entry_that_admits_the_file() {
    let lines = adds(&["e/pom.xml", "e/E.java", "e/sub/pom.xml", "e/sub/S.java"]);
    let run = marker_run(
        &marker_entries(&[
            "{pattern: scope-marker-src/e/**, marker: E.java}",
            "{pattern: scope-marker-src/e/sub/pom.xml, marker: pom.xml}",
        ]),
        &lines,
    );
    let found = findings(&run);
    assert_eq!(
        sorted_paths(&run),
        ["scope-marker-src/e", "scope-marker-src/e/sub"],
        "{found:?}"
    );
    let message = |path: &str| {
        found
            .iter()
            .find(|(at, _)| *at == path)
            .map(|(_, message)| *message)
            .expect("a finding at the unit")
    };
    assert!(
        message("scope-marker-src/e").contains("3 files"),
        "{found:?}"
    );
    assert!(
        message("scope-marker-src/e/sub").contains("1 file "),
        "{found:?}"
    );
}
