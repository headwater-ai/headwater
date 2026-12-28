// SPDX-License-Identifier: Apache-2.0
//! The verdict ledger: a rule whose verdicts moved while its `VERSION` did not.
//!
//! `VERSION` is the one component of a cache key that no input supplies
//! ([`headwater_check::scope`] says why). An author raises it by hand when a
//! rule starts to decide something else, and a warm cache keeps serving the
//! earlier edition's verdicts to anyone whose author forgot. That happened to
//! `link.fragment.unresolved`, to `identifier.claim.missing` and to
//! `relation.target.suspect` (#952, #1105). Every other test of this workspace
//! runs under one binary, so none of them could see it: a cold run and a warm
//! run of the same compiled rule agree.
//!
//! `fixtures/editions-ledger/` records one row for each rule over each
//! recorded corpus it reaches: the rule's `VERSION`, a fingerprint of the
//! corpus, and a digest of every verdict the rule reaches there. Each row is
//! one file, `<rule>/<corpus label>.row`, which holds one line of four fields
//! separated by tabs: `VERSION`, fingerprint, digest and instance count. The
//! path gives the rule and the corpus, and a label that holds `/` is a
//! subdirectory. So two changes conflict as text only where they touch the
//! same rule over the same corpus: two new rules, a raised `VERSION` beside
//! another, and a new corpus beside a raise all merge (#2429). A file of
//! another shape, or one that does not hold one line, fails as an unreadable
//! row. The directory is not under `fixtures/editions/`, because the corpus
//! `editions/governs-suspect` reads that directory and its fingerprint would
//! move each time the ledger is written. The digest is
//! over what a cache would store for each instance: the instance's identity
//! (its grain and the paths it read, without their byte hashes) and
//! [`headwater_check::cached_form`] of its outcome. A skip is not cached and is
//! digested as the word `skipped`. So a message, a remediation or a patch that
//! changes moves the digest too, because a cache stores those. The fingerprint
//! is over the bytes of every file in the corpus's input directory, its
//! taxonomy, its lock string, its clock and its observations.
//!
//! The test recomputes the ledger and compares it row by row:
//!
//! - a digest that moved while neither `VERSION` nor the fingerprint moved
//!   fails, names the rule, the file that declares it and the corpus, and
//!   **fails under `HEADWATER_BLESS` too**. `DEVELOPING.md` tells an author to
//!   re-record with a blanket `HEADWATER_BLESS=1 cargo test -p
//!   headwater-check`, and a bless that rewrote this row would ship exactly
//!   the #952 defect;
//! - a `VERSION` that moved and a row that is new fail outside bless and are
//!   re-recorded under it;
//! - a corpus whose fingerprint moved at an unchanged `VERSION` is replayed:
//!   the test rebuilds the corpus from git as the ledger recorded it, at the
//!   commit that last wrote the ledger, and runs this binary over it. Where
//!   that replay reaches the recorded digest and count, the corpus moved the
//!   verdicts, so the row fails outside bless and is re-recorded under it. An
//!   author who edits a recorded corpus re-records it without raising any
//!   `VERSION`. Where the replay reaches anything else, the code moved them
//!   too, and the row **fails under bless too**, as the first arm does. A
//!   corpus that git cannot rebuild with the recorded fingerprint fails in
//!   both modes as well, because nothing can tell the two edits apart
//!   (HW-OBL-0222);
//! - a row that reached no instance fails outside bless, because it pins
//!   nothing, and bless drops it.
//!
//! What the ledger cannot see: a change that no recorded corpus exercises, a
//! rule with no instance on any of them (listed in [`UNCOVERED`] with the
//! reason), and a change visible only against a warm cache that an older
//! binary wrote. The last is the digest over the compiled rule
//! that
//! [HW-OBL-0074](../../../../docs/obligations/0074-a-check-version-is-raised-by-hand-and-nothing-catches-a-stale.md)
//! asks for. The ledger approximates it over fixtures and does not close it.
//! A corpus that reads a file outside its input directory and its taxonomy
//! would report an edit to that file as a rule change, and bless would refuse
//! it. Its replay would also lack that file. None of the recorded corpora
//! below reads one.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-check --test main editions::
//!
//! Read the diff before committing it. A re-recorded row is a rule that now
//! decides something else. Bless writes only a file whose bytes change,
//! removes the file of a row that pins nothing, and removes a directory left
//! empty. A branch that merges `main` after another branch added rows runs
//! the same command after the merge, and commits what it moves.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{
    adoption, agent_budget, attribute_diverged, basis, body_changed, citation, command, corpora,
    coverage, dependency, document_untyped, endpoint, freshness, front_matter_missing,
    generated_unclaimed, harvest, harvest_live, import_pin, initial_dependency, layout_held,
    lock_stale, outside_root, overlay_unread, pin, reciprocity, register, scope_unmatched,
    scope_unreached, shelf_unread, surface, suspect, target, verification, Cache, Context, Date,
    Declared, Observation, Observations, Outcome, Register, Run, Severity, Shape, RULES,
};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_yaml::Mapping;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The rules whose instance is an edge. The issue this ledger exists for is
/// one of them, and each must pin at least one verdict.
const EDGE_RULES: [&str; 10] = [
    target::RULE,
    suspect::RULE,
    body_changed::RULE,
    reciprocity::RULE,
    attribute_diverged::RULE,
    endpoint::RULE,
    dependency::RULE,
    initial_dependency::RULE,
    basis::RULE,
    verification::RULE,
];

/// The rules no recorded corpus reaches, each with the reason. A rule here has
/// no ledger row, so a change to what it decides passes this test. The list is
/// held honest from both sides: a rule that gains an instance must leave it.
const UNCOVERED: &[(&str, &str)] = &[
    (
        document_untyped::RULE,
        "it runs only where a control of the lock names it (HW-DR-0148), and no recorded \
         corpus names one; its cases are unit tests in src/document_untyped.rs and the CLI \
         cases in cli/tests/document_untyped.rs",
    ),
    (
        front_matter_missing::RULE,
        "it runs only where a control of the lock names it (HW-DR-0148), and no recorded \
         corpus names one; its cases are unit tests in src/front_matter_missing.rs and the CLI \
         cases in cli/tests/front_matter_missing.rs",
    ),
    (
        freshness::WINDOW,
        "it runs only where a control of the lock names it (HW-DR-0161), and no recorded \
         corpus names one; its cases are unit tests in src/freshness.rs and the CLI cases in \
         cli/tests/freshness.rs",
    ),
    (
        freshness::FUTURE,
        "it runs only where a control of the lock names it (HW-DR-0161), and no recorded \
         corpus names one; its cases are unit tests in src/freshness.rs and the CLI cases in \
         cli/tests/freshness.rs",
    ),
    (
        layout_held::RULE,
        "it runs only where a control of the lock names it (HW-DR-0148), and no recorded \
         corpus names one; its cases are unit tests in headwater-meta's src/layout.rs and the \
         CLI cases in cli/tests/layout_held.rs",
    ),
    (
        generated_unclaimed::RULE,
        "the caller that reads the projection declarations injects its set, and no run of this \
         crate does, so it makes no instance here; its cases are unit tests in \
         src/generated_unclaimed.rs and the CLI cases in cli/tests/generated_unclaimed.rs",
    ),
    (
        surface::RULE,
        "its cases are unit tests in src/surface.rs, and no recorded corpus declares a \
         `surface` and an adopter shelf",
    ),
    (
        command::RULE,
        "its cases are unit tests in src/command.rs, and no recorded corpus declares a \
         `surface` and an adopter shelf",
    ),
    (
        coverage::RULE,
        "the runner reaches it outside any instance, so no cache entry holds its verdict",
    ),
    (
        outside_root::RULE,
        "the runner reaches it from the census outside any instance, so no cache entry holds \
         its verdict; its cases are in tests/outside_root.rs",
    ),
    (
        pin::RULE,
        "the runner reaches it from the vendored package outside any instance, so no cache \
         entry holds its verdict; its cases are unit tests in src/pin.rs and the CLI case in \
         cli/tests/publish.rs",
    ),
    (
        lock_stale::RULE,
        "the runner reaches it from the lock and its sources outside any instance, so no cache \
         entry holds its verdict; its cases are unit tests in src/lock_stale.rs and the CLI \
         cases in cli/tests/lock_stale.rs",
    ),
    (
        overlay_unread::RULE,
        "the runner reaches it from the declaration and the tree outside any instance, so no \
         cache entry holds its verdict; its cases are the CLI cases in \
         cli/tests/overlay_block.rs",
    ),
    (
        shelf_unread::RULE,
        "the runner reaches it from the overlay and the corpus roots outside any instance, so no \
         cache entry holds its verdict; its cases are the CLI cases in \
         cli/tests/shelf_unread.rs",
    ),
    (
        agent_budget::RULE,
        "the runner reaches it from the agent rule measurement the caller took, outside any \
         instance, so no cache entry holds its verdict; its cases are unit tests in \
         src/agent_budget.rs and the CLI cases in cli/tests/agent_rules.rs",
    ),
    (
        scope_unmatched::RULE,
        "the runner reaches it from the governed scope reading the caller took against the \
         tree, outside any instance, so no cache entry holds its verdict; its cases are unit \
         tests in src/scope_unmatched.rs and the CLI cases in cli/tests/scope_unmatched.rs",
    ),
    (
        scope_unreached::RULE,
        "it runs only where a control of the lock names it (HW-DR-0148), and no recorded \
         corpus names one; the runner reaches it from the governed scope outside any instance, \
         so no cache entry holds its verdict; its cases are in tests/scope_unreached.rs and \
         the CLI cases in cli/tests/scope_unreached.rs",
    ),
    (
        citation::RULE,
        "the runner reaches it from the citations the graph build read in the files of a \
         citation scope, outside any instance, so no cache entry holds its verdict; its cases \
         are in tests/citation_undeclared.rs and the CLI cases in cli/tests/citation_fix.rs",
    ),
    (
        harvest::RULE,
        "the runner reaches it from the pinned exports the caller read, outside any instance, \
         so no cache entry holds its verdict; its cases are unit tests in src/harvest.rs and the \
         CLI cases in cli/tests/harvest.rs",
    ),
    (
        harvest_live::UNREAD,
        "the runner reaches it from the live harvests entries the caller read, outside any \
         instance, so no cache entry holds its verdict; its cases are unit tests in \
         src/harvest_live.rs and the CLI cases in cli/tests/harvest_live.rs",
    ),
    (
        harvest_live::CYCLE,
        "the runner reaches it from the live harvests entries the caller read, outside any \
         instance, so no cache entry holds its verdict; its cases are unit tests in \
         src/harvest_live.rs and the CLI cases in cli/tests/harvest_live.rs",
    ),
    (
        harvest_live::OUTSIDE,
        "the runner reaches it from the export the caller derives from the sibling corpus on \
         each run, outside any instance, so no cache entry holds its verdict; its cases are \
         unit tests in src/harvest_live.rs and the CLI cases in cli/tests/harvest_live.rs",
    ),
    (
        harvest::UNSTATED,
        "the runner reaches it from the pinned exports the caller read, outside any instance, \
         so no cache entry holds its verdict; its cases are unit tests in src/harvest.rs and the \
         CLI cases in cli/tests/harvest_schemes.rs",
    ),
    (
        corpora::CLASH,
        "the runner reaches it from the corpora the caller found in the repository, outside any \
         instance, so no cache entry holds its verdict; its cases are unit tests in \
         src/corpora.rs and the CLI cases in cli/tests/corpora.rs",
    ),
    (
        corpora::UNREAD,
        "the runner reaches it from the corpora the caller found in the repository, outside any \
         instance, so no cache entry holds its verdict; its cases are unit tests in \
         src/corpora.rs and the CLI cases in cli/tests/corpora.rs",
    ),
    (
        import_pin::RULE,
        "the runner reaches it from the imports snapshots the caller read, outside any instance, \
         so no cache entry holds its verdict; its cases are unit tests in src/import_pin.rs and \
         the CLI cases in cli/tests/import_pin.rs",
    ),
    (
        register::DISPOSITION,
        "the runner reaches it from the taxonomy outside any instance, so no cache entry \
         holds its verdict",
    ),
    (
        register::MECHANISM,
        "the runner reaches it from the taxonomy outside any instance, so no cache entry \
         holds its verdict",
    ),
    (
        register::OBSERVATION,
        "the runner reaches it from the snapshot outside any instance, so no cache entry \
         holds its verdict",
    ),
    (
        adoption::RULE,
        "the runner reaches it from the lock outside any instance, so no cache entry holds \
         its verdict",
    ),
];

