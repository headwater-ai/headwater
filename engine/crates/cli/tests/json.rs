// SPDX-License-Identifier: Apache-2.0
//! `--json`: the two spellings of one target, and every document it writes.
//!
//! # The clause
//!
//! [#321](https://github.com/headwater-ai/headwater/issues/321): "`--json` is
//! accepted wherever `--format json` already is, and `route`, `explain`, `gate`
//! and `conformance` emit JSON that `python3 -m json.tool` parses."
//!
//! Two halves and they fail differently. The first is an aliasing claim, and
//! the way it goes wrong is that one name reaches a slightly different code
//! path — so it is held by `cmp` over both streams and the exit status, and
//! never by reading two outputs that look alike. The second is a claim that
//! bytes are JSON, and the way *that* goes wrong is that the producer's own
//! reader is forgiving in the same places the producer is loose. So the reading
//! below is done by a parser this repository did not write.
//!
//! # Why the external parser, and what happens where it is absent
//!
//! `python3 -m json.tool` is the clause's own bar and it is deliberately not
//! this system: `headwater_yaml` is both halves of a protocol here, and a
//! round-trip through it would prove that one crate agrees with itself.
//! [`oracle`] runs it and `HEADWATER_JSON_ORACLE` turns "it did not run" into a
//! failure. That is the shape `engine/crates/adapter/tests/fixtures.rs`
//! already uses for the SARIF validator, and `engine/crates/hash/tests/oracle.rs`
//! for the SHA-256 one. The `Test` step of `.github/workflows/ci.yml` sets four
//! such variables, which is those three and `HEADWATER_STOCK_VALIDATOR`. The
//! in-tree parse runs either way, so a machine with no `python3` still holds the
//! shape and says which half it did not run.
//!
//! # The root
//!
//! This repository, because three of the four new documents are about a corpus
//! and the interesting values only exist over a real one: `conformance` has
//! rules with gaps and a waiver, `gate` has two barriers, and `route` has
//! pointers with summaries in them. Every invocation is well under a second.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common;

/// The repository this test tree sits in.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// This process's own directory. Keyed on the pid because a runner such as
/// cargo-nextest runs each case as its own process, several at once (#2290):
/// a directory shared between processes let one case remove another's
/// `taxonomy publish --out`.
fn scratch() -> PathBuf {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("json-{}", std::process::id()));
    std::fs::create_dir_all(&at).expect("the directory is there");
    at
}

/// A fresh, absent directory for one `taxonomy publish --out`. That verb
/// refuses a directory that exists and holds anything, and `documents()` runs
/// once per case. A counter inside the pid's directory: `cargo test` runs a
/// target's cases as threads of one process, so the pid is one number for all
/// of them, and nextest runs each case as a process whose counter starts at 0.
fn publish_out() -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let at = scratch().join(format!("publish-{}", NEXT.fetch_add(1, Ordering::SeqCst)));
    if at.exists() {
        std::fs::remove_dir_all(&at).expect("the leftover is removed");
    }
    at
}

/// The two streams held apart, because an artifact is on one and an account of
/// a refusal is on the other.
#[derive(Debug, Clone)]
struct Ran {
    code: Option<i32>,
    out: Vec<u8>,
    err: Vec<u8>,
}

impl Ran {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).into_owned()
    }
}

/// A corpus that declares two export profiles, `control` and `filtered`. This
/// repository declared two until #1251, and it is where a case that needs a
/// second profile now points its `--root`.
const TWO_PROFILES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/answered-export");

/// The binary over this repository, or over the corpus a case names with its
/// own `--root`.
fn ran(arguments: &[&str]) -> Ran {
    let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
    command.args(arguments);
    if !arguments.contains(&"--root") {
        command.arg("--root").arg(repository());
    }
    if arguments == SHARING_PROBE {
        TEST_PROBE_STARTS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    let output = command.output().expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: output.stdout,
        err: output.stderr,
    }
}

/// A command line that only [`a_command_line_two_cases_ask_for_runs_once_in_a_process`]
/// asks for, and how many times [`ran`] has started the binary for it. A count
/// of this test target's own work, and nothing about the engine.
const SHARING_PROBE: &[&str] = &["route", "--json", "a task only the sharing case asks for"];
static TEST_PROBE_STARTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The binary over this repository, run once in this process for each command
/// line, however many cases ask for it (#2291).
///
/// A whole-corpus run of the debug binary that `cargo test` builds takes 10 to
/// 47 s, and the cases of this target asked for some lines three times. Two
/// threads that ask for one line wait on one run. A case whose property is two
/// runs, such as two spellings of one target, calls [`ran`] instead.
fn shared(arguments: &[&str]) -> Ran {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock, PoisonError};
    type Runs = Mutex<HashMap<Vec<String>, Arc<OnceLock<Ran>>>>;
    static RUNS: OnceLock<Runs> = OnceLock::new();
    let key = arguments
        .iter()
        .map(|argument| argument.to_string())
        .collect();
    let run = {
        let mut runs = RUNS
            .get_or_init(Runs::default)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        Arc::clone(runs.entry(key).or_default())
    };
    run.get_or_init(|| ran(arguments)).clone()
}

/// A task this corpus answers, and one it does not.
const ANSWERED: &str = "what does a check know about the front matter of a document";
const UNANSWERED: &str = "xyzzy plugh frobnicate quuxbar";

/// A read set of this tree, written once per process: once per run of this
/// target under `cargo test`, and once per case under nextest.
fn read_set() -> PathBuf {
    let path = scratch().join("run.readset");
    if !path.exists() {
        let written = ran(&["check", "--read-set", path.to_str().expect("a path")]);
        assert_eq!(
            written.code,
            Some(0),
            "the read set is written: {written:?}"
        );
    }
    path
}

/// A file at the shape `sweep plan` asks an agent to write back, carrying this
/// taxonomy's own digest.
///
/// The digest is read out of the plan rather than written here, so a taxonomy
/// change moves it by itself. A literal would refuse on the first resolve after
/// any package edit.
fn sweep_return() -> PathBuf {
    let path = scratch().join("return.yml");
    if !path.exists() {
        let plan = ran(&["sweep", "plan"]).text();
        let taxonomy = plan
            .lines()
            .find(|line| line.trim_start().starts_with("taxonomy: sha256:"))
            .expect("the plan states the taxonomy it was written against")
            .trim()
            .to_string();
        std::fs::write(&path, format!("{taxonomy}\nslice: .\nfindings: []\n"))
            .expect("the return file writes");
    }
    path
}

/// The four command lines that accept both spellings of one target.
///
/// **`check` carries `--no-cache`, and without it the comparison below is a
/// coin toss.** `docs/interfaces/headwater-check.md` says why: the report goes
/// to standard output and the cache accounting goes to standard error, "because
/// it is a fact about the disk of one machine rather than about the corpus". So
/// the first run of a pair evaluates and writes the cache and the second serves
/// from it, and their standard-error lines differ by construction — on a cold
/// tree, and not on a warm one. `--no-cache` makes both runs report the same
/// accounting because neither reads or writes a cache, and [the check layer](../../../../docs/spec/check-layer.md) fixes that
/// the flag moves no byte of standard output, so nothing about the artifact
/// under comparison is weakened.
///
/// The other three write no such line: `capture` and `sweep report` put nothing
/// on standard error, and `export` puts a loss-set account there that is a fact
/// about the corpus.
///
/// **Every command line here succeeds, and that is the scope of the property.**
/// The equality below is about the artifact a run writes. It is not about a
/// refusal: HW-DR-0043 rules that a message a person reads names the spelling
/// they typed, so `export --json --check` and `export --format json --check`
/// deliberately write *different* standard error.
/// [`a_refusal_names_the_spelling_the_caller_typed`] holds that half.
fn both_spellings() -> Vec<(&'static str, Vec<String>)> {
    let returned = sweep_return().to_str().expect("a path").to_string();
    vec![
        ("check", vec!["check".to_string(), "--no-cache".to_string()]),
        ("capture", vec!["capture".to_string()]),
        // This corpus declares one profile, `default`, since #1251 stopped
        // committing its graph export, so `--format` needs no `--profile`.
        ("export", vec!["export".to_string()]),
        (
            "sweep report",
            vec!["sweep".to_string(), "report".to_string(), returned],
        ),
    ]
}

