// SPDX-License-Identifier: Apache-2.0
//! A voice regime that forbids a category this engine reads and one it does
//! not (#2666).
//!
//! `docs/interfaces/headwater-check.md` states the contract: the run reports on
//! the categories it reads, and it also skips once for each document with a
//! reason that names each category it does not read. The tree under
//! `fixtures/voice-unread/` holds one kind for each of the three regimes a
//! taxonomy can write: `partial`, which this engine reads in part, `foreign`,
//! which it cannot read, and `native`, which it reads in full.
//!
//! `mixed/clean.md` is the page that separates the two halves. It has no
//! finding, so a reason that travels with a finding, and not with the document,
//! says nothing about it.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::paint::ColorMode;
use headwater_check::{
    Cache, Context, Date, Declared, Detail, Grain, Outcome, Register, Run, Shape,
};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const PINNED: &str = "2026-08-12";

const RULE: &str = headwater_check::voice::RULE;

/// The reason a page under `partial` carries. It names both unread categories,
/// in the order the regime writes them, and not `future_intent`.
const PARTIAL: &str =
    "`partial` forbids hedging, weasel, and this engine has no pattern set for any of them";

/// The reason a page under `foreign` carries.
const FOREIGN: &str =
    "`foreign` forbids hedging, weasel, and this engine has no pattern set for any of them";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn source() -> String {
    std::fs::read_to_string(fixtures_dir().join("voice-unread.taxonomy.yml"))
        .expect("the fixture taxonomy")
}

fn run() -> Run {
    run_with(&source(), &mut Cache::disabled())
}

fn run_with(source: &str, cache: &mut Cache) -> Run {
    let corpus = Corpus::new(fixtures_dir(), "voice-unread");
    let loaded = headwater_yaml::load(source).expect("the fixture taxonomy loads");
    let root = loaded.value.as_map().expect("a mapping");

    let taxonomy = Taxonomy::read(root).expect("the taxonomy reads");
    let declarations = Declarations::read(root).expect("the declarations read");
    let register = Register::read(root).expect("the register reads");
    let shape = Shape::read(root).expect("the shape reads");
    let taken = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &config,
    );
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: "sha256:voice-unread-fixture",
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
            source: "engine/crates/check/fixtures/voice-unread.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        &Context::at(Date::parse(PINNED).expect("the pinned date")),
        cache,
    )
}

/// What the voice rule decided over one page, an entry for each instance: the
/// reason of a skip, and `ran` for an instance that reached a verdict.
fn outcomes<'a>(run: &'a Run, page: &str) -> Vec<&'a str> {
    run.instances
        .iter()
        .filter(|instance| instance.rule == RULE)
        .filter(|instance| {
            instance
                .reads
                .first()
                .is_some_and(|input| input.path == format!("voice-unread/{page}"))
        })
        .map(|instance| match &instance.outcome {
            Outcome::Skipped(why) => why.as_str(),
            _ => "ran",
        })
        .collect()
}

/// The findings of the voice rule, as `(path, line, message)`.
fn findings(run: &Run) -> Vec<(&str, usize, &str)> {
    run.findings
        .iter()
        .filter(|finding| finding.rule == RULE)
        .map(|finding| {
            (
                finding.path.as_str(),
                finding.line,
                finding.message.as_str(),
            )
        })
        .collect()
}

/// The decisive case: the finding of the category this engine reads stands, and
/// the run names the two categories it does not read.
#[test]
fn a_regime_read_in_part_reports_its_findings_and_names_each_unread_category() {
    let run = run();
    assert!(
        findings(&run).contains(&(
            "voice-unread/mixed/future.md",
            8,
            "`partial` forbids future_intent, and this sentence writes `will be`"
        )),
        "the category this engine reads lost its finding: {:?}",
        findings(&run)
    );
    assert_eq!(
        outcomes(&run, "mixed/future.md"),
        ["ran", PARTIAL],
        "the page gets its verdict and one skip that names the unread categories"
    );
    assert_eq!(
        run.coverage
            .skips()
            .iter()
            .filter(|(why, _)| why.contains("`partial`"))
            .collect::<Vec<_>>(),
        [&(PARTIAL.to_string(), 2)],
        "both pages under the regime share one reason"
    );
    let report = run.render(Detail::Brief, ColorMode::Plain);
    let flat = report.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains(&format!("2 skipped: {PARTIAL}")),
        "the default text report writes the reason:\n{report}"
    );
}

