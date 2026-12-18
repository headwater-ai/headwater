// SPDX-License-Identifier: Apache-2.0
//! An `evidenced` claim that no evidence edge reaches, and a provenance member
//! a document owes and does not write (#2376).
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#evidence-has-three-honest-states-not-two)
//! states what each honest state requires. `warrant.evidence.absent` reads the
//! first requirement and `provenance.member.missing` the second. The tree
//! under `fixtures/evidence-absent/` holds one document for each way either
//! rule is easy to get wrong, and each case below names the mistake it holds.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Date, Declared, Outcome, Register, Run, Shape};
use headwater_graph::anchors::{Binding, Resolver, Resolvers, Revision};
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const PINNED: &str = "2026-08-12";

const ABSENT: &str = headwater_check::evidence_absent::RULE;
const MISSING: &str = headwater_check::provenance_member::RULE;

/// The fixture lock digest of a cached run. Every key carries it, so it is
/// constant across the runs that compare keys.
const LOCK: &str = "sha256:evidence-absent-fixture";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// What the test resolver does with `remote:switch`, the one target whose
/// binding a case moves between runs. Every other `remote:` string binds the
/// way its name says.
#[derive(Clone, Copy, Debug)]
enum Switch {
    Withheld,
    Unbound,
    Bound,
}

/// A resolver for the `remote_item` anchor kind. The one producer of a
/// withheld target is a pinned export, which a check test does not carry, so
/// this stands in for it.
struct Remote(Switch);

impl Resolver for Remote {
    fn name(&self) -> &str {
        "fixture-switch"
    }

    fn resolve(&self, raw: &str) -> Binding {
        let Some(item) = raw.strip_prefix("remote:") else {
            return Binding::Unresolved("is not a remote item".to_string());
        };
        let mode = match item {
            "withheld" => Switch::Withheld,
            "switch" => self.0,
            _ => Switch::Unbound,
        };
        match mode {
            Switch::Withheld => Binding::Withheld {
                profile: "public".to_string(),
            },
            Switch::Unbound => Binding::Unresolved("no such remote item".to_string()),
            Switch::Bound => Binding::Resolved {
                normalized: raw.to_string(),
                matched: vec![raw.to_string()],
                excluded_by: None,
                revision: Revision::known(None),
            },
        }
    }
}

fn taxonomy_source() -> String {
    std::fs::read_to_string(fixtures_dir().join("evidence-absent.taxonomy.yml"))
        .expect("the fixture taxonomy")
}

fn run_with(base: &Path, source: &str, switch: Switch, cache: &mut Cache) -> Run {
    let corpus = Corpus::new(base.to_path_buf(), "evidence-absent");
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
    let taken = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let resolvers = Resolvers::over(&corpus)
        .with(Box::new(Remote(switch)))
        .expect("the resolver name is free");
    let graph = Graph::build(&taken, &declarations, &resolvers, &corpus, &config);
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
            source: "engine/crates/check/fixtures/evidence-absent.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        cache,
    )
}

fn run() -> Run {
    run_with(
        &fixtures_dir(),
        &taxonomy_source(),
        Switch::Bound,
        &mut Cache::disabled(),
    )
}

fn path(name: &str) -> String {
    format!("evidence-absent/{name}")
}

/// The findings of one rule at one document.
fn findings<'a>(run: &'a Run, rule: &str, name: &str) -> Vec<&'a headwater_check::Finding> {
    let path = path(name);
    run.findings
        .iter()
        .filter(|finding| finding.rule == rule && finding.path == path)
        .collect()
}

/// The outcome of the one instance of a rule over one document, or `None`
/// where the rule made no instance over it.
fn outcome<'a>(run: &'a Run, rule: &str, name: &str) -> Option<&'a Outcome> {
    let path = path(name);
    let mut found = run
        .instances
        .iter()
        .filter(|instance| instance.rule == rule)
        .filter(|instance| instance.reads.first().map(|input| input.path.as_str()) == Some(&path))
        .map(|instance| &instance.outcome);
    let first = found.next();
    assert!(found.next().is_none(), "two instances over {name}");
    first
}