/// `taxonomy diff --json`, over a root of one document and an artifact of the
/// package that root takes.
///
/// Not over this repository. `diff` runs the check layer twice over the whole
/// corpus, which measured 78.7 s for one debug run here on 2026-12-01, and
/// `documents()` is read by three cases. The small root is the one
/// `tests/diff.rs` runs over, and each call takes a root of its own, because
/// the three cases run at once.
fn diff_document() -> Ran {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = common::Root::new(&format!(
        "json-diff-{}",
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let artifact = root.at.join("released");
    let artifact = artifact.to_str().expect("a path");
    let published = root.run(&["taxonomy", "publish", "--out", artifact]);
    assert_eq!(
        published.code,
        Some(0),
        "the artifact publishes: {published:?}"
    );
    let output = root
        .command()
        .args([
            "taxonomy",
            "diff",
            artifact,
            "--json",
            "--now",
            "2026-08-01",
        ])
        .arg("--root")
        .arg(&root.at)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: output.stdout,
        err: output.stderr,
    }
}

/// `taxonomy migrate --json`, the dry run, over the root [`diff_document`]
/// takes and a candidate 2.0.0 of its package that ships one payload.
///
/// `migrate` refuses an artifact with no payload for the move, so the candidate
/// carries one. Its one step names a facet value no document carries, so it is
/// a task that reaches nothing, and the run writes nothing.
fn migrate_document() -> Ran {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = common::Root::new(&format!(
        "json-migrate-{}",
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let package = root.at.join(".headwater/packages/headwater-standard");
    let taxonomy = package.join("taxonomy.yml");
    let text = std::fs::read_to_string(&taxonomy).expect("the taxonomy reads");
    assert!(text.contains("version: 1.0.0"), "the base is at 1.0.0");
    std::fs::write(
        &taxonomy,
        text.replacen("version: 1.0.0", "version: 2.0.0", 1),
    )
    .expect("the taxonomy writes");
    let manifest = package.join("package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    let bundles = (text.lines())
        .find(|line| line.starts_with("  bundles: "))
        .expect("the manifest states its bundles")
        .to_string();
    let text = text
        .replacen("version: 1.0.0", "version: 2.0.0", 1)
        .replacen(&bundles, &format!("{bundles}\n  migrations: migrations"), 1);
    std::fs::write(&manifest, text).expect("the manifest writes");
    std::fs::create_dir_all(package.join("migrations")).expect("the payload directory is there");
    std::fs::write(
        package.join("migrations/1-to-2.yml"),
        "migration:\n  format: 1\n  from: \">=1 <2\"\n  to: \">=2 <3\"\n\nsteps:\n  - subject: \
         facet_value\n    facet: audience\n    from: audience\n    to: []\n    task: >-\n      \
         Say who each decision is written for.\n    because: >-\n      A reader could not tell \
         which decisions were written for them.\n",
    )
    .expect("the payload writes");

    let artifact = root.at.join("released");
    let artifact = artifact.to_str().expect("a path");
    let published = root.run(&["taxonomy", "publish", "--out", artifact]);
    assert_eq!(
        published.code,
        Some(0),
        "the candidate publishes: {published:?}"
    );
    let output = root
        .command()
        .args([
            "taxonomy",
            "migrate",
            artifact,
            "--json",
            "--now",
            "2026-08-01",
        ])
        .arg("--root")
        .arg(&root.at)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: output.stdout,
        err: output.stderr,
    }
}

/// How many rows `documents()` has started a binary for in this process.
///
/// A count of this test target's own work, read by
/// [`a_command_line_two_cases_ask_for_runs_once_in_a_process`]. It says nothing
/// about the engine.
static TEST_DOCUMENT_ROWS_STARTED: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Every JSON document this binary writes, named, written once in this process.
///
/// Three cases read these rows, and before #2291 each one ran all thirteen
/// again. The rows run at once, because each is a separate process and most of
/// them are a whole run over this repository.
fn documents() -> &'static [(&'static str, Ran)] {
    static ROWS: std::sync::OnceLock<Vec<(&'static str, Ran)>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let rows = document_rows();
        TEST_DOCUMENT_ROWS_STARTED.fetch_add(rows.len(), std::sync::atomic::Ordering::SeqCst);
        rows
    })
}

/// One run of each row of [`documents`], on a thread of its own.
///
/// A row whose command line another case also runs comes from [`shared`].
fn document_rows() -> Vec<(&'static str, Ran)> {
    let returned = sweep_return();
    let returned = returned.to_str().expect("a path");
    let recorded = read_set();
    let recorded = recorded.to_str().expect("a path");
    let source = repository().join("taxonomy-source/headwater-standard");
    let source = source.to_str().expect("a path");
    let out = publish_out();
    let out = out.to_str().expect("a path");
    type Row<'a> = (&'static str, Box<dyn FnOnce() -> Ran + Send + 'a>);
    let rows: Vec<Row<'_>> = vec![
        ("check --json", Box::new(|| ran(&["check", "--json"]))),
        ("capture --json", Box::new(|| ran(&["capture", "--json"]))),
        ("export --json", Box::new(|| ran(&["export", "--json"]))),
        (
            "sweep report --json",
            Box::new(|| ran(&["sweep", "report", returned, "--json"])),
        ),
        // The publisher's half of the handoff #353 is about. `--from` names the
        // maintained source rather than `--package`: the copy under `.headwater/packages/`
        // carries a release record, so it was vendored, and publish refuses it.
        (
            "taxonomy publish --json",
            Box::new(|| {
                ran(&[
                    "taxonomy", "publish", "--json", "--from", source, "--out", out,
                ])
            }),
        ),
        ("taxonomy diff --json", Box::new(diff_document)),
        ("taxonomy migrate --json", Box::new(migrate_document)),
        (
            "route --json, offered",
            Box::new(|| shared(&["route", "--json", ANSWERED])),
        ),
        (
            "route --json, silent",
            Box::new(|| shared(&["route", "--json", UNANSWERED])),
        ),
        (
            "explain --json",
            Box::new(|| shared(&["explain", "--json", "docs/spec/check-layer.md"])),
        ),
        (
            "gate --json",
            Box::new(|| shared(&["gate", "--json", "--read-set", recorded])),
        ),
        (
            "conformance --json",
            Box::new(|| shared(&["conformance", "--json"])),
        ),
        (
            "conformance --json --level",
            Box::new(|| shared(&["conformance", "--json", "--level", "L1"])),
        ),
    ];
    std::thread::scope(|scope| {
        let started: Vec<_> = rows
            .into_iter()
            .map(|(name, run)| (name, scope.spawn(run)))
            .collect();
        started
            .into_iter()
            .map(|(name, running)| {
                let run = running
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
                (name, run)
            })
            .collect()
    })
}

/// The two spellings write the same bytes, on both streams, with one status.
///
/// `cmp` and not an eyeball. The way an alias goes wrong is that one name
/// reaches a code path that is *almost* the other, and two artifacts that both
/// look like JSON reports of the same run is exactly what that produces.
#[test]
fn the_two_spellings_of_one_target_write_the_same_bytes() {
    for (name, base) in both_spellings() {
        let mut with_flag: Vec<&str> = base.iter().map(String::as_str).collect();
        with_flag.push("--json");
        let mut with_format: Vec<&str> = base.iter().map(String::as_str).collect();
        with_format.extend(["--format", "json"]);

        let flagged = ran(&with_flag);
        let formatted = ran(&with_format);
        assert_eq!(
            flagged.code, formatted.code,
            "`{name} --json` and `{name} --format json` exit alike"
        );
        assert_eq!(
            flagged.out, formatted.out,
            "`{name} --json` writes the bytes `{name} --format json` writes"
        );
        assert_eq!(
            flagged.err, formatted.err,
            "`{name} --json` accounts for itself as `{name} --format json` does"
        );
        assert!(
            !flagged.out.is_empty(),
            "`{name} --json` writes something, so the comparison above is not two empty files"
        );
    }
}

/// A command line that names one target twice is refused.
///
/// Neither resolved nor silently preferred. A precedence rule is how a caller
/// states a value and the engine substitutes its own, which is the defect
/// [#337](https://github.com/headwater-ai/headwater/issues/337) and
/// [#338](https://github.com/headwater-ai/headwater/issues/338) are open about,
/// and this verb surface has just gained a second name for one value.
///
/// Exit exactly 1 and never `clap`'s own 2: `docs/interfaces/headwater-check.md`
/// states fifteen reasons for exit 1 under *"There is no third status"*.
#[test]
fn a_command_line_that_names_one_target_twice_is_refused() {
    for (name, base) in both_spellings() {
        let mut arguments: Vec<&str> = base.iter().map(String::as_str).collect();
        arguments.extend(["--json", "--format", "json"]);
        let refused = ran(&arguments);
        assert_eq!(
            refused.code,
            Some(1),
            "`{name} --json --format json` is refused with exit 1: {refused:?}"
        );
        let says = String::from_utf8_lossy(&refused.err);
        assert!(
            says.contains("--json") && says.contains("--format"),
            "the refusal names both spellings: {says}"
        );
        assert!(
            refused.out.is_empty(),
            "and it writes no half-artifact: {}",
            refused.text()
        );
    }
}

/// Every command line that refuses under a JSON target, in both spellings.
///
/// Ten refusals and the four the second spelling reaches. Each one is decided
/// before anything is written: a target this corpus does not carry, a flag
/// with no value, a rung the ladder does not name, a pair of flags the parser
/// holds in conflict, or a choice the engine will not make for a caller.
///
/// `check` is deliberately absent past the parse conflict, because seven of its
/// fifteen exit-1 reasons are decided *after* the report is on standard output.
/// [`a_run_that_completed_and_then_failed_still_wrote_its_document`] holds that
/// half, and the pair of them is the boundary rather than either alone.
fn refusals() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        (
            "explain --json, no such document",
            vec!["explain", "--json", "docs/spec/no-such-part.md"],
        ),
        ("explain --json, no target", vec!["explain", "--json"]),
        (
            "gate --json, no such read set",
            vec!["gate", "--json", "--read-set", "no-such.readset"],
        ),
        ("gate --json, no read set", vec!["gate", "--json"]),
        (
            "conformance --json, no such rung",
            vec!["conformance", "--json", "--level", "L99"],
        ),
        ("route --json, no task", vec!["route", "--json"]),
        (
            "sweep report --json, no such file",
            vec!["sweep", "report", "no-such.yml", "--json"],
        ),
        (
            "sweep report --format json, no such file",
            vec!["sweep", "report", "no-such.yml", "--format", "json"],
        ),
        ("export --json --check", vec!["export", "--json", "--check"]),
        (
            "export --format json --check",
            vec!["export", "--format", "json", "--check"],
        ),
        // This corpus declares one profile, so the two-or-more-profiles
        // refusal is asked of the fixture corpus that declares two.
        (
            "export --json, two profiles",
            vec!["export", "--json", "--root", TWO_PROFILES],
        ),
        (
            "export --format json, two profiles",
            vec!["export", "--format", "json", "--root", TWO_PROFILES],
        ),
        (
            "taxonomy publish --json, no --out",
            vec!["taxonomy", "publish", "--json"],
        ),
        (
            "taxonomy publish --json, --package beside --from",
            vec![
                "taxonomy",
                "publish",
                "--json",
                "--package",
                "headwater/standard",
                "--from",
                "taxonomy-source/headwater-standard",
            ],
        ),
        (
            "taxonomy diff --json, no artifact",
            vec!["taxonomy", "diff", "--json"],
        ),
        (
            "taxonomy diff --json, no such artifact",
            vec!["taxonomy", "diff", "no-such-artifact", "--json"],
        ),
        // Like the two `diff` rows above, these cannot fail before the flag
        // exists: clap refuses an unknown `--json` with exit 1, an empty
        // standard output and a sentence on standard error, which is all this
        // case asks. They hold the rule once the flag parses.
        (
            "taxonomy migrate --json, no artifact",
            vec!["taxonomy", "migrate", "--json"],
        ),
        (
            "taxonomy migrate --json, no such artifact",
            vec!["taxonomy", "migrate", "no-such-artifact", "--json"],
        ),
        (
            "check --json --format json",
            vec!["check", "--json", "--format", "json"],
        ),
        (
            "capture --json --format json",
            vec!["capture", "--json", "--format", "json"],
        ),
    ]
}