/// Why a rule may report an error that carries no patch.
///
/// [The check layer](../../../../docs/spec/check-layer.md#fixability) states two
/// grounds for an error, and HW-DR-0142 rules them. A patch is not one of the
/// grounds: a defect whose remedy is mechanical is an error, and the engine may
/// still write nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ground {
    /// The remedy is mechanical and total: one correction is right and no
    /// author has to choose it, even where this engine does not write it.
    Mechanical,
    /// The document does not give a value that its declaration requires or
    /// admits: a required value is absent, or a value is present that the
    /// declaration does not admit. Somebody has to write the right value.
    /// HW-DR-0168 reads the subject as what a declaration covers, and not
    /// only a document: a lock entry, a declared path, and an entry under the
    /// corpus root that `corpus.root` requires read.
    DeclaredValue,
}

/// Every rule that reports an error with no patch, with its ground.
///
/// [`every_unpatched_error_states_its_ground`] holds the table from both
/// sides. A rule that reports an error with no patch on a recorded corpus and
/// is not here fails, and so does a rule in [`UNCOVERED`] whose declaring file
/// can report an error. An entry must be a rule in [`RULES`], and an entry that
/// no recorded corpus reaches is allowed only for a rule in [`UNCOVERED`].
///
/// The table pins this engine's own severities. If a generated check comes to
/// read its severity from the taxonomy (HW-OBL-0076), an adopter can raise a
/// rule to an error that this table does not list, and the table still pins
/// only the defaults.
const GROUNDS: &[(&str, Ground)] = &[
    // A lapsed `until` is a date that the adoption block no longer admits on
    // the run's clock: move it, or close the pairs and delete the task.
    ("adoption.task.expired", Ground::DeclaredValue),
    // Two schemes that one string fits: the namespace or the pattern changes.
    ("corpus.identifier.clash", Ground::DeclaredValue),
    // An entry under the corpus root that the census could not read and no
    // exclusion names: `corpus.root` requires it read, and `corpus.exclude`
    // admits it unread only where it names it (HW-DR-0168).
    ("census.entry.unread", Ground::DeclaredValue),
    // The source pin names no readable export or snapshot at its path.
    ("corpus.search.unread", Ground::DeclaredValue),
    ("facet.required.missing", Ground::DeclaredValue),
    // A blank value, or a sequence where the declaration says `string`.
    ("facet.value.blank", Ground::DeclaredValue),
    ("facet.value.not_permitted", Ground::DeclaredValue),
    // Delete the marker line: the file is not one a declaration writes.
    ("generated.marker.unclaimed", Ground::Mechanical),
    ("harvest.live.cycle", Ground::DeclaredValue),
    ("harvest.live.outside_export", Ground::DeclaredValue),
    ("harvest.live.unread", Ground::DeclaredValue),
    ("harvest.pin.schemes_unstated", Ground::DeclaredValue),
    ("harvest.pin.unread", Ground::DeclaredValue),
    ("identifier.pattern.not_met", Ground::DeclaredValue),
    ("identifier.unusable", Ground::DeclaredValue),
    ("import.pin.unread", Ground::DeclaredValue),
    // A contraction whose expansion a reader of the sentence settles, and a
    // British spelling: the error half of the rule, with no patch on that path.
    ("language.controlled.not_met", Ground::Mechanical),
    ("language.outside_root.refused", Ground::DeclaredValue),
    // A retired term that names its replacement.
    ("language.retired_term.used", Ground::Mechanical),
    // Join the lines of a block written over more than one.
    ("language.source_form.not_met", Ground::Mechanical),
    ("lifecycle.state.not_admitted", Ground::DeclaredValue),
    // Set the state that the edge sets.
    ("lifecycle.state.not_set_by_edge", Ground::Mechanical),
    // The check layer's dead references: repoint the reference, or restore
    // what it named.
    ("link.fragment.unresolved", Ground::Mechanical),
    ("link.identifier.mismatch", Ground::Mechanical),
    ("link.path.unresolved", Ground::Mechanical),
    // `reconstructed` owes `reconstructed_from`, and a kind that requires
    // `evidence_basis` owes it: a required value is absent, on the terms of
    // `warrant.acceptance.unpaired` (#2376).
    ("provenance.member.missing", Ground::DeclaredValue),
    // A member outside the closed set of seven, or of another kind: a value
    // the engine's declaration of the block does not admit (HW-OBL-0030).
    ("provenance.shape.invalid", Ground::DeclaredValue),
    ("relation.declaration.unusable", Ground::DeclaredValue),
    ("relation.endpoint.not_permitted", Ground::DeclaredValue),
    // The far half is owed. The engine writes it on every path but two: the edge
    // names its own document, or the document that wrote it has a blank `id`.
    ("relation.reciprocity.missing", Ground::Mechanical),
    ("relation.scope.unmatched", Ground::DeclaredValue),
    ("relation.target.is_source", Ground::DeclaredValue),
    ("relation.target.unresolved", Ground::Mechanical),
    // Add the heading: src/placeholder.rs says why adding it is the one
    // repair, and the content under it is a person's to write.
    ("section.required.missing", Ground::Mechanical),
    ("shelf.bound_facet.disagrees", Ground::DeclaredValue),
    ("shelf.discriminator.unresolved", Ground::DeclaredValue),
    // Remove the restated key: it says nothing the shelf does not.
    ("shelf.placement_is_primary", Ground::Mechanical),
    // A path token or a program that the consumer surface does not declare.
    ("surface.command.undeclared", Ground::DeclaredValue),
    ("surface.local_path.instructed", Ground::DeclaredValue),
    // Resolve again, or vendor again: one output follows from the sources.
    ("taxonomy.lock.stale", Ground::Mechanical),
    ("taxonomy.pin.diverged", Ground::Mechanical),
];

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The ledger directory, relative to the crate: one `<rule>/<corpus>.row`
/// file for each row (#2429).
const LEDGER: &str = "fixtures/editions-ledger";

fn ledger_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(LEDGER)
}

fn load_map(path: &Path) -> Mapping {
    let source = std::fs::read_to_string(path).expect("the fixture taxonomy");
    headwater_yaml::load(&source)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone()
}

/// What one recorded corpus is run with. Each keeps the clock and the lock
/// string of the test that owns the corpus, so a verdict here is the verdict
/// that test records.
struct Recorded {
    /// The name a ledger message prints, relative to `fixtures/`.
    label: &'static str,
    /// The corpus base, relative to the fixtures root the run reads.
    base: &'static str,
    name: &'static str,
    taxonomy: &'static str,
    /// The lock string, or `None` for the hex of the taxonomy's own bytes.
    lock: Option<&'static str>,
    clock: &'static str,
    observations: Observations,
    /// Whether the run reads `check-rule` anchors and the claim store under
    /// the base, as `tests/fixtures.rs` does for the check tree.
    full: bool,
    /// The directory whose every file the run can read, relative to the
    /// fixtures root. See [`fingerprint`].
    inputs: &'static str,
}