fn passed(run: &Run, rule: &str, name: &str) -> bool {
    matches!(outcome(run, rule, name), Some(Outcome::Passed))
}

/// The decisive case: `evidenced` with no edge, one warning at the
/// `evidence_basis` line, naming the relation the kind may declare.
#[test]
fn an_evidenced_claim_with_no_edge_is_reported_once() {
    let run = run();
    let found = findings(&run, ABSENT, "claims/no-edge.md");
    assert_eq!(found.len(), 1, "{:?}", run.findings);
    let finding = found[0];
    assert_eq!(finding.severity, headwater_check::Severity::Warn);
    assert_eq!(finding.line, 9, "the `evidence_basis` line: {finding:?}");
    assert!(
        finding.message.contains("`rests_on`"),
        "{}",
        finding.message
    );
    assert!(finding.patch.is_none());
    for repair in ["reconstructed_from", "unevidenced", "rests_on"] {
        assert!(
            finding.remediation.contains(repair),
            "the remediation does not name `{repair}`: {}",
            finding.remediation
        );
    }
}

/// A rule that read only the half its own document wrote reports this claim,
/// whose edge `writes-the-inverse.md` wrote as `rested_on_by`.
#[test]
fn an_edge_the_other_file_wrote_satisfies_the_claimant() {
    let run = run();
    assert!(
        passed(&run, ABSENT, "claims/by-other-file.md"),
        "{:?}",
        outcome(&run, ABSENT, "claims/by-other-file.md")
    );
}

/// A rule that counted any evidence edge at either end passes the evaluation
/// a claim cites. The evaluation is the evidence of that edge, not its
/// claimant, so it is reported, and the claim that cites it passes.
#[test]
fn an_evaluation_that_is_only_cited_is_still_reported() {
    let run = run();
    assert_eq!(findings(&run, ABSENT, "evaluations/cited.md").len(), 1);
    assert!(passed(&run, ABSENT, "claims/cites-evaluation.md"));
}

/// `discharges` reads the other way: the evaluation at the source is the
/// evidence. So the edge satisfies the obligation, which did not write it, and
/// not the evaluation, which did.
#[test]
fn discharges_satisfies_the_obligation_and_not_the_evaluation() {
    let run = run();
    assert!(
        passed(&run, ABSENT, "obligations/discharged.md"),
        "{:?}",
        outcome(&run, ABSENT, "obligations/discharged.md")
    );
    let found = findings(&run, ABSENT, "evaluations/discharging.md");
    assert_eq!(found.len(), 1, "{:?}", run.findings);
}

/// A rule that counted every edge passes a claim whose one edge is `governs`.
#[test]
fn a_governs_edge_does_not_satisfy() {
    let run = run();
    assert_eq!(findings(&run, ABSENT, "claims/governs-only.md").len(), 1);
}

/// The relation is `rests_on`. A rule that held `traces_to` reports it.
#[test]
fn a_renamed_evidence_relation_satisfies() {
    let run = run();
    assert!(passed(&run, ABSENT, "claims/renamed.md"));
}

/// An anchor is not a document, and a rule that counted documents alone
/// reports this claim.
#[test]
fn an_edge_onto_an_anchor_satisfies() {
    let run = run();
    assert!(
        passed(&run, ABSENT, "claims/anchor.md"),
        "{:?}",
        outcome(&run, ABSENT, "claims/anchor.md")
    );
}

/// A dead edge is no evidence. A rule that read the front matter rather than
/// the graph passes this claim.
#[test]
fn a_dead_edge_is_reported() {
    let run = run();
    assert_eq!(findings(&run, ABSENT, "claims/dead.md").len(), 1);
}

/// A withheld target is never a defect, and it is not a pass either: the
/// instance skips with a reason.
#[test]
fn a_withheld_edge_skips_with_a_reason() {
    let run = run();
    assert!(findings(&run, ABSENT, "claims/withheld.md").is_empty());
    match outcome(&run, ABSENT, "claims/withheld.md") {
        Some(Outcome::Skipped(why)) => assert!(why.contains("withheld"), "{why}"),
        other => panic!("the withheld claim was not skipped: {other:?}"),
    }
}