/// A refusal is an English sentence on standard error and never a document.
///
/// [HW-DR-0043](../../../../docs/decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md)
/// rules that `--json` names the shape of an artifact and moves neither the
/// stream a refusal is written on nor the grammar it is written in. A consumer
/// that reads standard output on exit 1 therefore reads nothing, and the
/// account is on the other stream for it to print or to log.
///
/// The way this goes wrong is a half-artifact: an emitter that opened a
/// document, wrote an opening brace and a member or two, and then met the
/// condition it refuses on. That leaves bytes on standard output that no parser
/// completes, and it is what the emptiness assertion below is for.
#[test]
fn a_refusal_writes_no_document_and_accounts_for_itself_on_the_other_stream() {
    for (name, arguments) in refusals() {
        let refused = shared(&arguments);
        assert_eq!(
            refused.code,
            Some(1),
            "`{name}` is refused with exit 1: {refused:?}"
        );
        assert!(
            refused.out.is_empty(),
            "`{name}` writes nothing to standard output, and it wrote: {}",
            refused.text()
        );
        assert!(
            !refused.err.is_empty(),
            "`{name}` says why on standard error: {refused:?}"
        );
    }
}

/// The other side of the boundary, so the case above is not read as a rule.
///
/// "Standard output is empty when the status is 1" is **false** for `check`.
/// `docs/interfaces/headwater-check.md` states it under *Exit status*: the
/// report is written before the last seven of the fifteen reasons are decided, so
/// a run that exits 1 for one of those seven still put a whole report there.
/// Without this case, a future change that suppressed the report on any
/// non-zero exit would pass the case above and break the contract.
///
/// An unwritable read-set path is one of those five. The run evaluates the
/// corpus, writes the document, fails to record the read set, and says so on
/// standard error.
#[test]
fn a_run_that_completed_and_then_failed_still_wrote_its_document() {
    let unwritable = scratch().join("no-such-directory").join("run.readset");
    let unwritable = unwritable.to_str().expect("a path");
    for (name, arguments) in [
        (
            "check --json",
            vec!["check", "--json", "--read-set", unwritable],
        ),
        (
            "check --format json",
            vec!["check", "--format", "json", "--read-set", unwritable],
        ),
    ] {
        let failed = ran(&arguments);
        assert_eq!(
            failed.code,
            Some(1),
            "`{name}` with an unwritable read set exits 1: {failed:?}"
        );
        assert!(
            !failed.err.is_empty(),
            "`{name}` says which path it could not write: {failed:?}"
        );
        let artifact = failed.text();
        let parsed = headwater_yaml::load(&artifact)
            .unwrap_or_else(|_| panic!("`{name}` put a whole JSON report on standard output"));
        assert!(
            member(&parsed.value, "version").is_some(),
            "`{name}` wrote the whole document and not a prefix of one: {artifact}"
        );
    }
}

/// A stream that cannot be written is an exit of 1, and never a panic.
///
/// [#1095](https://github.com/headwater-ai/headwater/issues/1095): a build on a
/// full disk read exit 101 and an empty message after a complete JSON report.
/// The report had reached standard output. The cache accounting line to
/// standard error then failed, the write panicked, and the panic message went
/// to the same full stream. `docs/interfaces/headwater-check.md` states the
/// twelfth reason under *Exit status*: a stream that could not be written.
///
/// `/dev/full` is the disk that is full, and it is on every Linux host.
#[cfg(target_os = "linux")]
#[test]
fn the_report_survives_a_standard_error_that_cannot_be_written() {
    use std::process::Stdio;
    let full = std::fs::File::options()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--format", "json", "--root"])
        .arg(repository())
        .stdout(Stdio::piped())
        .stderr(full)
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(1),
        "a standard error that cannot be written exits 1 and does not panic"
    );
    let artifact = String::from_utf8_lossy(&output.stdout).into_owned();
    let parsed = headwater_yaml::load(&artifact)
        .unwrap_or_else(|_| panic!("the whole JSON report is on standard output: {artifact}"));
    assert!(
        member(&parsed.value, "version").is_some(),
        "the report is the whole document and not a prefix of one"
    );
}

/// The other stream: a report that cannot reach standard output says so once.
///
/// The verb tries one sentence on standard error that names standard output
/// and the error the host gave, and it exits 1. A panic here would print
/// Rust's own message and exit 101, which no caller can tell from a defect.
#[cfg(target_os = "linux")]
#[test]
fn a_report_that_cannot_reach_standard_output_exits_1_and_says_so() {
    use std::process::Stdio;
    let full = std::fs::File::options()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--format", "json", "--root"])
        .arg(repository())
        .stdout(full)
        .stderr(Stdio::piped())
        .output()
        .expect("the binary runs");
    let says = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "a standard output that cannot be written exits 1: {says}"
    );
    assert!(
        says.contains("standard output") && says.contains("No space left"),
        "standard error names the stream and the error: {says}"
    );
    assert!(!says.contains("panicked"), "the verb did not panic: {says}");
}

/// A cache that cannot be written is one line on standard error, and it moves
/// no verdict and no byte of the report.
///
/// Two shapes, one for each end of `Cache::write`. A regular file at
/// `.headwater/cache` stops the verb from making the directory. A directory
/// at `.headwater/cache/checks` lets it make the directory and the
/// `.gitignore`, and stops the last write, the one that holds the cache. Both
/// hold for every user, root included, where a mode bit does not. The
/// contract calls a cache that cannot be read "not an error", and a cache that
/// cannot be written is the same cost: one full run next time.
#[test]
fn an_unwritable_cache_is_reported_by_path_and_moves_no_verdict() {
    for (label, blocked, block) in [
        (
            "json-unwritable-cache-directory",
            ".headwater/cache",
            (|at: &Path| {
                std::fs::write(at.join(".headwater/cache"), "not a directory\n")
                    .expect("the file that blocks the cache directory writes");
            }) as fn(&Path),
        ),
        (
            "json-unwritable-cache-file",
            ".headwater/cache/checks",
            (|at: &Path| {
                std::fs::create_dir_all(at.join(".headwater/cache/checks"))
                    .expect("the directory that blocks the cache file is made");
            }) as fn(&Path),
        ),
    ] {
        let root = common::Root::shaped(label, |_| {});
        block(&root.at);
        let cached = root.run(&["check", "--format", "json"]);
        let uncached = root.run(&["check", "--format", "json", "--no-cache"]);
        assert_eq!(
            cached.code,
            Some(0),
            "a cache that cannot be written at `{blocked}` is not an error: {cached:?}"
        );
        // The line names the path as the host spells it, so on Windows the
        // parts below the root are joined with `\` (#1601).
        let native = blocked.replace('/', std::path::MAIN_SEPARATOR_STR);
        assert!(
            cached.err.contains("cache not written")
                && (cached.err.contains(blocked) || cached.err.contains(&native)),
            "standard error names `{blocked}`, the path that could not be written: {}",
            cached.err
        );
        assert!(
            cached.err.contains("os error"),
            "and the error the host gave: {}",
            cached.err
        );
        assert_eq!(
            cached.out, uncached.out,
            "standard output is the bytes of a run with no cache, with `{blocked}` blocked"
        );
    }
}

/// `--fix` with a standard error that cannot be written still patches, and
/// still puts the whole report on standard output.
///
/// The contract says that where standard error fails, the report on standard
/// output stays complete. Under `--fix` the account of the patches and the
/// line for an unwritable cache both go to standard error before the report,
/// so a failed line there must not stop the patch or the report. The cache is
/// blocked here too, because that line is the first one `fix` writes, before
/// it writes any patch.
#[cfg(target_os = "linux")]
#[test]
fn a_fix_whose_account_cannot_be_written_still_patches_and_reports() {
    use std::process::Stdio;
    const DOCUMENT: &str = "docs/decisions/0001-the-warrant-a-person-set.md";
    let root = common::Root::shaped("json-fix-stderr-full", |at| {
        let path = at.join(DOCUMENT);
        let mut text = std::fs::read_to_string(&path).expect("the document reads");
        text.push_str("\nThe behaviour of the corpus.\n");
        std::fs::write(&path, text).expect("the document writes");
    });
    std::fs::write(root.at.join(".headwater/cache"), "not a directory\n")
        .expect("the file that blocks the cache writes");
    let full = std::fs::File::options()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--fix", "--format", "json", "--root"])
        .arg(&root.at)
        .stdout(Stdio::piped())
        .stderr(full)
        .output()
        .expect("the binary runs");
    let patched = std::fs::read_to_string(root.at.join(DOCUMENT)).expect("the document reads");
    assert!(
        patched.contains("The behavior of the corpus.") && !patched.contains("behaviour"),
        "the patch landed although standard error failed: {patched}"
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "a standard error that cannot be written exits 1 under `--fix` too"
    );
    let artifact = String::from_utf8_lossy(&output.stdout).into_owned();
    let parsed = headwater_yaml::load(&artifact)
        .unwrap_or_else(|_| panic!("the whole JSON report is on standard output: {artifact}"));
    assert!(
        member(&parsed.value, "version").is_some(),
        "the report is the whole document and not a prefix of one"
    );
}