fn recorded() -> Vec<Recorded> {
    vec![
        Recorded {
            label: "check",
            base: "",
            name: "check",
            taxonomy: "check.taxonomy.yml",
            lock: None,
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: true,
            inputs: "check",
        },
        Recorded {
            label: "terminal-dependency",
            base: "",
            name: "terminal-dependency",
            taxonomy: "terminal-dependency.taxonomy.yml",
            lock: Some("sha256:terminal-dependency-fixture"),
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: false,
            inputs: "terminal-dependency",
        },
        Recorded {
            label: "state-set-twice",
            base: "",
            name: "state-set-twice",
            taxonomy: "state-set-twice.taxonomy.yml",
            lock: Some("sha256:state-set-twice-fixture"),
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: false,
            inputs: "state-set-twice",
        },
        // The corpus of `lifecycle.state.not_set_by_edge`, which reaches both
        // directions of an edge, a finding with a patch and one with none, and
        // two skips. It is its own corpus rather than one more rule on a shared
        // one (HW-OBL-0222, #1198).
        Recorded {
            label: "state-not-set-by-edge",
            base: "",
            name: "state-not-set-by-edge",
            taxonomy: "state-not-set-by-edge.taxonomy.yml",
            lock: Some("sha256:state-not-set-by-edge-fixture"),
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: false,
            inputs: "state-not-set-by-edge",
        },
        // The corpus of `relation.pair.invalid`: a conflict both ends declare,
        // a one-sided one, a superseded end, a relation with no condition, a
        // condition over a facet other than the state facet, and one over two
        // facets that holds at one end alone (HW-OBL-0042, #1491).
        Recorded {
            label: "conflicting-pair",
            base: "",
            name: "conflicting-pair",
            taxonomy: "conflicting-pair.taxonomy.yml",
            lock: Some("sha256:conflicting-pair-fixture"),
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: false,
            inputs: "conflicting-pair",
        },
        // The corpus of `relation.pair.invalid` where a third document settles
        // a held pair: a live winner that overrides one end and links the
        // other, through either half, and the winners that settle nothing (a
        // superseded one, a draft, and one that never links the other end)
        // (#1541).
        Recorded {
            label: "adjudicated-pair",
            base: "",
            name: "adjudicated-pair",
            taxonomy: "adjudicated-pair.taxonomy.yml",
            lock: Some("sha256:adjudicated-pair-fixture"),
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: false,
            inputs: "adjudicated-pair",
        },
        // The corpus of `relation.target.is_source`: an entry that names its
        // own document through either half, a control that names another
        // document, and a self-path that binds to nothing (#1232). Five
        // `code_path` anchors: two literals onto the declaring file, one of
        // them spelled in a non-canonical form, which are reported, and a
        // literal onto another file, a wildcard over the own file and a list
        // that holds it, which pass (#1350).
        // The corpus of `relation.attribute.diverged`, and of the scope that
        // `relation.reciprocity.missing` copies into a back-link (#1721).
        Recorded {
            label: "overrides-scope",
            base: "",
            name: "overrides-scope",
            taxonomy: "overrides-scope.taxonomy.yml",
            lock: Some("sha256:overrides-scope-fixture"),
            clock: "2026-11-30",
            observations: Observations::empty(),
            full: false,
            inputs: "overrides-scope",
        },
        Recorded {
            label: "self-target",
            base: "",
            name: "self-target",
            taxonomy: "self-target.taxonomy.yml",
            lock: Some("sha256:self-target-fixture"),
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: false,
            inputs: "self-target",
        },
        Recorded {
            label: "acceptance-criterion-proven",
            base: "",
            name: "acceptance-criterion-proven",
            taxonomy: "acceptance-criterion-proven.taxonomy.yml",
            lock: Some("sha256:verification-suspect-fixture"),
            clock: "2026-08-12",
            // A snapshot whose digest is not the criterion's, so the rule
            // reaches its suspect arm and a finding with a message.
            observations: Observations::of(vec![Observation::Verification {
                verification: "ACP-FIX-verification-one".to_string(),
                commit: "788885a9".to_string(),
                criterion_digest: "sha256:0".to_string(),
            }]),
            full: false,
            inputs: "acceptance-criterion-proven",
        },
        // A shelf path that binds a facet to a folder, and three contracts on
        // it: one agrees, one disagrees and one states no value (#2101).
        Recorded {
            label: "bound-facet",
            base: "",
            name: "bound-facet",
            taxonomy: "bound-facet.taxonomy.yml",
            lock: Some("sha256:bound-facet-fixture"),
            clock: "2026-11-26",
            observations: Observations::empty(),
            full: false,
            inputs: "bound-facet",
        },
        // The corpus of `census.entry.unread`: a note whose front matter is
        // never closed, beside one that loads and one with none (#1737).
        Recorded {
            label: "entry-unread",
            base: "",
            name: "entry-unread",
            taxonomy: "entry-unread.taxonomy.yml",
            lock: Some("sha256:entry-unread-fixture"),
            clock: "2026-12-15",
            observations: Observations::empty(),
            full: false,
            inputs: "entry-unread",
        },
        // The corpus of `warrant.evidence.absent` and
        // `provenance.member.missing` (#2376). The `remote_item` resolver of
        // its own test is not here, so the withheld claim reads as a dead edge.
        Recorded {
            label: "evidence-absent",
            base: "",
            name: "evidence-absent",
            taxonomy: "evidence-absent.taxonomy.yml",
            lock: Some("sha256:evidence-absent-fixture"),
            clock: "2026-08-12",
            observations: Observations::empty(),
            full: false,
            inputs: "evidence-absent",
        },
        // The corpus of `lifecycle.successor.absent` (#2404). The `remote_item`
        // resolver of its own test is not here, so the withheld target reads as
        // one that does not resolve.
        Recorded {
            label: "successor-absent",
            base: "",
            name: "successor-absent",
            taxonomy: "successor-absent.taxonomy.yml",
            lock: Some("sha256:successor-absent-fixture"),
            clock: "2026-12-27",
            observations: Observations::empty(),
            full: false,
            inputs: "successor-absent",
        },
        Recorded {
            label: "editions/governs-suspect",
            base: "editions",
            name: "governs-suspect",
            taxonomy: "governs-suspect.taxonomy.yml",
            lock: Some("sha256:editions-governs-suspect"),
            clock: "2026-09-24",
            observations: Observations::empty(),
            full: false,
            inputs: "editions",
        },
    ]
}

/// The lock string a recorded corpus runs with, read from `root`.
fn lock_of(recorded: &Recorded, root: &Path) -> String {
    match recorded.lock {
        Some(lock) => lock.to_string(),
        None => {
            let source = std::fs::read(root.join(recorded.taxonomy)).expect("the fixture taxonomy");
            headwater_hash::hex(&source)
        }
    }
}

/// One recorded corpus run under this binary, read from `root`: the fixtures
/// directory, or a copy of it that git rebuilt (see [`replay`]).
fn run(recorded: &Recorded, root: &Path) -> Run {
    let corpus = Corpus::new(root.join(recorded.base), recorded.name);
    let lock = lock_of(recorded, root);
    let root = load_map(&root.join(recorded.taxonomy));
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let declarations = Declarations::read(&root).expect("the declarations read");
    let register = Register::read(&root).expect("the register reads");
    let shape = Shape::read(&root).expect("the shape reads");
    let taken = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let resolvers = if recorded.full {
        Resolvers::over(&corpus)
            .with(Box::new(headwater_check::anchors::Rules::shipped()))
            .expect("the check-rule resolver is the only one of its name")
    } else {
        Resolvers::over(&corpus)
    };
    let claims = if recorded.full {
        headwater_check::claim::Claims::at(&corpus.base)
    } else {
        headwater_check::claim::Claims::empty()
    };
    let graph = Graph::build(&taken, &declarations, &resolvers, &corpus, &config);
    let source = format!("engine/crates/check/fixtures/{}", recorded.taxonomy);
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
            observations: &recorded.observations,
            pin: None,
            lock_stale: None,
            agent_budgets: &[],
            scope_coverage: None,
            harvests: &[],
            imports: &[],
            adoption: None,
            source: &source,
        },
        &claims,
        &Context::at(Date::parse(recorded.clock).expect("the pinned date")),
        &mut Cache::disabled(),
    )
}

/// The fingerprint of what one recorded corpus hands its rules: the bytes of
/// every file under its input directory, the bytes of its taxonomy, its lock
/// string, its clock and its observations.
///
/// A row records it so that a corpus edit and a rule edit are told apart. A
/// verdict that moved over an unchanged fingerprint moved because the code
/// moved. A verdict that moved over a moved fingerprint may have moved for
/// either reason, and bless re-records it.
fn fingerprint(recorded: &Recorded, root: &Path) -> String {
    let inputs = root.join(recorded.inputs);
    let mut files = Vec::new();
    walk(&inputs, &mut files);
    files.sort();
    let mut text = String::new();
    for path in files {
        let relative = path
            .strip_prefix(&inputs)
            .expect("a walked path is under its root")
            .to_string_lossy()
            .replace('\\', "/");
        let bytes = std::fs::read(&path).expect("a corpus file reads");
        text.push_str(&format!(
            "file\t{relative}\t{}\n",
            headwater_hash::digest(&bytes)
        ));
    }
    let taxonomy = std::fs::read(root.join(recorded.taxonomy)).expect("the fixture taxonomy");
    text.push_str(&format!(
        "taxonomy\t{}\nlock\t{}\nclock\t{}\nobservations\t{:?}\n",
        headwater_hash::digest(&taxonomy),
        lock_of(recorded, root),
        recorded.clock,
        recorded.observations,
    ));
    headwater_hash::digest(text.as_bytes())
}