/// A resolving edge decides the claim, and a withheld edge beside it does
/// not turn the pass into a skip. A rule that read the withheld edges first
/// skips this claim.
#[test]
fn a_resolving_edge_beside_a_withheld_one_passes() {
    let run = run();
    assert!(
        passed(&run, ABSENT, "claims/withheld-and-bound.md"),
        "{:?}",
        outcome(&run, ABSENT, "claims/withheld-and-bound.md")
    );
}

/// One defect, one finding: the edge onto an asserted record counts here, and
/// `warrant.evidence.unsupported` reports the target.
#[test]
fn an_edge_onto_an_asserted_target_is_silent_here() {
    let run = run();
    assert!(passed(&run, ABSENT, "claims/onto-asserted.md"));
    assert!(
        run.findings
            .iter()
            .any(|finding| finding.rule == headwater_check::basis::RULE
                && finding.path == path("claims/onto-asserted.md")),
        "the neighbouring rule did not report the asserted target"
    );
}

/// No evidence relation admits a note at its claimant end, so the rule makes
/// no instance over one, whatever the note claims.
#[test]
fn a_kind_no_evidence_relation_admits_has_no_instance() {
    let run = run();
    assert!(outcome(&run, ABSENT, "notes/note.md").is_none());
}

/// A taxonomy with no evidence relation makes no instance at all, and so a
/// corpus without the evidence bundle meets no new finding.
#[test]
fn a_taxonomy_with_no_evidence_relation_has_no_instance() {
    let source = taxonomy_source().replace("family: evidence", "family: association");
    let run = run_with(
        &fixtures_dir(),
        &source,
        Switch::Bound,
        &mut Cache::disabled(),
    );
    assert_eq!(
        run.instances
            .iter()
            .filter(|instance| instance.rule == ABSENT)
            .count(),
        0
    );
}

/// The withheld edge moves between withheld, unbound and bound with no byte
/// of the tree changing. A skip is never stored, so the case that a key with
/// no binding in it gets wrong is a withheld run after an unbound one: the
/// unbound run stores `failed`, and the withheld run would be served it. The
/// third run is that case.
#[test]
fn a_warm_run_follows_a_withheld_edge_that_moves() {
    let scratch = Scratch(std::env::temp_dir().join(format!(
        "headwater-check-evidence-absent-{}",
        std::process::id()
    )));
    let root = scratch.0.clone();
    let _ = std::fs::remove_dir_all(&root);
    copy(
        &fixtures_dir().join("evidence-absent"),
        &root.join("evidence-absent"),
    );
    std::fs::copy(
        fixtures_dir().join("evidence-absent.taxonomy.yml"),
        root.join("evidence-absent.taxonomy.yml"),
    )
    .expect("the taxonomy copies");
    std::fs::write(
        root.join("evidence-absent/claims/withheld.md"),
        std::fs::read_to_string(root.join("evidence-absent/claims/withheld.md"))
            .expect("the claim reads")
            .replace("remote:withheld", "remote:switch"),
    )
    .expect("the claim writes");

    let source = taxonomy_source();
    let mut verdicts = Vec::new();
    let mut hits = Vec::new();
    for switch in [
        Switch::Withheld,
        Switch::Unbound,
        Switch::Withheld,
        Switch::Bound,
        Switch::Withheld,
        Switch::Unbound,
        Switch::Unbound,
    ] {
        let mut cache = Cache::at(&root, LOCK, "sha256:evidence-absent-rules");
        let run = run_with(&root, &source, switch, &mut cache);
        cache.write(&root).expect("the cache writes");
        verdicts.push(match outcome(&run, ABSENT, "claims/withheld.md") {
            Some(Outcome::Passed) => "passed",
            Some(Outcome::Skipped(_)) => "skipped",
            Some(Outcome::Failed(_)) => "failed",
            None => "none",
        });
        hits.push(run.cache.hits);
    }
    assert_eq!(
        verdicts,
        ["skipped", "failed", "skipped", "passed", "skipped", "failed", "failed"],
        "a warm run served a verdict the binding no longer supports"
    );
    // The last run moved nothing, so it is served whole: the cache is on.
    assert!(hits[6] > 0, "the cache served nothing: {hits:?}");
}