/// A refusal names the spelling the caller typed, and never the other one.
///
/// `chosen()` folds `--json` onto `--format json` so that the two write the
/// same artifact byte for byte, which is what
/// [`the_two_spellings_of_one_target_write_the_same_bytes`] holds. A message a
/// person reads is not an artifact, and quoting a flag that is not on the
/// command line in front of them is a wrong instruction rather than a
/// cosmetic one. `export` is the whole surface: it is the only verb whose
/// refusals are reached with a target already named.
///
/// Both directions in one case, because the way this goes wrong is that one
/// spelling is fixed and the other is left saying the first one's name.
#[test]
fn a_refusal_names_the_spelling_the_caller_typed() {
    for (name, arguments, typed, untyped) in [
        (
            "export --json --check",
            vec!["export", "--json", "--check"],
            "--json",
            "--format",
        ),
        (
            "export --format json --check",
            vec!["export", "--format", "json", "--check"],
            "--format",
            "--json",
        ),
        (
            "export --json, two profiles",
            vec!["export", "--json", "--root", TWO_PROFILES],
            "--json",
            "--format",
        ),
        (
            "export --format json, two profiles",
            vec!["export", "--format", "json", "--root", TWO_PROFILES],
            "--format",
            "--json",
        ),
    ] {
        let refused = ran(&arguments);
        assert_eq!(
            refused.code,
            Some(1),
            "`{name}` is refused with exit 1: {refused:?}"
        );
        let says = String::from_utf8_lossy(&refused.err);
        assert!(
            says.contains(typed),
            "`{name}` names `{typed}`, the spelling it was given: {says}"
        );
        assert!(
            !says.contains(untyped),
            "`{name}` does not name `{untyped}`, which nobody typed: {says}"
        );
    }
}

/// Every document parses, and the parser is not this system.
///
/// The count at the end is held to the list rather than to a number written
/// here: a literal was a second copy of `documents()`'s length, and it went
/// red in CI, where the oracle is required, the first time a writer joined the
/// list.
#[test]
fn every_document_this_binary_writes_is_read_by_a_parser_that_is_not_this_one() {
    let documents = documents();
    let expected = documents.len();
    let mut outside = 0;
    for (name, run) in documents {
        assert!(
            !run.out.is_empty(),
            "`{name}` writes a document at all: {run:?}"
        );
        let artifact = run.text();
        headwater_yaml::load(&artifact)
            .unwrap_or_else(|errors| panic!("`{name}` does not parse in tree: {errors:?}"));
        if let Some(refusal) = oracle(&artifact) {
            panic!("`{name}` is not JSON by the clause's own reading: {refusal}");
        }
        if std::env::var_os("HEADWATER_JSON_ORACLE").is_some() {
            outside += 1;
        }
    }
    if std::env::var_os("HEADWATER_JSON_ORACLE").is_some() {
        assert_eq!(
            outside, expected,
            "every document reached the outside parser"
        );
    }
}

/// `python3 -m json.tool` over one artifact: `None` where it read the bytes,
/// and the refusal where it did not.
///
/// Where `python3` is absent this returns `None` too, and the note says so.
/// `HEADWATER_JSON_ORACLE` turns that into a failure, so this reading cannot go
/// quiet by losing a dependency. That is the shape the SARIF validator and the
/// SHA-256 oracle already have here, and the `Test` step of CI sets all three of
/// those variables along with `HEADWATER_STOCK_VALIDATOR`.
fn oracle(artifact: &str) -> Option<String> {
    let required = std::env::var_os("HEADWATER_JSON_ORACLE").is_some();
    let written = scratch().join("artifact.json");
    std::fs::write(&written, artifact).expect("the artifact writes");
    let ran = Command::new("python3")
        .args(["-m", "json.tool", written.to_str().expect("a path")])
        .output();
    let reason = match ran {
        Ok(output) if output.status.success() => return None,
        // A stand-in that answers non-zero with nothing on its stderr is the
        // shape a shadowed interpreter takes, so the status is the reason where
        // there is no other.
        Ok(output) => match String::from_utf8_lossy(&output.stderr).trim() {
            "" => format!("it exited {}", output.status),
            said => said.to_string(),
        },
        Err(error) => error.to_string(),
    };
    // A parser that ran and refused is the finding. A parser that could not run
    // is a fact about this host, and only the first is returned as a refusal.
    if reason.contains("Expecting") || reason.contains("Invalid") || reason.contains("Extra data") {
        return Some(reason);
    }
    assert!(
        !required,
        "HEADWATER_JSON_ORACLE is set and `python3 -m json.tool` did not run, so nothing outside \
         this repository read these bytes: {reason}"
    );
    eprintln!(
        "note: `python3 -m json.tool` did not run ({reason}), so only the in-tree reader ran"
    );
    None
}

/// The JSON form selects the artifact and never the exit status.
///
/// This is what the help text of `--json` says on the four verbs that declare
/// no `--format`, and it is the half of that sentence a reader would not think
/// to check. A flag that quietly turned a voided gate into a passing one would
/// be the worst defect this change could ship.
#[test]
fn the_json_form_moves_no_exit_status() {
    let recorded = read_set();
    let recorded = recorded.to_str().expect("a path");
    let pairs: Vec<(&str, Vec<&str>)> = vec![
        ("route, offered", vec!["route", ANSWERED]),
        ("route, silent", vec!["route", UNANSWERED]),
        (
            "explain, a document",
            vec!["explain", "docs/spec/check-layer.md"],
        ),
        (
            "explain, nothing of that name",
            vec!["explain", "docs/spec/no-such-part.md"],
        ),
        ("gate, a read set", vec!["gate", "--read-set", recorded]),
        (
            "gate, no such file",
            vec!["gate", "--read-set", "no-such.readset"],
        ),
        ("conformance", vec!["conformance"]),
        ("conformance, a rung", vec!["conformance", "--level", "L1"]),
        (
            "conformance, no such rung",
            vec!["conformance", "--level", "L99"],
        ),
    ];
    // The flag goes after the verb, which is the command line `documents()`
    // and `refusals()` write, so the flagged half is their run and not a third
    // one (#2291). Each pair runs on a thread of its own, and the assertions
    // run in the order of the list.
    let ran_pairs: Vec<(&str, Ran, Ran)> = std::thread::scope(|scope| {
        let started: Vec<_> = pairs
            .iter()
            .map(|(name, base)| {
                let running = scope.spawn(move || {
                    let mut with_flag = base.clone();
                    with_flag.insert(1, "--json");
                    (ran(base), shared(&with_flag))
                });
                (*name, running)
            })
            .collect();
        started
            .into_iter()
            .map(|(name, running)| {
                let (plain, flagged) = running
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
                (name, plain, flagged)
            })
            .collect()
    });
    for (name, plain, flagged) in ran_pairs {
        assert_eq!(
            plain.code, flagged.code,
            "`{name}` exits alike with and without `--json`: {plain:?} against {flagged:?}"
        );
    }
}

/// No escape byte reaches a document, whatever an author wrote in a summary.
///
/// #321's colour clause asks for this to be asserted independently of any
/// terminal reading, and `engine/crates/cli/tests/width.rs` holds it in three
/// places for the surfaces that existed then. These four documents are new
/// writers, and a new writer is how that guarantee is lost.
#[test]
fn no_escape_byte_reaches_a_document_this_binary_writes() {
    for (name, run) in documents() {
        assert!(
            !run.out.contains(&0x1b),
            "`{name}` writes no escape byte on standard output"
        );
        assert!(
            !run.err.contains(&0x1b),
            "`{name}` writes no escape byte on standard error"
        );
    }
}

/// No control character that a document supplies reaches either stream of
/// `check --no-color`, in any of the four formats (#1970).
///
/// The file name holds a line feed that opens a GitHub Actions workflow command
/// and an escape sequence, and the identifier of a second document clears the
/// terminal. Before the fix, the text and Markdown reports printed both raw, the
/// line feed split a record, and the census then reported a finding as dropped
/// on standard error and exited 1. Unix only, because no Windows file name can
/// hold a line feed.
#[cfg(unix)]
#[test]
fn no_control_character_from_a_document_reaches_check_output() {
    let root = common::Root::shaped("json-hostile-names", |at| {
        let decisions = at.join("docs/decisions");
        let body = |id: &str| {
            format!(
                "---\nid: {id}\ntitle: A hostile name\nstatus: current\nstatus_since: 2026-08-01\n\
                 last_verified: 2026-08-01\nsummary: A document whose name or identifier holds a \
                 control character.\nprovenance:\n  warrant: accepted\n  agency: human\n  \
                 accepted_by: a.person\n  evidence_basis: unevidenced\n---\n\n# A hostile \
                 name\n\n## Context\n\nA name.\n\n## Decision\n\nA name.\n\n## Consequences\n\n\
                 A name.\n"
            )
        };
        std::fs::write(
            decisions.join("0003-x\n::error ::forged-name\u{1b}[31m.md"),
            body("HW-DR-0003"),
        )
        .expect("the hostile file name writes");
        std::fs::write(
            decisions.join("0004-y.md"),
            body("HW-DR-\u{1b}[2J\u{1b}[31m4"),
        )
        .expect("the hostile identifier writes");
        // A second claim of the hostile file's identifier, from a second
        // hostile file name that sorts after it, so the graph section of the
        // text report names one hostile path as the file at fault and the
        // other as the first claimant (#1970).
        std::fs::write(
            decisions.join("0005-z\n::error ::second-name\u{1b}[31m.md"),
            body("HW-DR-0003"),
        )
        .expect("the duplicate claim writes");
    });
    for format in ["text", "json", "markdown", "sarif"] {
        let run = root.run(&["check", "--no-color", "--format", format]);
        for (stream, text) in [("stdout", &run.out), ("stderr", &run.err)] {
            assert!(
                !text.contains('\u{1b}'),
                "`check --format {format}` writes an escape byte on {stream}: {run:?}"
            );
            let forged: Vec<&str> = text
                .lines()
                .filter(|line| line.trim_start().starts_with("::"))
                .collect();
            assert!(
                forged.is_empty(),
                "`check --format {format}` forges a line on {stream}: {forged:?}"
            );
        }
        assert!(
            !run.err.contains("dropped"),
            "`check --format {format}` drops a finding: {}",
            run.err
        );
        assert!(
            run.out.contains("forged-name"),
            "`check --format {format}` reports the hostile file: {}",
            run.out
        );
    }
}