fn walk(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a corpus directory reads") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            walk(&path, into);
        } else {
            into.push(path);
        }
    }
}

/// One rule over one recorded corpus: what the ledger records.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    rule: String,
    corpus: String,
    version: u32,
    /// The corpus's [`fingerprint`] when the row was recorded.
    inputs: String,
    digest: String,
    instances: usize,
}

impl Row {
    fn key(&self) -> (&str, &str) {
        (&self.rule, &self.corpus)
    }
}

/// The rows the recorded corpora give under this binary, sorted by rule and
/// then by corpus.
fn compute() -> Vec<Row> {
    rows(&recorded(), &fixtures_dir())
}

/// The rows that `corpora` give under this binary when read from `root`.
fn rows(corpora: &[Recorded], root: &Path) -> Vec<Row> {
    let mut versions: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut lines: BTreeMap<(&'static str, &'static str), Vec<String>> = BTreeMap::new();
    let mut inputs: BTreeMap<&'static str, String> = BTreeMap::new();
    for recorded in corpora {
        let ran = run(recorded, root);
        inputs.insert(recorded.label, fingerprint(recorded, root));
        for (rule, version) in &ran.read_set.versions {
            let earlier = versions.insert(rule, *version);
            assert!(
                earlier.is_none_or(|earlier| earlier == *version),
                "{rule} reported two versions in one binary"
            );
        }
        for instance in &ran.instances {
            let reads: Vec<&str> = instance.reads.iter().map(|i| i.path.as_str()).collect();
            let verdict = headwater_check::cached_form(&instance.outcome).unwrap_or_else(|| {
                debug_assert!(matches!(instance.outcome, Outcome::Skipped(_)));
                "skipped".to_string()
            });
            lines
                .entry((instance.rule, recorded.label))
                .or_default()
                .push(format!(
                    "{:?}\t{}\t{verdict}",
                    instance.grain,
                    reads.join(",")
                ));
        }
    }
    lines
        .into_iter()
        .map(|((rule, corpus), mut instances)| {
            instances.sort_unstable();
            let mut text = instances.join("\n");
            text.push('\n');
            Row {
                rule: rule.to_string(),
                corpus: corpus.to_string(),
                version: *versions
                    .get(rule)
                    .unwrap_or_else(|| panic!("{rule} reached a verdict and reported no version")),
                inputs: inputs[corpus].clone(),
                digest: headwater_hash::digest(text.as_bytes()),
                instances: instances.len(),
            }
        })
        .collect()
}

fn computed() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(compute)
}

/// The ledger as text: one line for each row, in the order of `rows`. The
/// rule and the corpus open the line, as the path of its file names them.
fn render(rows: &[Row]) -> String {
    let mut text = String::new();
    for row in rows {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            row.rule, row.corpus, row.version, row.inputs, row.digest, row.instances
        ));
    }
    text
}

/// A ledger as rows, and a line it cannot read as a failure.
fn parse(text: &str) -> (Vec<Row>, Vec<String>) {
    let mut rows = Vec::new();
    let mut failures = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let row = match fields.as_slice() {
            [rule, corpus, version, inputs, digest, instances] => {
                match (version.parse(), instances.parse()) {
                    (Ok(version), Ok(instances)) => Some(Row {
                        rule: rule.to_string(),
                        corpus: corpus.to_string(),
                        version,
                        inputs: inputs.to_string(),
                        digest: digest.to_string(),
                        instances,
                    }),
                    _ => None,
                }
            }
            _ => None,
        };
        match row {
            Some(row) => rows.push(row),
            None => failures.push(format!("the ledger line `{line}` does not read")),
        }
    }
    (rows, failures)
}

/// The file that declares a rule: the one whose `pub const <NAME>: &str =`
/// line holds the rule's name. Found by that line so that no second table of
/// rules sits beside [`RULES`].
fn declaring_file(rule: &str) -> String {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let declaration = format!(": &str = \"{rule}\";");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&source)
        .expect("the source directory reads")
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    files
        .into_iter()
        .find(|path| {
            std::fs::read_to_string(path).is_ok_and(|text| {
                text.lines().any(|line| {
                    line.trim_start().starts_with("pub const ") && line.ends_with(&declaration)
                })
            })
        })
        .map(|path| {
            format!(
                "engine/crates/check/src/{}",
                path.file_name().expect("a file name").to_string_lossy()
            )
        })
        .unwrap_or_else(|| "the module that declares it".to_string())
}

/// What this binary reaches for one rule over a corpus rebuilt as the ledger
/// recorded it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Replayed {
    digest: String,
    instances: usize,
}

/// The replays of the rows whose corpus moved, keyed by rule and corpus. A
/// row with no entry is a row whose recorded corpus could not be rebuilt.
type Replays = BTreeMap<(String, String), Replayed>;

/// What a comparison decided: the ledger to write under bless, and every
/// failure. Under bless the ledger is written and the failures still fail.
#[derive(Debug)]
struct Judgement {
    ledger: String,
    failures: Vec<String>,
}

/// Compare a recorded ledger with the rows this binary gives.
///
/// A pure function of its arguments, because a compiled `VERSION` cannot
/// change inside one process: the tests below stand a hand-made ledger in for
/// the one an older binary recorded, as `tests/cache.rs` stands in a second
/// rule list for an upgrade.
///
/// The order of the arms is the point. A moved `VERSION` is a reason for a
/// verdict to move, so it lets bless re-record the row with no replay. A
/// moved corpus is a reason too, but only when this binary over the corpus as
/// the ledger recorded it still reaches the recorded digest and count: then
/// the corpus moved the verdicts, and bless re-records the row. A replay that
/// differs means that the code moved them too, and a row with no replay means
/// that nothing can tell. Both are refused in both modes, as a moved verdict
/// over an unmoved corpus is.
fn judge(recorded: &str, computed: &[Row], replays: &Replays, bless: bool) -> Judgement {
    let (rows, mut failures) = parse(recorded);
    let mut old: BTreeMap<(&str, &str), &Row> = rows.iter().map(|row| (row.key(), row)).collect();
    let mut kept = Vec::new();
    for row in computed {
        let (take, failure) = match old.remove(&row.key()) {
            None => (
                true,
                format!(
                    "{} has no row for {} in the ledger: record it with HEADWATER_BLESS=1",
                    row.rule, row.corpus
                ),
            ),
            Some(was) if was.version != row.version => (
                true,
                format!(
                    "{} is at VERSION {} and the ledger records VERSION {} over {}: re-record \
                     with HEADWATER_BLESS=1",
                    row.rule, row.version, was.version, row.corpus
                ),
            ),
            Some(was) if was.inputs != row.inputs => {
                match replays.get(&(was.rule.clone(), was.corpus.clone())) {
                    Some(replayed)
                        if replayed.digest == was.digest && replayed.instances == was.instances =>
                    {
                        (
                            true,
                            format!(
                                "the recorded corpus {} changed, so the row for {} over it is \
                                 stale: re-record with HEADWATER_BLESS=1",
                                row.corpus, row.rule
                            ),
                        )
                    }
                    Some(_) => {
                        failures.push(format!(
                            "{} changed its verdicts over {} as the ledger recorded it, at \
                             VERSION {}, and the corpus moved too: raise VERSION in {}, then \
                             re-record with HEADWATER_BLESS=1. A warm cache keeps serving what \
                             VERSION {} decided, and HEADWATER_BLESS does not re-record this row",
                            row.rule,
                            row.corpus,
                            row.version,
                            declaring_file(&row.rule),
                            row.version,
                        ));
                        kept.push(was.clone());
                        continue;
                    }
                    None => {
                        failures.push(format!(
                            "the recorded corpus {} changed, and this test could not rebuild it \
                             from git as the ledger recorded it, so it cannot tell a corpus edit \
                             from a change to {} at VERSION {}. Restore {} with `git checkout`, \
                             or commit the ledger, and re-record with HEADWATER_BLESS=1; or raise \
                             VERSION in {}. HEADWATER_BLESS does not re-record this row",
                            row.corpus,
                            row.rule,
                            row.version,
                            LEDGER,
                            declaring_file(&row.rule),
                        ));
                        kept.push(was.clone());
                        continue;
                    }
                }
            }
            Some(was) if was.digest != row.digest || was.instances != row.instances => {
                failures.push(format!(
                    "{} changed its verdicts over {} at VERSION {}, and neither VERSION nor the \
                     corpus moved: raise VERSION in {}, then re-record with HEADWATER_BLESS=1. A \
                     warm cache keeps serving what VERSION {} decided, and HEADWATER_BLESS does \
                     not re-record this row",
                    row.rule,
                    row.corpus,
                    row.version,
                    declaring_file(&row.rule),
                    row.version,
                ));
                kept.push(was.clone());
                continue;
            }
            Some(was) => {
                kept.push(was.clone());
                continue;
            }
        };
        if !bless {
            failures.push(failure);
        }
        if take {
            kept.push(row.clone());
        }
    }
    for ((rule, corpus), _) in old {
        if !bless {
            failures.push(format!(
                "{rule} has a row for {corpus} in the ledger and reached no verdict there, so the \
                 row pins nothing: re-record with HEADWATER_BLESS=1, and list the rule in \
                 UNCOVERED with the reason if no corpus reaches it now"
            ));
        }
    }
    kept.sort_by(|a, b| a.key().cmp(&b.key()));
    Judgement {
        ledger: render(&kept),
        failures,
    }
}

