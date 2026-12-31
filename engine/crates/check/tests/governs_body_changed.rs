// SPDX-License-Identifier: Apache-2.0
//! The decisive fixture for #2020: an edit to the body of a document that
//! carries a reading stamp on a `governs` edge, under a change that states no
//! re-reading, is reported, because the stamp no longer says that a person read
//! the text that stands now against its target.
//!
//! `relation.target.suspect` compares a stamp with the target's bytes and reads
//! nothing of the declaring document. So before this rule, a rewritten
//! paragraph about a hook left every stamp on the hook looking verified. The
//! contract is `docs/interfaces/headwater-check.md`: an edit to the document
//! does not state a re-reading by itself, and that page names the four ways a
//! change states one. This rule reports the edit, and it stamps nothing and
//! removes nothing.
//!
//! The corpus shape is `governs_suspect.rs`'s. Each case builds its corpus in a
//! scratch directory keyed on its own label and the pid, because cargo runs the
//! cases of one target as threads of one process.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::change::{Change, Unbound};
use headwater_check::finding::{Finding, Severity};
use headwater_check::instance::Outcome;
use headwater_check::{Cache, Context, Date, Declared, Observations, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const RULE: &str = headwater_check::body_changed::RULE;
const SUSPECT: &str = headwater_check::suspect::RULE;
const LOCK: &str = "sha256:governs-body-changed-fixture";
const TODAY: &str = "2026-12-01";
const YESTERDAY: &str = "2026-11-30";
const DOCUMENT: &str = "governs-suspect/hooks.md";
const HOOK: &str = ".claude/hooks/lib.sh";
const HOOK_BYTES: &str = "refuse() { printf '%s\\n' \"$1\"; }\n";
const SUMMARY: &str = "governs the hooks a commit runs";
const BODY: &str = "# Governs the hooks\n\nThe hook prints a refusal and stops.\n";
/// [`BODY`] with one sentence changed, which is case A's edit.
const EDITED: &str = "# Governs the hooks\n\nThe hook prints a refusal and exits with status 2.\n";

/// A directory under the temporary directory that is removed when this value
/// is dropped, so a case that fails an assertion leaves nothing behind.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

fn scratch(label: &str) -> Scratch {
    let root = Scratch(std::env::temp_dir().join(format!(
        "headwater-governs-body-changed-{label}-{}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&*root);
    write(&root, HOOK, HOOK_BYTES);
    root
}

fn write(root: &Path, path: &str, bytes: &str) {
    let at = root.join(path);
    std::fs::create_dir_all(at.parent().expect("a parent")).expect("the directory creates");
    std::fs::write(at, bytes).expect("the file writes");
}

/// The digest `source-tree` records for one file, stated a second time here
/// from the bytes, as `governs_suspect.rs` states it.
fn expected(root: &Path, path: &str) -> String {
    let bytes = std::fs::read(root.join(path)).expect("the governed file reads");
    let manifest = format!("{path}\0{}\n", headwater_hash::digest(&bytes));
    headwater_hash::digest(manifest.as_bytes())
}

/// The entry under `governs:`: a reading stamp, a baseline stamp, or a bare
/// entry with no stamp at all.
fn entry(root: &Path, baseline: bool, unstamped: bool) -> String {
    if unstamped {
        return format!("    - {HOOK}");
    }
    let mut entry = format!(
        "    - to: {HOOK}\n      verified_revision: \"{}\"",
        expected(root, HOOK)
    );
    if baseline {
        entry.push_str("\n      verified_as: baseline");
    }
    entry
}

/// The bytes of the governing document.
fn text_of(last_verified: &str, summary: &str, entry: &str, body: &str) -> String {
    format!(
        "---\nid: GS-FIX-hooks\nstatus: current\nstatus_since: 2026-01-05\nlast_verified: \
         {last_verified}\nsummary: {summary}\nrelations:\n  governs:\n{entry}\n---\n\n{body}"
    )
}

/// A change that carries the document with `prior` as the version before it,
/// and the `verified` lines given. The prior bytes are handed to the reader
/// directly, so no file stands for them.
fn change(prior: &str, verified: &[&str], edges: &[(&str, &str)]) -> Change {
    changed(prior, verified, edges, false)
}

/// [`change`], and a `prior` line that names the hook too where `target` is
/// set: the change names the target of the edge.
fn changed(prior: &str, verified: &[&str], edges: &[(&str, &str)], target: bool) -> Change {
    let mut manifest = format!("headwater change 1\nprior\t{DOCUMENT}\tprior/{DOCUMENT}\n");
    if target {
        manifest.push_str(&format!("prior\t{HOOK}\tprior/{HOOK}\n"));
    }
    for path in verified {
        manifest.push_str(&format!("verified\t{path}\n"));
    }
    for (document, target) in edges {
        manifest.push_str(&format!("verified\t{document}\t{target}\n"));
    }
    let bytes = prior.as_bytes().to_vec();
    Unbound::read(&manifest, |_: &Path| Ok(bytes.clone()))
        .expect("the manifest reads")
        .bind(|_| true)
}

fn taxonomy() -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/governs-suspect.taxonomy.yml"),
    )
    .expect("the fixture taxonomy")
}

fn at() -> Context {
    Context::at(Date::parse(TODAY).expect("the date parses"))
}

fn run_in(root: &Path, ctx: &Context, cache: &mut Cache) -> Run {
    run_over(root, ctx, cache).1
}

/// [`run_in`], and the census the run read, so that a case can ask what the
/// run left computed on each document.
fn run_over(root: &Path, ctx: &Context, cache: &mut Cache) -> (census::Census, Run) {
    let corpus = Corpus::new(root, "governs-suspect");
    let source = taxonomy();
    let value = headwater_yaml::load(&source)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let taxonomy = Taxonomy::read(&value).expect("the taxonomy reads");
    let declarations = Declarations::read(&value).expect("the declarations read");
    let register = Register::read(&value).expect("the register reads");
    let shape = Shape::read(&value).expect("the shape reads");
    let taken = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &config,
    );
    let run = headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: LOCK,
            taxonomy: &taxonomy,
            shape: &shape,
            relations: &declarations,
            config: &config,
            register: &register,
            adoption: None,
            observations: &Observations::empty(),
            pin: None,
            lock_stale: None,
            agent_budgets: &[],
            scope_coverage: None,
            harvests: &[],
            imports: &[],
            source: "engine/crates/check/fixtures/governs-suspect.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        ctx,
        cache,
    );
    (taken, run)
}