/// Every document this binary writes names its own shape, and not the engine's.
///
/// A consumer outside this repository holds no clone, so a document that named
/// nothing could only be pinned by the version of the tool that wrote it — and
/// two engines that write one shape should not make a reader re-read it.
///
/// **This runs over every entry of `documents()`, which is what
/// [#343](https://github.com/headwater-ai/headwater/issues/343) closed.** The
/// case shipped with #321 naming four of those ten. It left out the four
/// emitters that predate that change — `check`, `sweep report`, `export` and
/// `capture` — because two of them did not meet it: `export` named its shape
/// under a different key, `export_version`, and `capture` named no shape at
/// all. It also left out the second entry of `route` and of `conformance`,
/// which met it all along. Both defects are closed: `export` and `capture` now
/// write `version` like the other eight entries do.
///
/// `export` writes `export_version` beside `version`, out of the one constant,
/// because dropping the earlier key is a member removed and a major bump under
/// the rule that constant's own doc comment states.
///
/// Thirteen entries, eleven command lines: `route` and `conformance` each write
/// two documents here.
#[test]
fn every_document_this_binary_writes_names_its_own_shape() {
    for (name, run) in documents() {
        let value = headwater_yaml::load(&run.text())
            .unwrap_or_else(|errors| panic!("`{name}` does not parse: {errors:?}"))
            .value;
        let version = member(&value, "version")
            .unwrap_or_else(|| panic!("`{name}` names its own shape in a `version` member"));
        assert_ne!(
            version,
            headwater_resolve::release::ENGINE,
            "`{name}` names its shape and not the engine that wrote it"
        );
    }
}

/// A command line that two cases ask for runs once in a process (#2291).
///
/// Three cases read `documents()`, and each of its thirteen rows is a whole run
/// of the debug binary over this repository: two of them are `conformance`, at
/// about 46 s each on Linux. Before #2291 each case started all thirteen again.
/// The count is of rows started, by whichever thread started them, so a case
/// that reads the rows in parallel with this one cannot move it past one set.
#[test]
fn a_command_line_two_cases_ask_for_runs_once_in_a_process() {
    use std::sync::atomic::Ordering;
    let first = documents().len();
    let second = documents().len();
    assert_eq!(first, second, "one list of rows");
    let started = TEST_DOCUMENT_ROWS_STARTED.load(Ordering::SeqCst);
    assert_eq!(
        started, first,
        "the {first} rows of `documents()` were started once in this process, not {started} times \
         over"
    );

    // And a line asked for twice through [`shared`] starts the binary once,
    // and both asks read that one run.
    let one = shared(SHARING_PROBE);
    let two = shared(SHARING_PROBE);
    assert_eq!(
        TEST_PROBE_STARTS.load(Ordering::SeqCst),
        1,
        "a line asked for twice is run once"
    );
    assert_eq!(
        (one.code, &one.out, &one.err),
        (two.code, &two.out, &two.err),
        "both asks read the one run"
    );
}

/// A route with nothing to offer writes an empty pointer set, not no member.
///
/// This is the member `.claude/hooks/intent.sh` decides on, and the case it
/// decides wrong if the emitter ever starts omitting empty collections.
#[test]
fn a_silent_route_writes_an_empty_pointer_set_and_says_why() {
    let silent = ran(&["route", "--json", UNANSWERED]);
    assert_eq!(silent.code, Some(0), "a silence is a result: {silent:?}");
    let artifact = silent.text();
    assert!(
        artifact.contains("\"pointers\": []"),
        "the pointer set is there and it is empty:\n{artifact}"
    );
    assert!(
        artifact.contains("\"reason\":"),
        "and the silence says which of the four it is:\n{artifact}"
    );

    let offered = ran(&["route", "--json", ANSWERED]);
    assert_eq!(offered.code, Some(0), "{offered:?}");
    assert!(
        !offered.text().contains("\"pointers\": []"),
        "a task this corpus answers offers pointers, so the case above is not vacuous"
    );
}

/// The `text` a route carries is the report the same run would have printed.
///
/// `.claude/hooks/intent.sh` hands that member to an agent, so a member that
/// drifted from the rendering would put an agent and a terminal in front of
/// two different accounts of one corpus. Byte for byte, out of two runs.
#[test]
fn the_text_a_route_carries_is_the_report_the_same_run_would_print() {
    for task in [ANSWERED, UNANSWERED] {
        let printed = ran(&["route", task]);
        let document = ran(&["route", "--json", task]);
        let value = headwater_yaml::load(&document.text())
            .expect("the route document parses")
            .value;
        let carried = member(&value, "text").expect("the route document carries `text`");
        assert_eq!(
            carried,
            printed.text(),
            "the `text` member is the report, byte for byte"
        );
    }
}

/// One scalar member of a mapping, as a string.
fn member(value: &headwater_yaml::Value, key: &str) -> Option<String> {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .and_then(|spanned| spanned.value.as_scalar())
        .map(headwater_yaml::core_schema::as_str)
        .map(str::to_string)
}

/// One `related` element of an `explain --json` document.
struct Related {
    direction: String,
    relation: String,
    target: String,
    targets: Option<Vec<String>>,
}

/// Every `related` element of one `explain --json` document.
fn related(text: &str) -> Vec<Related> {
    let value = headwater_yaml::load(text)
        .unwrap_or_else(|errors| panic!("the explain document parses: {errors:?}\n{text}"))
        .value;
    let elements = value
        .as_map()
        .and_then(|map| map.get("related"))
        .and_then(|spanned| spanned.value.as_seq())
        .expect("the explain document carries a `related` sequence");
    elements
        .iter()
        .map(|element| Related {
            direction: match member(&element.value, "inbound").as_deref() {
                Some("true") => "inbound".to_string(),
                Some("false") => "outbound".to_string(),
                other => panic!("`inbound` is a boolean, not {other:?}"),
            },
            relation: member(&element.value, "relation").expect("a `relation`"),
            target: member(&element.value, "target").expect("a `target` string"),
            targets: element
                .value
                .as_map()
                .and_then(|map| map.get("targets"))
                .and_then(|spanned| spanned.value.as_seq())
                .map(|members| {
                    members
                        .iter()
                        .map(|member| {
                            member
                                .value
                                .as_scalar()
                                .map(headwater_yaml::core_schema::as_str)
                                .expect("a member of `targets` is a string")
                                .to_string()
                        })
                        .collect()
                }),
        })
        .collect()
}

/// `targets` is on every element, and `target` is its members joined by `, `.
fn assert_targets_join_to_target(related: &[Related]) {
    for element in related {
        let targets = element.targets.as_ref().unwrap_or_else(|| {
            panic!(
                "the {} `{}` element onto `{}` carries `targets`",
                element.direction, element.relation, element.target
            )
        });
        assert!(
            !targets.is_empty(),
            "`targets` is never empty: {}",
            element.target
        );
        assert_eq!(
            targets.join(", "),
            element.target,
            "`target` is `targets` joined by `, ` for a reader"
        );
    }
}

/// A list anchor is an array of its targets, not one comma-joined string.
///
/// [#1092](https://github.com/headwater-ai/headwater/issues/1092). The contract
/// is `docs/interfaces/headwater-explain.md`, which declares a two-member list
/// itself, so the live repository holds the case. `target` stays the display
/// string, because `.claude/hooks/lib.sh` reads it through
/// `headwater json field related <i> target`.
#[test]
fn explain_writes_a_list_anchor_as_an_array_of_its_targets() {
    let run = ran(&["explain", "--json", "docs/interfaces/headwater-explain.md"]);
    assert_eq!(run.code, Some(0), "{run:?}");
    let related = related(&run.text());
    let list = related
        .iter()
        .find(|element| {
            element.direction == "outbound"
                && element.relation == "governs"
                && element.target.contains(", ")
        })
        .expect("the contract governs a two-member list, so the case is not vacuous");
    assert_eq!(
        list.targets.as_deref(),
        Some(
            &[
                "engine/crates/cli/src/lib.rs".to_string(),
                "engine/crates/cli/src/main.rs".to_string(),
            ][..]
        ),
        "the list anchor is written as its two targets"
    );
    assert_targets_join_to_target(&related);
}