/// A git command run in the crate directory, or `None` if it did not run or
/// failed.
fn git(args: &[&str]) -> Option<Vec<u8>> {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}

/// The commit that last wrote the ledger. Its tree holds the corpora as the
/// ledger records them, whether the author blessed before committing a corpus
/// edit or committed the edit and blesses after it.
fn ledger_commit() -> Option<String> {
    let out = git(&["log", "-1", "--format=%H", "--", LEDGER])?;
    let commit = String::from_utf8(out).ok()?.trim().to_string();
    (!commit.is_empty()).then_some(commit)
}

/// The suffix of a ledger file. It lets a file and a directory share a stem,
/// as a corpus label such as `editions/governs-suspect` asks.
const ROW: &str = ".row";

/// The ledger under `dir` as the text [`parse`] reads: one line for each
/// `<rule>/<corpus label>.row` file, sorted by rule and then by corpus, with
/// the rule and the corpus taken from the path. A file that is not of that
/// shape, or that does not hold one line, gives a line that [`parse`]
/// reports as unreadable. A directory that does not exist is an empty
/// ledger.
fn load(dir: &Path) -> String {
    let mut files = Vec::new();
    if dir.is_dir() {
        walk(dir, &mut files);
    }
    let mut lines: Vec<((String, String), String)> = Vec::new();
    for path in files {
        // A label holds `/` on every platform, so the path is read with `/`.
        let relative = path
            .strip_prefix(dir)
            .expect("a walked path is under its root")
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let fields = text.strip_suffix('\n').map(|t| t.trim_end_matches('\r'));
        let line = relative
            .strip_suffix(ROW)
            .and_then(|stem| stem.split_once('/'))
            .zip(fields.filter(|f| !f.is_empty() && !f.contains('\n')));
        match line {
            Some(((rule, corpus), fields)) => lines.push((
                (rule.to_string(), corpus.to_string()),
                format!("{rule}\t{corpus}\t{fields}"),
            )),
            None => lines.push((
                (relative.clone(), String::new()),
                format!("{relative}: not one line in a <rule>/<corpus>{ROW} file"),
            )),
        }
    }
    lines.sort();
    lines.into_iter().map(|(_, line)| line + "\n").collect()
}

/// Write `ledger` under `dir`, one `<rule>/<corpus label>.row` file for each
/// row. A file whose bytes do not change is not written, the file of a row
/// that `ledger` does not hold is removed, and so is a directory left empty.
/// So two changes conflict as text only where they touch the same rule over
/// the same corpus (#2429).
fn store(dir: &Path, ledger: &str) {
    let (rows, failures) = parse(ledger);
    assert!(failures.is_empty(), "{failures:?}");
    let mut kept = std::collections::BTreeSet::new();
    for row in &rows {
        let path = dir.join(&row.rule).join(format!("{}{ROW}", row.corpus));
        let bytes = format!(
            "{}\t{}\t{}\t{}\n",
            row.version, row.inputs, row.digest, row.instances
        );
        if std::fs::read(&path).ok().as_deref() != Some(bytes.as_bytes()) {
            std::fs::create_dir_all(path.parent().expect("a row file has a directory"))
                .expect("cannot make a ledger directory");
            std::fs::write(&path, bytes).expect("cannot write a ledger row");
        }
        kept.insert(path);
    }
    let mut files = Vec::new();
    if dir.is_dir() {
        walk(dir, &mut files);
    }
    for path in files {
        if !kept.contains(&path) {
            std::fs::remove_file(&path).expect("cannot remove a ledger row");
        }
    }
    prune(dir);
}

/// Remove every empty directory below `dir`, deepest first.
fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            prune(&path);
            let _ = std::fs::remove_dir(&path);
        }
    }
}

/// The ledger as `rev` records it, or `None` if git cannot read it there.
fn ledger_at(rev: &str) -> Option<String> {
    let root = scratch();
    let path = LEDGER.strip_prefix("fixtures/")?;
    extract(rev, path, &root)?;
    Some(load(&root.join(path)))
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

/// A directory of its own under the system temp directory. Keyed on the pid,
/// a counter and the clock, because cargo runs the cases as threads of one
/// process.
fn scratch() -> Scratch {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    Scratch(std::env::temp_dir().join(format!(
        "headwater-editions-{}-{}-{nanos}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )))
}

/// Write the files under `fixtures/<path>` at `commit` into `into`, keeping
/// their paths below `fixtures/`. `None` if git cannot read the path there.
fn extract(commit: &str, path: &str, into: &Path) -> Option<()> {
    let listed = git(&[
        "ls-tree",
        "-r",
        "-z",
        "--name-only",
        commit,
        "--",
        &format!("fixtures/{path}"),
    ])?;
    let names: Vec<&[u8]> = listed
        .split(|b| *b == 0)
        .filter(|n| !n.is_empty())
        .collect();
    if names.is_empty() {
        return None;
    }
    for name in names {
        let name = std::str::from_utf8(name).ok()?;
        let bytes = git(&["show", &format!("{commit}:./{name}")])?;
        let target = into.join(name.strip_prefix("fixtures/")?);
        std::fs::create_dir_all(target.parent()?).ok()?;
        std::fs::write(&target, bytes).ok()?;
    }
    Some(())
}

/// The rows this binary gives over one recorded corpus rebuilt from git at
/// `commit`: its input directory and its taxonomy, which are what
/// [`fingerprint`] reads. `None` if git cannot rebuild it, if the rebuilt
/// corpus's fingerprint is not `expected`, or if this binary cannot run it.
/// The fingerprint check is what makes a replay the corpus the ledger
/// recorded, rather than whatever that commit held.
///
/// The `check` corpus also reads `check-rule` anchors, which are compiled
/// into the binary, and a claim store under its base, which `fixtures/` does
/// not have. A corpus that read a file outside these two paths would replay
/// without it, reach another digest, and be refused, which is the safe
/// direction.
fn replay(commit: &str, label: &str, expected: &str) -> Option<Vec<Row>> {
    let recorded = recorded().into_iter().find(|r| r.label == label)?;
    let root = scratch();
    let replayed = (|| {
        extract(commit, recorded.inputs, &root)?;
        extract(commit, recorded.taxonomy, &root)?;
        if fingerprint(&recorded, &root) != expected {
            return None;
        }
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            rows(std::slice::from_ref(&recorded), &root)
        }))
        .ok()
    })();
    let _ = std::fs::remove_dir_all(&root);
    replayed
}

/// For every row of `recorded` whose corpus moved at an unchanged `VERSION`,
/// what this binary reaches over that corpus rebuilt at `commit`. A row the
/// replay cannot answer has no entry, and [`judge`] refuses it.
fn replays(recorded: &str, computed: &[Row], commit: &str) -> Replays {
    let (rows, _) = parse(recorded);
    let now: BTreeMap<(&str, &str), &Row> = computed.iter().map(|row| (row.key(), row)).collect();
    let moved: Vec<&Row> = rows
        .iter()
        .filter(|was| {
            now.get(&was.key())
                .is_some_and(|row| row.version == was.version && row.inputs != was.inputs)
        })
        .collect();
    let mut corpora: BTreeMap<(&str, &str), Option<Vec<Row>>> = BTreeMap::new();
    for was in &moved {
        corpora
            .entry((was.corpus.as_str(), was.inputs.as_str()))
            .or_insert_with(|| replay(commit, &was.corpus, &was.inputs));
    }
    let mut replays = Replays::new();
    for was in moved {
        let Some(Some(rows)) = corpora.get(&(was.corpus.as_str(), was.inputs.as_str())) else {
            continue;
        };
        let replayed = rows.iter().find(|row| row.key() == was.key()).map_or(
            Replayed {
                digest: "no verdict".to_string(),
                instances: 0,
            },
            |row| Replayed {
                digest: row.digest.clone(),
                instances: row.instances,
            },
        );
        replays.insert((was.rule.clone(), was.corpus.clone()), replayed);
    }
    replays
}

/// The replays the standing test hands [`judge`]: each moved corpus rebuilt
/// at the commit that last wrote the ledger, and none where git cannot name
/// that commit.
fn standing_replays(recorded: &str, computed: &[Row]) -> Replays {
    match ledger_commit() {
        Some(commit) => replays(recorded, computed, &commit),
        None => Replays::new(),
    }
}

fn bless() -> bool {
    std::env::var_os("HEADWATER_BLESS").is_some()
}

/// The standing test: the ledger on disk against this binary.
#[test]
fn every_ledgered_rule_decides_what_its_version_recorded() {
    let path = ledger_path();
    let recorded = load(&path);
    let judgement = judge(
        &recorded,
        computed(),
        &standing_replays(&recorded, computed()),
        bless(),
    );
    if bless() && judgement.ledger != recorded {
        store(&path, &judgement.ledger);
    }
    assert!(
        judgement.failures.is_empty(),
        "\n{}\n",
        judgement.failures.join("\n")
    );
}

/// Every rule is ledgered or listed as uncovered with a reason, and never both.
/// Every edge rule is ledgered.
#[test]
fn every_rule_is_ledgered_or_named_as_uncovered() {
    let ledgered: Vec<&str> = computed().iter().map(|row| row.rule.as_str()).collect();
    let uncovered: Vec<&str> = UNCOVERED.iter().map(|(rule, _)| *rule).collect();
    for rule in EDGE_RULES {
        assert!(
            ledgered.contains(&rule),
            "the edge rule {rule} reaches no verdict on any recorded corpus"
        );
    }
    for rule in RULES {
        match (ledgered.contains(&rule), uncovered.contains(&rule)) {
            (true, true) => panic!("{rule} reaches a verdict now: take it out of UNCOVERED"),
            (false, false) => panic!(
                "{rule} reaches no verdict on any recorded corpus: add a fixture that reaches \
                 it, or list it in UNCOVERED with the reason"
            ),
            _ => {}
        }
    }
    for (rule, reason) in UNCOVERED {
        assert!(RULES.contains(rule), "{rule} in UNCOVERED is not a rule");
        assert!(!reason.is_empty(), "{rule} in UNCOVERED gives no reason");
    }
}

/// The failures of [`GROUNDS`] against what the rules did.
///
/// `seen` maps each rule that reported an error with no patch to one place it
/// did so. `unreached` names the rules that no recorded corpus reaches and
/// whose declaring file can report an error. `uncovered` names every rule that
/// no recorded corpus reaches.
fn judge_grounds(
    seen: &BTreeMap<&str, String>,
    unreached: &[&str],
    uncovered: &[&str],
    grounds: &[(&str, Ground)],
    rules: &[&str],
) -> Vec<String> {
    let listed = |rule: &str| grounds.iter().any(|(listed, _)| *listed == rule);
    let mut failures = Vec::new();
    for (rule, place) in seen {
        if !listed(rule) {
            failures.push(format!(
                "{rule} reports an error with no patch at {place}, and GROUNDS does not list it: \
                 list it under the ground it stands on, or give it a patch or a lower severity \
                 (it is declared in {})",
                declaring_file(rule)
            ));
        }
    }
    for rule in unreached {
        if !listed(rule) {
            failures.push(format!(
                "{rule} can report an error and no recorded corpus reaches it, and GROUNDS does \
                 not list it: list it under the ground it stands on (it is declared in {})",
                declaring_file(rule)
            ));
        }
    }
    for (index, (rule, _)) in grounds.iter().enumerate() {
        if !rules.contains(rule) {
            failures.push(format!("{rule} in GROUNDS is not a rule"));
        }
        if grounds[..index].iter().any(|(earlier, _)| earlier == rule) {
            failures.push(format!("{rule} is in GROUNDS twice"));
        }
        if !seen.contains_key(rule) && !uncovered.contains(rule) {
            failures.push(format!(
                "{rule} in GROUNDS reports no error without a patch on any recorded corpus: \
                 take it out of GROUNDS, or add a fixture that reaches it"
            ));
        }
    }
    failures
}

/// Every rule that reports an error with no patch is listed in [`GROUNDS`]
/// under the ground it stands on, and every entry there is one.
#[test]
fn every_unpatched_error_states_its_ground() {
    let mut seen: BTreeMap<&str, String> = BTreeMap::new();
    for recorded in recorded() {
        for finding in run(&recorded, &fixtures_dir()).findings {
            if finding.severity == Severity::Error && finding.patch.is_none() {
                seen.entry(finding.rule).or_insert_with(|| {
                    format!(
                        "{}:{} in the {} corpus",
                        finding.path, finding.line, recorded.label
                    )
                });
            }
        }
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let unreached: Vec<&str> = UNCOVERED
        .iter()
        .map(|(rule, _)| *rule)
        .filter(|rule| {
            let file = declaring_file(rule);
            let file = file
                .strip_prefix("engine/crates/check/")
                .unwrap_or_else(|| panic!("{rule} names no declaring file"));
            std::fs::read_to_string(source.join(file))
                .expect("the declaring file reads")
                .contains("Severity::Error")
        })
        .collect();
    let uncovered: Vec<&str> = UNCOVERED.iter().map(|(rule, _)| *rule).collect();
    let failures = judge_grounds(&seen, &unreached, &uncovered, GROUNDS, &RULES);
    assert!(failures.is_empty(), "\n{}\n", failures.join("\n"));
}

/// A new rule that reports an error with no patch fails until it states its
/// ground, and the failure names it.
#[test]
fn an_unlisted_unpatched_error_fails_and_is_named() {
    let seen = BTreeMap::from([("x.new.rule", "docs/a.md:3 in the check corpus".to_string())]);
    let failures = judge_grounds(&seen, &[], &[], &[], &["x.new.rule"]);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("x.new.rule reports an error with no patch at docs/a.md:3"));

    let listed = [("x.new.rule", Ground::DeclaredValue)];
    assert!(judge_grounds(&seen, &[], &[], &listed, &["x.new.rule"]).is_empty());
}

/// An entry that is not a rule, that is listed twice, or that nothing reaches
/// fails, and an unreached rule that can report an error must be listed.
#[test]
fn the_grounds_table_is_held_from_both_sides() {
    let none = BTreeMap::new();
    let ghost = [("x.ghost", Ground::Mechanical)];
    let failures = judge_grounds(&none, &[], &["x.ghost"], &ghost, &[]);
    assert_eq!(failures, ["x.ghost in GROUNDS is not a rule"]);

    let twice = [
        ("x.rule", Ground::Mechanical),
        ("x.rule", Ground::Mechanical),
    ];
    let failures = judge_grounds(&none, &[], &["x.rule"], &twice, &["x.rule"]);
    assert_eq!(failures, ["x.rule is in GROUNDS twice"]);

    let stale = [("x.rule", Ground::Mechanical)];
    let failures = judge_grounds(&none, &[], &[], &stale, &["x.rule"]);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("x.rule in GROUNDS reports no error without a patch"));
    assert!(judge_grounds(&none, &[], &["x.rule"], &stale, &["x.rule"]).is_empty());

    let failures = judge_grounds(&none, &["x.rule"], &["x.rule"], &[], &["x.rule"]);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("x.rule can report an error and no recorded corpus"));
}