fn of<'r>(run: &'r Run, rule: &str) -> Vec<&'r Finding> {
    run.findings.iter().filter(|f| f.rule == rule).collect()
}

/// One case: the document before and after, the change's statements, and
/// whether the target moves too.
struct Case {
    label: &'static str,
    baseline: bool,
    prior: (&'static str, &'static str, &'static str),
    now: (&'static str, &'static str, &'static str),
    verified: &'static [&'static str],
    edges: &'static [(&'static str, &'static str)],
    target_moves: bool,
    with_change: bool,
    unstamped: bool,
    names_target: bool,
}

const A: Case = Case {
    label: "a",
    baseline: false,
    prior: (YESTERDAY, SUMMARY, BODY),
    now: (YESTERDAY, SUMMARY, EDITED),
    verified: &[],
    edges: &[],
    target_moves: false,
    with_change: true,
    unstamped: false,
    names_target: false,
};

/// Build the corpus a case states, and run it. The stamp is the hook's digest
/// before any move, in both versions of the document.
fn ran(case: &Case) -> (Scratch, Run) {
    let root = scratch(case.label);
    let stamp = entry(&root, case.baseline, case.unstamped);
    let (lv, summary, body) = case.prior;
    let prior = text_of(lv, summary, &stamp, body);
    let (lv, summary, body) = case.now;
    write(&root, DOCUMENT, &text_of(lv, summary, &stamp, body));
    if case.target_moves {
        write(&root, HOOK, "refuse() { printf '%s\\n' \"$1\"; exit 2; }\n");
    }
    let ctx = match case.with_change {
        true => at().scoped_to(changed(
            &prior,
            case.verified,
            case.edges,
            case.names_target,
        )),
        false => at(),
    };
    let run = run_in(&root, &ctx, &mut Cache::disabled());
    (root, run)
}

/// Case A, the decisive one: one body sentence changed, the front matter the
/// same, and nothing in the change states a re-reading. One advisory finding
/// of the rule on the edge, with no patch.
#[test]
fn a_body_edit_with_no_stated_re_reading_is_reported_on_the_stamped_edge() {
    let (_root, run) = ran(&A);
    let found = of(&run, RULE);
    assert_eq!(found.len(), 1, "{found:?}");
    let finding = found[0];
    assert_eq!(finding.severity, Severity::Warn);
    assert_eq!(finding.path, DOCUMENT);
    assert!(finding.patch.is_none(), "{:?}", finding.patch);
    assert!(finding.message.contains(HOOK), "{}", finding.message);
    // The remedy names the three routes, the re-reading first.
    let remedy = &finding.remediation;
    let reread = remedy.find("last_verified").expect("names the facet");
    let document = remedy.find("--verified ").expect("names --verified");
    let edge = remedy
        .find("--verified-edge")
        .expect("names --verified-edge");
    assert!(reread < document && document < edge, "{remedy}");
    // The target did not move, so the drift rule says nothing about the edge.
    assert!(of(&run, SUSPECT).is_empty(), "{:?}", of(&run, SUSPECT));
}

/// Cases B, C and D: each of the ways a change states a re-reading of the
/// document or of the edge keeps the rule silent.
#[test]
fn a_stated_re_reading_keeps_the_rule_silent() {
    for case in [
        Case {
            label: "b",
            verified: &[DOCUMENT],
            ..A
        },
        Case {
            label: "c",
            edges: &[(DOCUMENT, HOOK)],
            ..A
        },
        Case {
            label: "d",
            now: (TODAY, SUMMARY, EDITED),
            ..A
        },
    ] {
        let (_root, run) = ran(&case);
        assert!(
            of(&run, RULE).is_empty(),
            "{}: {:?}",
            case.label,
            of(&run, RULE)
        );
    }
}

/// Case D', the backward twin of case D: the prior version reads a later
/// `last_verified` than the document does. A base revision ahead of the
/// working tree shows that for a document that only the base changed. Nobody
/// re-read the document, so the report stands (#2530).
#[test]
fn a_freshness_facet_that_moved_backward_does_not_silence_the_report() {
    let (_root, run) = ran(&Case {
        label: "d-backward",
        prior: (TODAY, SUMMARY, BODY),
        ..A
    });
    assert_eq!(of(&run, RULE).len(), 1, "{:?}", of(&run, RULE));
}

/// Case C', the edge-level route alone: a `verified` line about another target
/// of the same document states nothing about this edge.
#[test]
fn a_stated_re_reading_of_another_edge_does_not_silence_this_one() {
    let (_root, run) = ran(&Case {
        label: "c-other",
        edges: &[(DOCUMENT, ".githooks/pre-commit")],
        ..A
    });
    assert_eq!(of(&run, RULE).len(), 1, "{:?}", of(&run, RULE));
}

/// Cases E and F: an edit to the front matter alone, and an edit to the white
/// space of the body alone, change no text a reader reads against the target.
#[test]
fn a_front_matter_edit_or_a_white_space_edit_is_not_reported() {
    for case in [
        Case {
            label: "e",
            now: (YESTERDAY, "governs the two hooks a commit runs", BODY),
            ..A
        },
        Case {
            label: "f",
            now: (
                YESTERDAY,
                SUMMARY,
                "# Governs the hooks  \n\n\nThe hook prints a refusal and stops.   \n\n",
            ),
            ..A
        },
    ] {
        let (_root, run) = ran(&case);
        assert!(
            of(&run, RULE).is_empty(),
            "{}: {:?}",
            case.label,
            of(&run, RULE)
        );
    }
}

/// Case G: a baseline stamp records no reading, so a body edit cannot make it
/// less verified. The instance is skipped with that reason.
#[test]
fn a_baseline_stamp_is_skipped_with_the_reason() {
    let (_root, run) = ran(&Case {
        label: "g",
        baseline: true,
        ..A
    });
    assert!(of(&run, RULE).is_empty(), "{:?}", of(&run, RULE));
    let skipped: Vec<&str> = run
        .instances
        .iter()
        .filter(|instance| instance.rule == RULE)
        .filter_map(|instance| match &instance.outcome {
            Outcome::Skipped(why) => Some(why.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(skipped.len(), 1, "{skipped:?}");
    assert!(skipped[0].contains("baseline"), "{}", skipped[0]);
}

/// Case H: the body moved and the target moved too. The drift rule reports the
/// edge, and this rule does not report it a second time.
#[test]
fn an_edge_whose_target_moved_is_left_to_the_drift_rule() {
    let (_root, run) = ran(&Case {
        label: "h",
        target_moves: true,
        ..A
    });
    assert_eq!(of(&run, SUSPECT).len(), 1, "{:?}", of(&run, SUSPECT));
    assert!(of(&run, RULE).is_empty(), "{:?}", of(&run, RULE));
}

/// Case I: the run that reports case A offers `--fix` nothing to write on the
/// document, so the document's bytes, the stamp included, stay as they are.
/// `--fix` writes only the patches a run's findings carry.
#[test]
fn the_report_un_stamps_nothing() {
    let (_root, run) = ran(&Case { label: "i", ..A });
    assert_eq!(of(&run, RULE).len(), 1);
    let patched: Vec<&Finding> = run
        .findings
        .iter()
        .filter(|f| f.path == DOCUMENT && f.patch.is_some())
        .collect();
    assert!(patched.is_empty(), "{patched:?}");
}

/// Case J: a run with no change has no version before it to compare, so the
/// rule decides nothing.
#[test]
fn a_run_with_no_change_is_silent() {
    let (_root, run) = ran(&Case {
        label: "j",
        with_change: false,
        ..A
    });
    assert!(of(&run, RULE).is_empty(), "{:?}", of(&run, RULE));
}

/// The prior version is in the key: a warm run over case A, with the cache
/// a run over the unedited document filled, still reports, and a warm rerun
/// of case A reads the same as the cold one.
#[test]
fn the_cache_keys_the_prior_body() {
    let root = scratch("cache");
    let stamp = entry(&root, false, false);
    let prior = text_of(YESTERDAY, SUMMARY, &stamp, BODY);
    let fresh = || Cache::at(&root, LOCK, &headwater_check::rules_digest());
    let ctx = || at().scoped_to(change(&prior, &[], &[]));
    // The same body before and after: silent, and the cache holds the verdict.
    write(&root, DOCUMENT, &prior);
    let mut cache = fresh();
    let same = run_in(&root, &ctx(), &mut cache);
    assert!(of(&same, RULE).is_empty(), "{:?}", of(&same, RULE));
    cache.write(&root).expect("the cache writes");
    // The body moves: the verdict cached above must not be served.
    write(
        &root,
        DOCUMENT,
        &text_of(YESTERDAY, SUMMARY, &stamp, EDITED),
    );
    let mut cache = fresh();
    let warm = run_in(&root, &ctx(), &mut cache);
    assert_eq!(of(&warm, RULE).len(), 1, "{:?}", of(&warm, RULE));
    cache.write(&root).expect("the cache writes");
    // The same run again is served from the cache, and reads the same.
    let mut cache = fresh();
    let again = run_in(&root, &ctx(), &mut cache);
    assert!(cache.report().hits > 0, "the third run read the cache");
    assert_eq!(of(&again, RULE), of(&warm, RULE));
}

/// An entry with no stamp: nothing claims that a person read it, so a body
/// edit makes nothing less verified.
#[test]
fn an_unstamped_entry_is_not_reported() {
    let (_root, run) = ran(&Case {
        label: "unstamped",
        unstamped: true,
        ..A
    });
    assert!(of(&run, RULE).is_empty(), "{:?}", of(&run, RULE));
}

/// A change that names the target, and states no re-reading, is not a
/// re-reading: the body edit is still reported.
#[test]
fn a_change_that_only_names_the_target_is_not_a_re_reading() {
    let (_root, run) = ran(&Case {
        label: "names-target",
        names_target: true,
        ..A
    });
    assert_eq!(of(&run, RULE).len(), 1, "{:?}", of(&run, RULE));
}

/// A document of the corpus that declares no edge, written beside the one that
/// does, so that "no other document" in the case below has something to be
/// true of.
const OTHER: &str = "governs-suspect/other.md";

/// The paths of the documents of a census whose body digest a run computed.
fn digested(taken: &census::Census) -> Vec<&str> {
    taken
        .rows
        .iter()
        .filter(|row| {
            row.document
                .as_deref()
                .is_some_and(headwater_doc::Document::body_digest_computed)
        })
        .map(|row| row.path.as_str())
        .collect()
}

/// #2226: a run computes the body digest of a document only when this rule
/// compares it. A run with no change compares none, and leaves no document of
/// the corpus with a computed digest. The run that reports case A leaves one
/// on the declaring document and on no other.
#[test]
fn a_run_computes_the_body_digest_of_only_the_document_it_compares() {
    for (label, with_change) in [("lazy-silent", false), ("lazy-reported", true)] {
        let root = scratch(label);
        let stamp = entry(&root, false, false);
        let prior = text_of(YESTERDAY, SUMMARY, &stamp, BODY);
        write(
            &root,
            DOCUMENT,
            &text_of(YESTERDAY, SUMMARY, &stamp, EDITED),
        );
        write(
            &root,
            OTHER,
            "---\nid: GS-FIX-other\nstatus: current\nstatus_since: 2026-01-05\nlast_verified: \
             2026-11-30\nsummary: declares no edge\n---\n\n# Another document\n\nIt declares \
             nothing.\n",
        );
        let ctx = match with_change {
            true => at().scoped_to(change(&prior, &[], &[])),
            false => at(),
        };
        let (taken, run) = run_over(&root, &ctx, &mut Cache::disabled());
        let read: Vec<&str> = taken
            .rows
            .iter()
            .filter(|row| row.document.is_some())
            .map(|row| row.path.as_str())
            .collect();
        assert!(read.contains(&OTHER), "{label}: the census read {read:?}");
        match with_change {
            false => {
                assert!(of(&run, RULE).is_empty(), "{:?}", of(&run, RULE));
                assert_eq!(digested(&taken), Vec::<&str>::new(), "{label}");
            }
            true => {
                assert_eq!(of(&run, RULE).len(), 1, "{:?}", of(&run, RULE));
                assert_eq!(digested(&taken), vec![DOCUMENT], "{label}");
            }
        }
    }
}

/// A document with a blank or a null `id` is named by its path (#2910).
#[test]
fn an_edited_document_with_a_blank_id_is_named_by_its_path() {
    let root = scratch("blank-id");
    let entry = entry(&root, false, false);
    for id in [" \"\"", "", " ~"] {
        let text = |body: &str| {
            text_of(YESTERDAY, SUMMARY, &entry, body)
                .replace("id: GS-FIX-hooks", &format!("id:{id}"))
        };
        write(&root, DOCUMENT, &text(EDITED));
        let ctx = Context::over(
            Date::parse(TODAY).expect("the date parses"),
            change(&text(BODY), &[], &[]),
        );
        let run = run_in(&root, &ctx, &mut Cache::disabled());
        let found = of(&run, RULE);
        assert_eq!(found.len(), 1, "{id}: {found:?}");
        assert!(
            found[0]
                .message
                .starts_with(&format!("`{DOCUMENT}` changed the text of its body")),
            "{id}: {}",
            found[0].message
        );
    }
}