/// A member that holds a comma stays one member of `targets`, in the order
/// the author wrote it.
///
/// The join in `target` cannot tell `[src/c.rs, "src/a, b.rs", "src/a,b.rs"]`
/// from four or five members, and `targets` can. One member holds `, `, the
/// join's own separator, so an implementation that splits `target` or
/// `raw_target` again goes red here. The list is written out of sorted order,
/// so one that sorts an unbound list goes red too. The scratch corpus holds no
/// source tree, so the anchor binds nothing, and the list comes from the edge
/// as written rather than from the resolver's patterns. That is the case a
/// stale path puts in front of an adopter.
#[test]
fn a_member_that_holds_a_comma_stays_one_member_of_targets() {
    let at = scratch().join("comma-member");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-comma.md"),
        "---\nid: HW-IFACE-headwater-comma\nstatus: current\nstatus_since: 2026-09-26\nsummary: \"A list anchor whose members hold a comma.\"\nlast_verified: 2026-09-26\ntitle: \"headwater comma\"\nrelations:\n  governs:\n    - [src/c.rs, \"src/a, b.rs\", \"src/a,b.rs\"]\n---\n\n# headwater comma\n\n## Synopsis\n\n    headwater comma\n",
    )
    .expect("the document is written");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "docs/interfaces/headwater-comma.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let related = related(&text);
    let list = related
        .iter()
        .find(|element| element.direction == "outbound" && element.relation == "governs")
        .expect("the document governs its list");
    assert_eq!(
        list.target, "src/c.rs, src/a, b.rs, src/a,b.rs",
        "the display string is the join"
    );
    assert_eq!(
        list.targets.as_deref(),
        Some(
            &[
                "src/c.rs".to_string(),
                "src/a, b.rs".to_string(),
                "src/a,b.rs".to_string(),
            ][..]
        ),
        "three members as written, in the written order"
    );
    assert_targets_join_to_target(&related);
}

/// A null relation value declares no edge, in `explain --json` and in `check`.
///
/// [#1902](https://github.com/headwater-ai/headwater/issues/1902). The loader
/// reads `key:` as the plain scalar `~`, and the edge reader took that text as a
/// target, so `explain` printed an edge to `~` and `check` reported it as
/// unresolved. The contract in `docs/subsystems/graph-build.md` now says a null
/// value is the same as `[]`. Each case also governs a path, so an `explain`
/// that printed no `related` at all could not pass. The relation is
/// `traces_to`, which the interface kind permits.
#[test]
fn a_null_relation_value_declares_no_edge() {
    let cases = [
        ("bare", "  traces_to:\n"),
        ("tilde", "  traces_to: ~\n"),
        ("word", "  traces_to: null\n"),
        ("title-word", "  traces_to: Null\n"),
        ("upper-word", "  traces_to: NULL\n"),
        ("item", "  traces_to:\n    - ~\n"),
        ("upper-item", "  traces_to:\n    - NULL\n"),
    ];
    for (label, null_relation) in cases {
        let at = scratch().join(format!("null-relation-{label}"));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
        std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
        std::fs::create_dir_all(at.join("src")).expect("the source directory is there");
        std::fs::write(at.join("src/a.rs"), "fn main() {}\n")
            .expect("the governed file is written");
        for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
            std::fs::copy(
                repository().join(".headwater").join(name),
                at.join(".headwater").join(name),
            )
            .expect("the declaration copies");
        }
        std::fs::write(
            at.join("docs/interfaces/headwater-null.md"),
            format!("---\nid: HW-IFACE-headwater-null\nstatus: current\nstatus_since: 2026-10-30\nsummary: \"A document with a null relation value.\"\nlast_verified: 2026-10-30\ntitle: \"headwater null\"\nrelations:\n  governs: [src/a.rs]\n{null_relation}---\n\n# headwater null\n\n## Synopsis\n\n    headwater null\n"),
        )
        .expect("the document is written");

        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args([
                "explain",
                "--json",
                "docs/interfaces/headwater-null.md",
                "--root",
            ])
            .arg(&at)
            .output()
            .expect("the binary runs");
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{label}: {text}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let related = related(&text);
        assert!(
            related
                .iter()
                .any(|element| element.direction == "outbound" && element.relation == "governs"),
            "{label}: the governs edge is still there\n{text}"
        );
        for element in &related {
            let members = element.targets.clone().unwrap_or_default();
            assert!(
                element.relation != "traces_to"
                    && element.target != "~"
                    && !element.target.is_empty()
                    && !members.iter().any(|m| m == "~" || m.is_empty()),
                "{label}: a null value prints no edge, and this one did: {} -> {:?}\n{text}",
                element.relation,
                element.target
            );
        }

        let check = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["check", "--root"])
            .arg(&at)
            .output()
            .expect("the binary runs");
        let findings = String::from_utf8_lossy(&check.stdout).into_owned();
        assert!(
            !findings
                .lines()
                .any(|line| line.contains("traces_to") || line.contains("-> ~")),
            "{label}: check reports a null value the way it reports `[]`, which is no finding\n{findings}"
        );
    }
}

/// The two edges of the null rule: quoted text stays a target, and an unknown
/// relation name is still reported when its value is null.
///
/// [#1902](https://github.com/headwater-ai/headwater/issues/1902). Only a plain
/// scalar is null, so `traces_to: "~"` is an author who wrote `~` and the edge
/// stays, unresolved. The null test runs after the relation name is looked up,
/// so `no_such_relation:` with no value is still an unknown relation.
#[test]
fn a_quoted_tilde_stays_a_target_and_an_unknown_null_relation_is_reported() {
    let at = scratch().join("null-relation-boundaries");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-quoted.md"),
        "---\nid: HW-IFACE-headwater-quoted\nstatus: current\nstatus_since: 2026-10-30\nsummary: \"A document whose relation value is a quoted tilde.\"\nlast_verified: 2026-10-30\ntitle: \"headwater quoted\"\nrelations:\n  traces_to: \"~\"\n  no_such_relation:\n---\n\n# headwater quoted\n\n## Synopsis\n\n    headwater quoted\n",
    )
    .expect("the document is written");

    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "docs/interfaces/headwater-quoted.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(
        related(&text)
            .iter()
            .any(|element| element.direction == "outbound"
                && element.relation == "traces_to"
                && element.target == "~"),
        "a quoted `~` is text the author wrote, so the edge stays\n{text}"
    );

    let check = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--root"])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let findings = String::from_utf8_lossy(&check.stdout).into_owned();
    assert!(
        findings
            .lines()
            .any(|line| line.contains("edge: `traces_to` -> ~ resolves to nothing")),
        "the quoted `~` is still reported as resolving to nothing\n{findings}"
    );
    assert!(
        findings
            .lines()
            .any(|line| line.contains("no_such_relation")),
        "an unknown relation name with a null value is still reported\n{findings}"
    );
}

/// A null item skips itself, and the items after it still declare their edges.
///
/// [#1902](https://github.com/headwater-ai/headwater/issues/1902). The null
/// item comes first in the list, so a reader that stopped at it, rather than
/// stepping past it, would drop the real edge after it without a word.
#[test]
fn a_null_item_before_a_real_target_keeps_the_real_edge() {
    let at = scratch().join("null-relation-then-real");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-real.md"),
        "---\nid: HW-IFACE-headwater-real\nstatus: current\nstatus_since: 2026-10-30\nsummary: \"The real target of the list.\"\nlast_verified: 2026-10-30\ntitle: \"headwater real\"\n---\n\n# headwater real\n\n## Synopsis\n\n    headwater real\n",
    )
    .expect("the target document is written");
    std::fs::write(
        at.join("docs/interfaces/headwater-mixed.md"),
        "---\nid: HW-IFACE-headwater-mixed\nstatus: current\nstatus_since: 2026-10-30\nsummary: \"A document whose relation list holds a null item before a real one.\"\nlast_verified: 2026-10-30\ntitle: \"headwater mixed\"\nrelations:\n  traces_to:\n    - ~\n    - HW-IFACE-headwater-real\n---\n\n# headwater mixed\n\n## Synopsis\n\n    headwater mixed\n",
    )
    .expect("the document is written");

    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "docs/interfaces/headwater-mixed.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(output.status.code(), Some(0), "{text}");
    let related = related(&text);
    assert!(
        related.iter().any(|element| element.direction == "outbound"
            && element.relation == "traces_to"
            && (element.target == "HW-IFACE-headwater-real"
                || element
                    .targets
                    .clone()
                    .unwrap_or_default()
                    .iter()
                    .any(|m| m == "HW-IFACE-headwater-real"))),
        "the real item after the null one still declares its edge\n{text}"
    );
    for element in &related {
        let members = element.targets.clone().unwrap_or_default();
        assert!(
            element.target != "~" && !members.iter().any(|m| m == "~"),
            "the null item prints no edge, and this one did: {} -> {:?}\n{text}",
            element.relation,
            element.target
        );
    }

    let check = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--root"])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let findings = String::from_utf8_lossy(&check.stdout).into_owned();
    assert!(
        !findings.lines().any(|line| line.contains("-> ~")),
        "check reports no edge to `~` for the null item\n{findings}"
    );
}