/// Every ledgered rule is traced to the file whose `pub const` declares it,
/// and that file is the module the rule's constant lives in.
#[test]
fn every_ledgered_rule_names_the_file_that_declares_it() {
    for (rule, file) in [
        (suspect::RULE, "suspect.rs"),
        (headwater_check::voice::RULE, "voice.rs"),
        (headwater_check::retired::RULE, "retired.rs"),
        (headwater_check::sections::RULE, "sections.rs"),
        (headwater_check::claim::MISSING, "claim.rs"),
    ] {
        assert_eq!(
            declaring_file(rule),
            format!("engine/crates/check/src/{file}"),
            "{rule}"
        );
    }
    for row in computed() {
        assert_ne!(
            declaring_file(&row.rule),
            "the module that declares it",
            "{} has no `pub const` declaration this test can find",
            row.rule
        );
    }
}

/// The sentence a session editing a rule meets beside the rule's version
/// constant, so that the rule of this file reaches it in the file it edits
/// (#1976).
const RAISE_SENTENCE: &str = "raise the rule version when a rule's behavior changes";

/// Every `VERSION: u32` constant under `src/`, and each declaration of one in
/// a check trait, carries [`RAISE_SENTENCE`] in its own doc block. A
/// cross-reference to another constant does not count, because a session that
/// edits one rule reads the lines above its constant and follows nothing.
#[test]
fn every_version_constant_states_that_a_changed_rule_raises_it() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&source)
        .expect("the source directory reads")
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    let mut found = 0;
    let mut missing = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).expect("a source file reads");
        let lines: Vec<&str> = text.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let code = line.trim_start();
            let is_constant = !code.starts_with("//")
                && (code.contains("VERSION: u32 =") || code.contains("VERSION: u32;"));
            if !is_constant {
                continue;
            }
            found += 1;
            let mut doc = Vec::new();
            for above in lines[..index].iter().rev() {
                let above = above.trim_start();
                if let Some(rest) = above.strip_prefix("///") {
                    doc.push(rest.trim());
                } else if above.starts_with("#[") {
                    continue;
                } else {
                    break;
                }
            }
            doc.reverse();
            if !doc.join(" ").to_lowercase().contains(RAISE_SENTENCE) {
                missing.push(format!(
                    "engine/crates/check/src/{}:{}",
                    path.file_name().expect("a file name").to_string_lossy(),
                    index + 1
                ));
            }
        }
    }
    assert!(
        found >= 40,
        "the walk found {found} version constants, fewer than the 40 it expects"
    );
    assert!(
        missing.is_empty(),
        "{} of {found} version constants do not say \"{RAISE_SENTENCE}\" in their own doc block:\n{}",
        missing.len(),
        missing.join("\n")
    );
}

/// A copy of the computed rows with one row changed.
fn with(rows: &[Row], rule: &str, corpus: &str, change: impl Fn(&mut Row)) -> Vec<Row> {
    let mut found = false;
    let changed = rows
        .iter()
        .map(|r| {
            let mut r = r.clone();
            if r.rule == rule && r.corpus == corpus {
                change(&mut r);
                found = true;
            }
            r
        })
        .collect();
    assert!(found, "{rule} has a row over {corpus}");
    changed
}

const SUSPECT_CORPUS: &str = "editions/governs-suspect";

/// The decisive case, #952 as data: the ledger an older binary wrote holds
/// `relation.target.suspect` over the same corpus at the version this binary
/// runs, with a digest this binary does not reach. That fails, names the rule,
/// its file and the corpus, and fails under bless too, where the row stays as
/// it was.
#[test]
fn a_moved_digest_at_an_unchanged_version_fails_and_bless_keeps_the_row() {
    let rows = computed();
    let version = rows
        .iter()
        .find(|row| row.rule == suspect::RULE)
        .expect("relation.target.suspect is ledgered")
        .version;
    let older = with(rows, suspect::RULE, SUSPECT_CORPUS, |r| {
        r.digest = "sha256:recorded-by-an-older-binary".to_string();
    });
    let ledger = render(&older);

    for bless in [false, true] {
        let judgement = judge(&ledger, rows, &Replays::new(), bless);
        assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
        let message = &judgement.failures[0];
        assert!(message.contains(suspect::RULE), "{message}");
        assert!(message.contains(&format!("VERSION {version}")), "{message}");
        assert!(
            message.contains("engine/crates/check/src/suspect.rs"),
            "{message}"
        );
        assert!(message.contains(SUSPECT_CORPUS), "{message}");
        assert_eq!(
            judgement.ledger, ledger,
            "bless={bless} rewrote a row whose digest moved at an unchanged VERSION"
        );
    }
}