/// A directory under the temporary directory that is removed when this value
/// is dropped, so a case that fails an assertion leaves nothing behind (#2164).
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the fixture copies");
            }
        }
    }
}

// --- provenance.member.missing ----------------------------------------------

/// `reconstructed` with no `reconstructed_from`, written as null and as a
/// blank string, is reported once each, as an error.
#[test]
fn a_null_or_blank_source_is_reported() {
    let run = run();
    for name in [
        "claims/reconstructed-null.md",
        "claims/reconstructed-blank.md",
    ] {
        let found = findings(&run, MISSING, name);
        assert_eq!(found.len(), 1, "{name}: {:?}", run.findings);
        assert_eq!(found[0].severity, headwater_check::Severity::Error);
        assert!(found[0].message.contains("reconstructed_from"));
    }
}

/// A source of the wrong kind is the shape rule's, and one defect gets one
/// finding.
#[test]
fn a_source_of_the_wrong_kind_is_not_reported_twice() {
    let run = run();
    assert!(findings(&run, MISSING, "claims/reconstructed-mapping.md").is_empty());
    assert!(
        !findings(
            &run,
            headwater_check::provenance_shape::RULE,
            "claims/reconstructed-mapping.md"
        )
        .is_empty(),
        "the shape rule did not report the mapping"
    );
}

/// An evidence edge is not a statement of source: a `reconstructed` claim
/// with one is still reported.
#[test]
fn a_reconstructed_claim_with_an_edge_and_no_source_is_reported() {
    let run = run();
    assert_eq!(
        findings(&run, MISSING, "claims/reconstructed-with-edge.md").len(),
        1
    );
}

/// Only `evidenced` owes an edge. Each of these declares no evidence edge,
/// and each is of a kind an evidence relation admits at its claimant end: an
/// `unevidenced` claim, a `reconstructed` one, and a ruling whose block states
/// no basis at all.
#[test]
fn a_basis_other_than_evidenced_owes_no_edge() {
    let run = run();
    for name in [
        "claims/asserted.md",
        "claims/reconstructed-named.md",
        "rulings/no-basis.md",
    ] {
        assert!(
            passed(&run, ABSENT, name),
            "{name}: {:?}",
            outcome(&run, ABSENT, name)
        );
    }
}

/// The named source owes nothing.
#[test]
fn a_reconstructed_claim_that_names_its_source_passes() {
    let run = run();
    assert!(passed(&run, MISSING, "claims/reconstructed-named.md"));
}

/// The requirement is on the abstract parent, and the child owes it: a block
/// with no basis is reported, and so is a document with no block, at line 1.
#[test]
fn a_requirement_on_an_abstract_parent_reaches_the_child() {
    let run = run();
    let found = findings(&run, MISSING, "rulings/no-basis.md");
    assert_eq!(found.len(), 1, "{:?}", run.findings);
    assert!(found[0].message.contains("evidence_basis"));

    let found = findings(&run, MISSING, "rulings/no-block.md");
    assert_eq!(found.len(), 1, "{:?}", run.findings);
    assert_eq!((found[0].line, found[0].column), (1, 1));

    assert!(passed(&run, MISSING, "rulings/with-basis.md"));
}

/// A document with no block, whose kind requires nothing, skips.
#[test]
fn no_block_and_no_requirement_is_a_skip() {
    let source = taxonomy_source().replace("    provenance: {require: [evidence_basis]}\n", "");
    let run = run_with(
        &fixtures_dir(),
        &source,
        Switch::Bound,
        &mut Cache::disabled(),
    );
    assert!(matches!(
        outcome(&run, MISSING, "rulings/no-block.md"),
        Some(Outcome::Skipped(_))
    ));
}