/// A null `to:` in a mapping entry names no target, and a quoted `"~"` still does.
///
/// [#1912](https://github.com/headwater-ai/headwater/issues/1912). #1902 made a
/// null relation value declare no edge and left the mapping form, so `- to: ~`
/// bound the text `~` and `check` reported an unresolved `~`. A blank `to:` is
/// an entry with no target, so `explain` prints no edge for it and `check`
/// reports the missing target. The quoted case is the boundary: the author
/// wrote `~`, so the edge stays and resolves to nothing.
#[test]
fn a_null_to_in_a_mapping_entry_names_no_target() {
    let cases = [
        ("bare", "    - to:\n", false),
        ("tilde", "    - to: ~\n", false),
        ("word", "    - to: null\n", false),
        ("quoted", "    - to: \"~\"\n", true),
    ];
    for (label, entry, stays) in cases {
        let at = scratch().join(format!("null-to-{label}"));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
        std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
        std::fs::create_dir_all(at.join("src")).expect("the source directory is there");
        std::fs::write(at.join("src/a.rs"), "fn main() {}\n")
            .expect("the governed file is written");
        for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
            std::fs::copy(
                repository().join(".headwater").join(name),
                at.join(".headwater").join(name),
            )
            .expect("the declaration copies");
        }
        std::fs::write(
            at.join("docs/interfaces/headwater-null-to.md"),
            format!("---\nid: HW-IFACE-headwater-null-to\nstatus: current\nstatus_since: 2026-11-22\nsummary: \"A document with a null `to` in a relation entry.\"\nlast_verified: 2026-11-22\ntitle: \"headwater null to\"\nrelations:\n  governs: [src/a.rs]\n  traces_to:\n{entry}---\n\n# headwater null to\n\n## Synopsis\n\n    headwater null to\n"),
        )
        .expect("the document is written");

        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args([
                "explain",
                "--json",
                "docs/interfaces/headwater-null-to.md",
                "--root",
            ])
            .arg(&at)
            .output()
            .expect("the binary runs");
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{label}: {text}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let related = related(&text);
        assert!(
            related
                .iter()
                .any(|element| element.direction == "outbound" && element.relation == "governs"),
            "{label}: the governs edge is still there\n{text}"
        );
        let tilde_edge = related.iter().any(|element| {
            element.direction == "outbound"
                && element.relation == "traces_to"
                && element.target == "~"
        });
        assert_eq!(
            tilde_edge, stays,
            "{label}: a null `to` prints no edge, and a quoted `~` prints one\n{text}"
        );
        if !stays {
            assert!(
                !related
                    .iter()
                    .any(|element| element.relation == "traces_to"),
                "{label}: a null `to` prints no `traces_to` edge at all\n{text}"
            );
        }

        let check = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["check", "--root"])
            .arg(&at)
            .output()
            .expect("the binary runs");
        let findings = String::from_utf8_lossy(&check.stdout).into_owned();
        let missing = findings
            .lines()
            .any(|line| line.contains("an entry of `traces_to` declares no `to`"));
        let unresolved = findings
            .lines()
            .any(|line| line.contains("edge: `traces_to` -> ~ resolves to nothing"));
        assert_eq!(
            (missing, unresolved),
            (!stays, stays),
            "{label}: a null `to` is a missing target, and a quoted `~` is an unresolved one\n{findings}"
        );
    }
}

/// Each member of `reach` carries the entries its one pattern matched.
///
/// [#1093](https://github.com/headwater-ai/headwater/issues/1093). The edit-time
/// advisory names the files a glob reaches, and it reads them here rather than
/// matching the glob itself, because HW-DR-0074 gives a path one matcher. The
/// scratch corpus holds a glob over three files and one literal, so a member
/// that writes only its count goes red, and so does one whose literal is not
/// its own single entry.
#[test]
fn explain_writes_the_paths_each_pattern_of_an_anchor_matched() {
    let at = scratch().join("reach-paths");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    std::fs::create_dir_all(at.join("src/glob")).expect("the source tree is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    // Written out of sorted order, so a member that does not sort goes red.
    for name in [
        "src/glob/c.rs",
        "src/glob/a.rs",
        "src/glob/b.rs",
        "src/lone.rs",
    ] {
        std::fs::write(at.join(name), "").expect("the source file is written");
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-reach.md"),
        "---\nid: HW-IFACE-headwater-reach\nstatus: current\nstatus_since: 2026-09-27\nsummary: \"An anchor that holds a glob and a literal.\"\nlast_verified: 2026-09-27\ntitle: \"headwater reach\"\nrelations:\n  governs:\n    - [\"src/glob/**\", src/lone.rs]\n---\n\n# headwater reach\n\n## Synopsis\n\n    headwater reach\n",
    )
    .expect("the document is written");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "docs/interfaces/headwater-reach.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("the explain document parses: {errors:?}\n{text}"))
        .value;
    let edge = value
        .as_map()
        .and_then(|map| map.get("related"))
        .and_then(|spanned| spanned.value.as_seq())
        .and_then(|elements| {
            elements.iter().find(|element| {
                member(&element.value, "relation").as_deref() == Some("governs")
                    && member(&element.value, "inbound").as_deref() == Some("false")
            })
        })
        .expect("the document governs its anchor");
    let members = edge
        .value
        .as_map()
        .and_then(|map| map.get("reach"))
        .and_then(|spanned| spanned.value.as_map())
        .and_then(|reach| reach.get("members"))
        .and_then(|spanned| spanned.value.as_seq())
        .unwrap_or_else(|| panic!("the edge carries `reach.members`\n{text}"));
    let read: Vec<(String, usize, Vec<String>)> = members
        .iter()
        .map(|element| {
            let pattern = member(&element.value, "pattern").expect("a `pattern`");
            let matched: usize = member(&element.value, "matched")
                .expect("a `matched` count")
                .parse()
                .expect("`matched` is a number");
            let paths = element
                .value
                .as_map()
                .and_then(|map| map.get("paths"))
                .and_then(|spanned| spanned.value.as_seq())
                .unwrap_or_else(|| panic!("the member `{pattern}` carries `paths`\n{text}"))
                .iter()
                .map(|path| {
                    path.value
                        .as_scalar()
                        .map(headwater_yaml::core_schema::as_str)
                        .expect("a member of `paths` is a string")
                        .to_string()
                })
                .collect();
            (pattern, matched, paths)
        })
        .collect();
    for (pattern, matched, paths) in &read {
        assert_eq!(
            paths.len(),
            *matched,
            "`paths` holds the entries `matched` counts for `{pattern}`"
        );
    }
    let glob = read
        .iter()
        .find(|(pattern, ..)| pattern == "src/glob/**")
        .expect("the glob is a member");
    assert_eq!(
        glob.2,
        ["src/glob/a.rs", "src/glob/b.rs", "src/glob/c.rs"],
        "the glob's paths are the three files, sorted"
    );
    let lone = read
        .iter()
        .find(|(pattern, ..)| pattern == "src/lone.rs")
        .expect("the literal is a member");
    assert_eq!(lone.2, ["src/lone.rs"], "a literal names one entry, itself");
}

/// `paths` is unbounded: a glob over 5,000 files writes all 5,000 of them.
///
/// [#1260](https://github.com/headwater-ai/headwater/issues/1260). The
/// interface page states that `matched` is the length of `paths` and that no
/// bound applies, with the size measured by `tools/measure/large-governs.sh`.
/// A silent truncation, or a count that stops agreeing with the list, goes red
/// here at the scale the issue names, where the case above holds three files.
#[test]
fn explain_json_over_a_glob_of_5000_files_states_every_count() {
    const FILES: usize = 5000;
    let at = scratch().join("reach-large");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    std::fs::create_dir_all(at.join("src/big")).expect("the source tree is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    for index in 0..FILES {
        std::fs::write(at.join(format!("src/big/f{index:05}.rs")), "")
            .expect("the source file is written");
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-large.md"),
        "---\nid: HW-IFACE-headwater-large\nstatus: current\nstatus_since: 2026-09-29\nsummary: \"An anchor that holds one glob over five thousand files.\"\nlast_verified: 2026-09-29\ntitle: \"headwater large\"\nrelations:\n  governs:\n    - \"src/big/**\"\n---\n\n# headwater large\n\n## Synopsis\n\n    headwater large\n",
    )
    .expect("the document is written");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "docs/interfaces/headwater-large.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("the explain document parses: {errors:?}"))
        .value;
    let governed: usize = member(&value, "governed_entries")
        .expect("the document writes `governed_entries`")
        .parse()
        .expect("`governed_entries` is a number");
    assert_eq!(governed, FILES, "`governed_entries` counts every file");
    let reach = value
        .as_map()
        .and_then(|map| map.get("related"))
        .and_then(|spanned| spanned.value.as_seq())
        .and_then(|elements| {
            elements.iter().find(|element| {
                member(&element.value, "relation").as_deref() == Some("governs")
                    && member(&element.value, "inbound").as_deref() == Some("false")
            })
        })
        .and_then(|edge| edge.value.as_map())
        .and_then(|map| map.get("reach"))
        .map(|spanned| &spanned.value)
        .expect("the governs edge carries `reach`");
    let total: usize = member(reach, "total")
        .expect("`reach.total`")
        .parse()
        .expect("`total` is a number");
    assert_eq!(total, FILES, "`reach.total` counts every file");
    let members = reach
        .as_map()
        .and_then(|map| map.get("members"))
        .and_then(|spanned| spanned.value.as_seq())
        .expect("`reach.members`");
    assert_eq!(members.len(), 1, "one pattern, one member");
    let only = &members[0].value;
    let matched: usize = member(only, "matched")
        .expect("`matched`")
        .parse()
        .expect("`matched` is a number");
    assert_eq!(matched, FILES, "`matched` counts every file");
    let paths = only
        .as_map()
        .and_then(|map| map.get("paths"))
        .and_then(|spanned| spanned.value.as_seq())
        .expect("the member carries `paths`");
    assert_eq!(
        paths.len(),
        FILES,
        "`paths` is unbounded, so it lists every file `matched` counts"
    );
    let last = paths
        .last()
        .and_then(|path| path.value.as_scalar())
        .map(headwater_yaml::core_schema::as_str);
    assert_eq!(
        last,
        Some("src/big/f04999.rs"),
        "the last entry is the last file, sorted"
    );
}

/// `--paths-at-most` bounds `paths` and leaves every count whole.
///
/// [#1346](https://github.com/headwater-ai/headwater/issues/1346). The edit hook
/// reads the explain document once for each count it needs, and each read
/// parses the whole document again. Over a glob of 50,000 files that cost the
/// hook 375 ms against a 200 ms budget. The option cuts `paths` to its first
/// `n` entries in sorted order, and `matched`, `reach.total` and
/// `governed_entries` still count every file. The size assertion is what holds
/// the hook's cost: the bounded document must not grow with the file count.
#[test]
fn explain_json_with_paths_at_most_lists_the_first_n_and_counts_every_file() {
    const FILES: usize = 5000;
    const BOUND: usize = 20;
    let at = scratch().join("reach-large-bounded");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    std::fs::create_dir_all(at.join("src/big")).expect("the source tree is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    for index in 0..FILES {
        std::fs::write(at.join(format!("src/big/f{index:05}.rs")), "")
            .expect("the source file is written");
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-large.md"),
        "---\nid: HW-IFACE-headwater-large\nstatus: current\nstatus_since: 2026-09-29\nsummary: \"An anchor that holds one glob over five thousand files.\"\nlast_verified: 2026-09-29\ntitle: \"headwater large\"\nrelations:\n  governs:\n    - \"src/big/**\"\n---\n\n# headwater large\n\n## Synopsis\n\n    headwater large\n",
    )
    .expect("the document is written");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "--paths-at-most",
            &BOUND.to_string(),
            "docs/interfaces/headwater-large.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        text.len() < 8 * 1024,
        "the bounded document stays small whatever the file count, and it is {} bytes",
        text.len()
    );
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("the explain document parses: {errors:?}"))
        .value;
    let governed: usize = member(&value, "governed_entries")
        .expect("the document writes `governed_entries`")
        .parse()
        .expect("`governed_entries` is a number");
    assert_eq!(governed, FILES, "`governed_entries` counts every file");
    let reach = value
        .as_map()
        .and_then(|map| map.get("related"))
        .and_then(|spanned| spanned.value.as_seq())
        .and_then(|elements| {
            elements.iter().find(|element| {
                member(&element.value, "relation").as_deref() == Some("governs")
                    && member(&element.value, "inbound").as_deref() == Some("false")
            })
        })
        .and_then(|edge| edge.value.as_map())
        .and_then(|map| map.get("reach"))
        .map(|spanned| &spanned.value)
        .expect("the governs edge carries `reach`");
    let total: usize = member(reach, "total")
        .expect("`reach.total`")
        .parse()
        .expect("`total` is a number");
    assert_eq!(total, FILES, "`reach.total` counts every file");
    let members = reach
        .as_map()
        .and_then(|map| map.get("members"))
        .and_then(|spanned| spanned.value.as_seq())
        .expect("`reach.members`");
    assert_eq!(members.len(), 1, "one pattern, one member");
    let only = &members[0].value;
    let matched: usize = member(only, "matched")
        .expect("`matched`")
        .parse()
        .expect("`matched` is a number");
    assert_eq!(
        matched, FILES,
        "`matched` counts every file, not the listed ones"
    );
    let paths: Vec<&str> = only
        .as_map()
        .and_then(|map| map.get("paths"))
        .and_then(|spanned| spanned.value.as_seq())
        .expect("the member carries `paths`")
        .iter()
        .filter_map(|path| path.value.as_scalar())
        .map(headwater_yaml::core_schema::as_str)
        .collect();
    let first: Vec<String> = (0..BOUND)
        .map(|index| format!("src/big/f{index:05}.rs"))
        .collect();
    assert_eq!(
        paths, first,
        "`paths` holds the first `n` files in sorted order and no more"
    );
}