/// A corpus edit is not a rule edit. One more `governs` entry moves the
/// suspect rule's digest, its instance count and the corpus fingerprint
/// together, at an unchanged VERSION, and this binary over the corpus as the
/// ledger recorded it reaches the recorded digest and count. Outside bless
/// that asks for a re-record, and bless takes it without a raised VERSION.
#[test]
fn a_moved_corpus_asks_for_a_re_record_and_bless_takes_it() {
    let rows = computed();
    let older = with(rows, suspect::RULE, SUSPECT_CORPUS, |r| {
        r.inputs = "sha256:the-corpus-before-an-edit".to_string();
        r.digest = "sha256:the-verdicts-before-an-edit".to_string();
        r.instances -= 1;
    });
    let ledger = render(&older);
    let was = older
        .iter()
        .find(|row| row.rule == suspect::RULE && row.corpus == SUSPECT_CORPUS)
        .expect("relation.target.suspect has a row over its corpus");
    let replays = Replays::from([(
        (suspect::RULE.to_string(), SUSPECT_CORPUS.to_string()),
        Replayed {
            digest: was.digest.clone(),
            instances: was.instances,
        },
    )]);

    let judgement = judge(&ledger, rows, &replays, false);
    assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
    assert!(judgement.failures[0].contains(SUSPECT_CORPUS));
    assert!(judgement.failures[0].contains("re-record"));
    assert!(!judgement.failures[0].contains("raise VERSION"));

    let judgement = judge(&ledger, rows, &replays, true);
    assert!(judgement.failures.is_empty(), "{:?}", judgement.failures);
    assert_eq!(judgement.ledger, render(rows));

    // The replayed digest matches and its count does not: the code moved the
    // count, and bless refuses.
    let miscounted = Replays::from([(
        (suspect::RULE.to_string(), SUSPECT_CORPUS.to_string()),
        Replayed {
            digest: was.digest.clone(),
            instances: was.instances + 1,
        },
    )]);
    let judgement = judge(&ledger, rows, &miscounted, true);
    assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
    assert!(judgement.failures[0].contains("raise VERSION"));
    assert_eq!(judgement.ledger, ledger);
}

/// A moved corpus that could not be rebuilt as the ledger recorded it has no
/// replay, so nothing can tell a corpus edit from a rule edit. The row is
/// refused in both modes, the message says why, and bless keeps the row.
#[test]
fn a_moved_corpus_that_cannot_be_replayed_fails_and_bless_keeps_the_row() {
    let rows = computed();
    let older = with(rows, suspect::RULE, SUSPECT_CORPUS, |r| {
        r.inputs = "sha256:the-corpus-before-an-edit".to_string();
        r.digest = "sha256:the-verdicts-before-an-edit".to_string();
        r.instances -= 1;
    });
    let ledger = render(&older);

    for bless in [false, true] {
        let judgement = judge(&ledger, rows, &Replays::new(), bless);
        assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
        let message = &judgement.failures[0];
        assert!(message.contains(suspect::RULE), "{message}");
        assert!(message.contains(SUSPECT_CORPUS), "{message}");
        assert!(message.contains("could not rebuild"), "{message}");
        assert!(message.contains(LEDGER), "{message}");
        assert_eq!(
            judgement.ledger, ledger,
            "bless={bless} rewrote a row whose corpus it could not replay"
        );
    }
}

/// The replay itself, over git: `HEAD`'s tree is the tree `HEAD`'s ledger
/// records on any green commit, and CI's checkout holds `HEAD` alone, so this
/// case walks no history. The suspect corpus rebuilt at `HEAD` reaches the
/// digest and count of every row `HEAD`'s ledger records over it. A replay
/// whose fingerprint is not the recorded one is no replay.
#[test]
fn a_corpus_rebuilt_from_head_reaches_the_rows_head_records() {
    let ledger = ledger_at("HEAD").expect("git reads the ledger at HEAD");
    let (recorded, failures) = parse(&ledger);
    assert!(failures.is_empty(), "{failures:?}");
    let over: Vec<&Row> = recorded
        .iter()
        .filter(|row| row.corpus == SUSPECT_CORPUS)
        .collect();
    assert!(
        !over.is_empty(),
        "HEAD's ledger has rows over {SUSPECT_CORPUS}"
    );

    let replayed = replay("HEAD", SUSPECT_CORPUS, &over[0].inputs)
        .expect("the suspect corpus rebuilds at HEAD with the recorded fingerprint");
    for was in &over {
        let row = replayed
            .iter()
            .find(|row| row.key() == was.key())
            .unwrap_or_else(|| panic!("{} reaches no verdict over the replay", was.rule));
        assert_eq!(row.inputs, was.inputs, "{}", was.rule);
        assert_eq!(row.digest, was.digest, "{}", was.rule);
        assert_eq!(row.instances, was.instances, "{}", was.rule);
    }
    assert_eq!(replayed.len(), over.len());

    assert!(
        ledger_at("refs/heads/no-such-branch-2429").is_none(),
        "the ledger at a revision git cannot name was read from somewhere else"
    );
    assert!(
        replay("HEAD", SUSPECT_CORPUS, "sha256:not-the-recorded-corpus").is_none(),
        "a replay whose fingerprint is not the recorded one was trusted"
    );
}

/// `replays` end to end, at `HEAD`: a computed row whose corpus moved gets
/// the replay of the corpus `HEAD` records. Where the recorded verdicts are
/// what that replay reaches, bless re-records the row. Where they are not,
/// the code moved them, and bless refuses.
#[test]
fn replays_answers_a_moved_corpus_from_the_corpus_head_records() {
    let ledger = ledger_at("HEAD").expect("git reads the ledger at HEAD");
    let (recorded, _) = parse(&ledger);
    let moved = with(&recorded, suspect::RULE, SUSPECT_CORPUS, |r| {
        r.inputs = "sha256:the-corpus-after-an-edit".to_string();
        r.digest = "sha256:the-verdicts-after-an-edit".to_string();
    });

    let answered = replays(&ledger, &moved, "HEAD");
    assert_eq!(answered.len(), 1, "{answered:?}");
    let judgement = judge(&ledger, &moved, &answered, true);
    assert!(judgement.failures.is_empty(), "{:?}", judgement.failures);
    assert_eq!(judgement.ledger, render(&moved));

    let rewritten = render(&with(&recorded, suspect::RULE, SUSPECT_CORPUS, |r| {
        r.digest = "sha256:verdicts-the-recorded-corpus-does-not-give".to_string();
    }));
    let answered = replays(&rewritten, &moved, "HEAD");
    let judgement = judge(&rewritten, &moved, &answered, true);
    assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
    assert!(judgement.failures[0].contains("raise VERSION"));
    assert_eq!(judgement.ledger, rewritten);

    // A recorded row whose rule reaches no verdict over the replayed corpus:
    // the replay answers "no verdict", which is not what the row records, and
    // bless refuses it.
    let head = recorded
        .iter()
        .find(|row| row.corpus == SUSPECT_CORPUS)
        .expect("HEAD's ledger has a row over the suspect corpus");
    let phantom = Row {
        rule: "no.such.rule".to_string(),
        corpus: SUSPECT_CORPUS.to_string(),
        version: 1,
        inputs: head.inputs.clone(),
        digest: "sha256:a-verdict-no-rule-reaches".to_string(),
        instances: 1,
    };
    let mut with_phantom = recorded.clone();
    with_phantom.push(phantom.clone());
    let ledger = render(&with_phantom);
    let mut moved = moved.clone();
    moved.push(Row {
        inputs: "sha256:the-corpus-after-an-edit".to_string(),
        ..phantom
    });
    let answered = replays(&ledger, &moved, "HEAD");
    assert_eq!(
        answered.get(&("no.such.rule".to_string(), SUSPECT_CORPUS.to_string())),
        Some(&Replayed {
            digest: "no verdict".to_string(),
            instances: 0,
        })
    );
    let judgement = judge(&ledger, &moved, &answered, true);
    assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
    assert!(judgement.failures[0].contains("no.such.rule"));
    assert!(judgement.failures[0].contains("raise VERSION"));
}

/// The decisive case of HW-OBL-0222: one commit edits the corpus and changes
/// the rule. The fingerprint, the digest and the instance count of
/// `relation.target.suspect` all moved at an unchanged VERSION, and this
/// binary over the corpus as the ledger recorded it reaches a digest other
/// than the recorded one. So the code moved the verdicts, and the row is
/// refused in both modes, where it stays as it was.
#[test]
fn a_moved_corpus_whose_verdicts_also_moved_over_the_recorded_corpus_fails_and_bless_keeps_the_row()
{
    let rows = computed();
    let version = rows
        .iter()
        .find(|row| row.rule == suspect::RULE)
        .expect("relation.target.suspect is ledgered")
        .version;
    let older = with(rows, suspect::RULE, SUSPECT_CORPUS, |r| {
        r.inputs = "sha256:the-corpus-before-an-edit".to_string();
        r.digest = "sha256:the-verdicts-before-an-edit".to_string();
        r.instances -= 1;
    });
    let ledger = render(&older);
    let replays = Replays::from([(
        (suspect::RULE.to_string(), SUSPECT_CORPUS.to_string()),
        Replayed {
            digest: "sha256:what-this-binary-reaches-over-the-recorded-corpus".to_string(),
            instances: rows
                .iter()
                .find(|row| row.rule == suspect::RULE && row.corpus == SUSPECT_CORPUS)
                .expect("relation.target.suspect has a row over its corpus")
                .instances
                - 1,
        },
    )]);

    for bless in [false, true] {
        let judgement = judge(&ledger, rows, &replays, bless);
        assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
        let message = &judgement.failures[0];
        assert!(message.contains(suspect::RULE), "{message}");
        assert!(message.contains(&format!("VERSION {version}")), "{message}");
        assert!(
            message.contains("engine/crates/check/src/suspect.rs"),
            "{message}"
        );
        assert!(message.contains(SUSPECT_CORPUS), "{message}");
        assert!(message.contains("raise VERSION"), "{message}");
        assert_eq!(
            judgement.ledger, ledger,
            "bless={bless} rewrote a row whose verdicts moved over the recorded corpus"
        );
    }
}