/// The skip belongs to the document and not to a finding.
#[test]
fn a_page_with_nothing_to_report_still_names_each_unread_category() {
    let run = run();
    assert_eq!(outcomes(&run, "mixed/clean.md"), ["ran", PARTIAL]);
    assert!(
        !findings(&run)
            .iter()
            .any(|(path, ..)| *path == "voice-unread/mixed/clean.md"),
        "{:?}",
        findings(&run)
    );
}

/// The skip covers the one document it names. A skip at the grain of the corpus
/// would put the voice rule among the barriers of the read set.
#[test]
fn each_voice_instance_covers_one_document() {
    let run = run();
    assert_eq!(outcomes(&run, "mixed/clean.md"), ["ran", PARTIAL]);
    for instance in run.instances.iter().filter(|found| found.rule == RULE) {
        assert_eq!(
            instance.grain,
            Grain::Document,
            "{:?} over {:?}",
            instance.outcome,
            instance.reads
        );
    }
}

/// A regime with no readable category already skips the whole instance, so it
/// gets no second one.
#[test]
fn a_regime_this_engine_cannot_read_skips_once() {
    assert_eq!(outcomes(&run(), "unread/future.md"), [FOREIGN]);
}

#[test]
fn a_regime_this_engine_reads_in_full_skips_nothing() {
    assert_eq!(outcomes(&run(), "known/future.md"), ["ran"]);
}

/// The unread names move no finding: the same corpus under a `partial` that
/// forbids `future_intent` alone reports the same lines.
#[test]
fn an_unread_category_moves_no_finding() {
    let source = source();
    let narrowed = source.replace(
        "partial: {forbid: [hedging, future_intent, weasel]}",
        "partial: {forbid: [future_intent]}",
    );
    assert_ne!(
        source, narrowed,
        "the fixture writes the regime on one line"
    );
    let narrowed = run_with(&narrowed, &mut Cache::disabled());
    assert_eq!(outcomes(&narrowed, "mixed/future.md"), ["ran"]);
    let with = run();
    assert_eq!(findings(&with), findings(&narrowed));
    assert_eq!(with.findings.len(), narrowed.findings.len());
}

/// The skip is never stored and always counted. A warm run serves the verdict
/// and says the skip again, and each instance is a hit, a miss or unkeyed.
#[test]
fn a_warm_run_writes_the_skip_again_and_counts_it() {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join("voice-unread-cache");
    match std::fs::remove_dir_all(&at) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("{} will not clear: {error}", at.display()),
    }
    std::fs::create_dir_all(&at).expect("the cache root");
    let source = source();
    let lock = "sha256:voice-unread-fixture";
    let rules = "sha256:voice-unread-rules";

    let mut cold = Cache::at(&at, lock, rules);
    let first = run_with(&source, &mut cold);
    cold.write(&at).expect("the cache writes");
    let second = run_with(&source, &mut Cache::at(&at, lock, rules));

    assert_eq!(
        first.render(Detail::EveryInstance, ColorMode::Plain),
        second.render(Detail::EveryInstance, ColorMode::Plain)
    );
    assert_eq!(second.cache.misses, 0, "{:?}", second.cache);
    assert_eq!(outcomes(&second, "mixed/future.md"), ["ran", PARTIAL]);
    for run in [&first, &second] {
        assert_eq!(
            run.cache.hits + run.cache.misses + run.cache.unkeyed,
            run.instances.len(),
            "{:?}",
            run.cache
        );
        assert_eq!(
            run.cache.unkeyed,
            run.instances
                .iter()
                .filter(|instance| !instance.ran())
                .count(),
            "{:?}",
            run.cache
        );
    }
}