/// `--paths-at-most` refuses zero, and a list shorter than the bound is whole.
///
/// [#1346](https://github.com/headwater-ai/headwater/issues/1346). A bound of
/// zero would write a `paths` that says nothing while `matched` says there is
/// something, so the option takes the same whole number above zero that a
/// pointer budget does.
#[test]
fn explain_json_paths_at_most_refuses_zero() {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "--paths-at-most",
            "0",
            "HW-DR-0074",
            "--root",
        ])
        .arg(repository())
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(1),
        "the grammar refuses the value"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("a whole number above zero"),
        "the refusal names what the option takes: {stderr}"
    );
}

/// `--paths-at-most` without `--json` is refused, because the text report
/// lists no path for it to bound.
///
/// [#1346](https://github.com/headwater-ai/headwater/issues/1346). The
/// interface page states the refusal, and an option that did nothing would
/// let a caller believe it had bounded something.
#[test]
fn explain_paths_at_most_without_json_is_refused() {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["explain", "--paths-at-most", "20", "HW-DR-0074", "--root"])
        .arg(repository())
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(1),
        "the grammar refuses the option"
    );
    assert!(output.stdout.is_empty(), "nothing is explained");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--json"),
        "the refusal names the option it requires: {stderr}"
    );
}

/// `--paths-at-most` bounds every `paths` list, on every edge and every
/// member, not only the first.
///
/// [#1346](https://github.com/headwater-ai/headwater/issues/1346). The case
/// above holds one edge with one member, so a bound applied to the first edge
/// alone passed it. Here one document governs two globs as two edges and a
/// list anchor of two more globs as a third, each over more files than the
/// bound. Every member must list exactly the bound and count every file.
#[test]
fn explain_json_with_paths_at_most_bounds_every_edge_and_every_member() {
    const PER_DIRECTORY: usize = 30;
    const BOUND: usize = 4;
    let at = scratch().join("reach-many-bounded");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    for directory in ["a", "b", "c", "d"] {
        std::fs::create_dir_all(at.join(format!("src/{directory}")))
            .expect("the source directory is there");
        for index in 0..PER_DIRECTORY {
            std::fs::write(at.join(format!("src/{directory}/f{index:02}.rs")), "")
                .expect("the source file is written");
        }
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-many.md"),
        "---\nid: HW-IFACE-headwater-many\nstatus: current\nstatus_since: 2026-09-30\nsummary: \"Three anchors that hold four globs between them.\"\nlast_verified: 2026-09-30\ntitle: \"headwater many\"\nrelations:\n  governs:\n    - \"src/a/**\"\n    - \"src/b/**\"\n    - - \"src/c/**\"\n      - \"src/d/**\"\n---\n\n# headwater many\n\n## Synopsis\n\n    headwater many\n",
    )
    .expect("the document is written");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "--paths-at-most",
            &BOUND.to_string(),
            "docs/interfaces/headwater-many.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("the explain document parses: {errors:?}"))
        .value;
    let edges: Vec<&headwater_yaml::Value> = value
        .as_map()
        .and_then(|map| map.get("related"))
        .and_then(|spanned| spanned.value.as_seq())
        .expect("the document writes `related`")
        .iter()
        .map(|element| &element.value)
        .filter(|element| {
            member(element, "relation").as_deref() == Some("governs")
                && member(element, "inbound").as_deref() == Some("false")
        })
        .collect();
    assert_eq!(
        edges.len(),
        3,
        "three governs edges: two globs and one list anchor"
    );
    let mut members = 0;
    for edge in edges {
        let reach = edge
            .as_map()
            .and_then(|map| map.get("reach"))
            .map(|spanned| &spanned.value)
            .expect("each governs edge carries `reach`");
        for element in reach
            .as_map()
            .and_then(|map| map.get("members"))
            .and_then(|spanned| spanned.value.as_seq())
            .expect("`reach.members`")
        {
            members += 1;
            let pattern = member(&element.value, "pattern").expect("`pattern`");
            let matched: usize = member(&element.value, "matched")
                .expect("`matched`")
                .parse()
                .expect("`matched` is a number");
            assert_eq!(
                matched, PER_DIRECTORY,
                "`matched` of {pattern} counts every file"
            );
            let listed = element
                .value
                .as_map()
                .and_then(|map| map.get("paths"))
                .and_then(|spanned| spanned.value.as_seq())
                .expect("the member carries `paths`")
                .len();
            assert_eq!(
                listed, BOUND,
                "`paths` of {pattern} holds the bound and no more"
            );
        }
    }
    assert_eq!(members, 4, "four patterns, one member each");
    let governed: usize = member(&value, "governed_entries")
        .expect("the document writes `governed_entries`")
        .parse()
        .expect("`governed_entries` is a number");
    assert_eq!(
        governed,
        4 * PER_DIRECTORY,
        "`governed_entries` counts every file"
    );
}

/// `governed_entries` counts an entry that two `governs` edges reach once.
///
/// [#1093](https://github.com/headwater-ai/headwater/issues/1093). HW-DR-0037
/// governs eight site pages as literal edges and `site/**` as a ninth, so a sum
/// of `matched` over its edges states 20 where the tree holds 12. Here a glob
/// over three files and a second edge onto one of them reach 3 entries, and a
/// sum would say 4. An inbound edge and a `traces_to` edge onto a file outside
/// the glob count for nothing, because neither is the document governing it.
#[test]
fn governed_entries_counts_an_entry_two_edges_reach_once() {
    let at = scratch().join("governed-entries");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is there");
    std::fs::create_dir_all(at.join("src/glob")).expect("the source tree is there");
    for name in ["taxonomy.lock", "taxonomy.yml", "overlay.yml"] {
        std::fs::copy(
            repository().join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    for name in [
        "src/glob/a.rs",
        "src/glob/b.rs",
        "src/glob/c.rs",
        "src/traced.rs",
    ] {
        std::fs::write(at.join(name), "").expect("the source file is written");
    }
    std::fs::write(
        at.join("docs/interfaces/headwater-overlap.md"),
        "---\nid: HW-IFACE-headwater-overlap\nstatus: current\nstatus_since: 2026-09-27\nsummary: \"Two edges that reach one entry.\"\nlast_verified: 2026-09-27\ntitle: \"headwater overlap\"\nrelations:\n  governs:\n    - \"src/glob/**\"\n    - src/glob/a.rs\n  traces_to:\n    - src/traced.rs\n---\n\n# headwater overlap\n\n## Synopsis\n\n    headwater overlap\n",
    )
    .expect("the document is written");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "explain",
            "--json",
            "docs/interfaces/headwater-overlap.md",
            "--root",
        ])
        .arg(&at)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("the explain document parses: {errors:?}\n{text}"))
        .value;
    assert_eq!(
        member(&value, "governed_entries").as_deref(),
        Some("3"),
        "three distinct entries, the file both edges reach counted once\n{text}"
    );
    let governs = related(&text)
        .into_iter()
        .filter(|element| element.direction == "outbound" && element.relation == "governs")
        .count();
    assert_eq!(
        governs, 2,
        "the case holds two governs edges, so it is not vacuous"
    );
}