/// A raised `VERSION` with an unchanged digest asks for a re-record outside
/// bless, and bless re-records it. Raising a version conservatively is not a
/// defect.
#[test]
fn a_raised_version_asks_for_a_re_record_and_bless_takes_it() {
    let rows = computed();
    let older = with(rows, suspect::RULE, SUSPECT_CORPUS, |r| r.version -= 1);
    let ledger = render(&older);

    let judgement = judge(&ledger, rows, &Replays::new(), false);
    assert_eq!(judgement.failures.len(), 1, "{:?}", judgement.failures);
    assert!(judgement.failures[0].contains(suspect::RULE));
    assert!(judgement.failures[0].contains("re-record"));

    let judgement = judge(&ledger, rows, &Replays::new(), true);
    assert!(judgement.failures.is_empty(), "{:?}", judgement.failures);
    assert_eq!(judgement.ledger, render(rows));
}

/// A row whose rule reached nothing pins nothing, and a rule with no row is
/// recorded only under bless.
#[test]
fn a_row_that_pins_nothing_and_a_rule_with_no_row_fail_outside_bless() {
    let rows = computed();
    let mut ledger = render(&rows[1..]);
    ledger.push_str("no.such.rule\tcheck\t1\tsha256:0\tsha256:0\t1\n");

    let judgement = judge(&ledger, rows, &Replays::new(), false);
    assert_eq!(judgement.failures.len(), 2, "{:?}", judgement.failures);
    assert!(judgement
        .failures
        .iter()
        .any(|f| f.contains("no.such.rule") && f.contains("pins nothing")));
    assert!(judgement
        .failures
        .iter()
        .any(|f| f.contains(&rows[0].rule) && f.contains("no row")));

    let judgement = judge(&ledger, rows, &Replays::new(), true);
    assert!(judgement.failures.is_empty(), "{:?}", judgement.failures);
    assert_eq!(judgement.ledger, render(rows));
}

/// The standing test's replays come from the commit that last wrote the
/// ledger. A computed row whose corpus moved against the ledger of that
/// commit gets a replay, and bless re-records it, because nothing but the
/// corpus fingerprint moved.
#[test]
fn the_standing_test_replays_from_the_commit_that_last_wrote_the_ledger() {
    let commit = ledger_commit().expect("git names the commit that last wrote the ledger");
    let ledger = ledger_at(&commit).expect("git reads that ledger");
    let (recorded, _) = parse(&ledger);
    let moved = with(&recorded, suspect::RULE, SUSPECT_CORPUS, |r| {
        r.inputs = "sha256:the-corpus-after-an-edit".to_string();
    });

    let answered = standing_replays(&ledger, &moved);
    assert_eq!(answered.len(), 1, "{answered:?}");
    let judgement = judge(&ledger, &moved, &answered, true);
    assert!(judgement.failures.is_empty(), "{:?}", judgement.failures);
    assert_eq!(judgement.ledger, render(&moved));
}

/// A git command in `dir`, with an identity of its own and with no variable
/// of an enclosing git process, so that a hook that runs this suite does not
/// point it at the enclosing repository.
fn git_in(dir: &Path, args: &[&str]) -> std::process::Output {
    std::process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .output()
        .expect("git runs")
}

/// A hand-made row whose digest names its rule, corpus and version.
fn hand_row(rule: &str, corpus: &str, version: u32) -> Row {
    Row {
        rule: rule.to_string(),
        corpus: corpus.to_string(),
        version,
        inputs: format!("sha256:{corpus}"),
        digest: format!("sha256:{rule}-{corpus}-{version}"),
        instances: 1,
    }
}

/// The rows of `rules` over two corpora, one of whose labels holds a `/`.
fn hand_rows(rules: &[(&str, u32)]) -> Vec<Row> {
    let mut rows: Vec<Row> = rules
        .iter()
        .flat_map(|(rule, version)| {
            ["k1", "editions/k2"]
                .into_iter()
                .map(move |corpus| hand_row(rule, corpus, *version))
        })
        .collect();
    rows.sort_by(|a, b| a.key().cmp(&b.key()));
    rows
}

/// #2429: two branches cut from one `main`, each adding a rule and raising
/// another rule's `VERSION`, merge in either order with no conflict on the
/// ledger, and the merged ledger is the union of their rows. In one file the
/// two new rules sort next to each other, so git conflicts on rows that no
/// two changes share.
#[test]
fn two_branches_that_each_add_a_rule_merge_in_either_order_with_no_conflict() {
    let base = hand_rows(&[("a.rule", 1), ("c.rule", 1)]);
    let one = hand_rows(&[("a.rule", 2), ("b.rule", 1), ("c.rule", 1)]);
    let two = hand_rows(&[("a.rule", 1), ("b.second", 1), ("c.rule", 2)]);
    let union = hand_rows(&[("a.rule", 2), ("b.rule", 1), ("b.second", 1), ("c.rule", 2)]);

    for (first, second) in [("one", "two"), ("two", "one")] {
        let repo = scratch();
        std::fs::create_dir_all(&*repo).expect("the scratch repository");
        let ledger = repo.join("editions-ledger");
        let ok = |args: &[&str]| {
            let out = git_in(&repo, args);
            assert!(
                out.status.success(),
                "git {args:?}: {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        };
        ok(&["init", "-q", "-b", "main"]);
        store(&ledger, &render(&base));
        ok(&["add", "-A"]);
        ok(&["commit", "-q", "-m", "base"]);
        for (branch, rows) in [("one", &one), ("two", &two)] {
            ok(&["checkout", "-q", "-b", branch, "main"]);
            store(&ledger, &render(rows));
            ok(&["add", "-A"]);
            ok(&["commit", "-q", "-m", branch]);
        }
        ok(&["checkout", "-q", first]);
        let merged = git_in(&repo, &["merge", "--no-edit", second]);
        assert!(
            merged.status.success(),
            "{second} into {first} conflicts on the ledger:\n{}",
            String::from_utf8_lossy(&merged.stdout)
        );
        assert_eq!(load(&ledger), render(&union), "{second} into {first}");
    }
}

/// `store` then `load` gives the ledger back. A `store` that drops a row
/// removes its file and the directory it leaves empty, and leaves the bytes
/// of every other file alone. A file that is not `<rule>/<corpus>.row`, or
/// that does not hold one line, is a line [`parse`] refuses.
#[test]
fn a_stored_ledger_loads_back_and_a_dropped_row_leaves_no_file() {
    let root = scratch();
    let dir = root.join("editions-ledger");
    let rows = hand_rows(&[("a.rule", 1), ("b.rule", 3)]);
    store(&dir, &render(&rows));
    assert_eq!(load(&dir), render(&rows));
    assert!(dir.join("a.rule/editions/k2.row").is_file());
    assert_eq!(
        std::fs::read_to_string(dir.join("b.rule/k1.row")).expect("a row file"),
        "3\tsha256:k1\tsha256:b.rule-k1-3\t1\n"
    );

    // A row whose bytes do not change is not written again.
    let unchanged = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    std::fs::File::options()
        .write(true)
        .open(dir.join("b.rule/k1.row"))
        .and_then(|file| file.set_modified(unchanged))
        .expect("a row file takes a time");
    store(&dir, &render(&rows));
    assert_eq!(
        std::fs::metadata(dir.join("b.rule/k1.row"))
            .and_then(|m| m.modified())
            .expect("a row file has a time"),
        unchanged,
        "store wrote a row whose bytes did not change"
    );

    let fewer: Vec<Row> = rows
        .iter()
        .filter(|row| !(row.rule == "a.rule" && row.corpus == "editions/k2"))
        .cloned()
        .collect();
    store(&dir, &render(&fewer));
    assert_eq!(load(&dir), render(&fewer));
    assert!(
        !dir.join("a.rule/editions").exists(),
        "an empty directory stayed"
    );
    assert!(dir.join("a.rule/k1.row").is_file());

    std::fs::write(dir.join("a.rule/notes.txt"), "a note\n").expect("a stray file");
    std::fs::write(dir.join("b.rule/k3.row"), "1\tsha256:k3\n2\tsha256:k3\n").expect("two lines");
    // A row with no newline at its end is a file cut off, and is refused too.
    std::fs::write(dir.join("b.rule/k4.row"), "1\tsha256:k4\tsha256:d\t1").expect("no newline");
    let (_, failures) = parse(&load(&dir));
    assert_eq!(failures.len(), 3, "{failures:?}");
    assert!(failures[0].contains("a.rule/notes.txt"), "{failures:?}");
    assert!(failures[1].contains("b.rule/k3.row"), "{failures:?}");
    assert!(failures[2].contains("b.rule/k4.row"), "{failures:?}");
}
