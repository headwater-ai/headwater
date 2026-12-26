// SPDX-License-Identifier: Apache-2.0
//! What the binary decides, at the grain where nothing else can see it.
//!
//! # The defect this file exists for
//!
//! Every crate below this one is tested against inputs its own tests build. The
//! wiring is where a caller decides *which* library value to read, and a test
//! that constructs the value cannot catch a caller that reads the one beside
//! it. Three defects of exactly that shape have been found in `main.rs`, all
//! three by hand and none by the suite:
//!
//! 1. `Session::runs()` took `Plan::over(..).selected` and dropped the refusal
//!    beside it, so a corpus whose plan stopped partway still published a rate
//!    over a denominator no document declares (#172).
//! 2. `probe grade` tested `plan.selected.is_empty()` where the rule is
//!    `Refusal::stops_a_grade`, so every late refusal graded against the probes
//!    a planner read before it gave up (#173).
//! 3. `check --change` reads a manifest, binds it, and scopes a context to it.
//!    A flag that reached nothing would produce the report of a run with no
//!    flag, which is the correct output for a full-corpus run (#177).
//!
//! The fix for each one is held at the library grain and two of them are held
//! by a type: `Plan::gradable` is the one route to a gradable selection, and
//! `Change` is the only value `Context::over` takes. Neither says anything
//! about a caller that stops asking. The one measurement that made #174 an
//! issue rather than an observation is that reverting the `probe grade` guard
//! left the whole suite green, and each test below was watched failing against
//! the pre-fix form of the decision it names.
//!
//! # Why this drives the binary rather than a function
//!
//! A test of an extracted wiring function proves the function and not the
//! wiring, which is the defect restated. So each case here runs the built
//! binary over a repository root and reads what a caller reads. Cargo builds
//! the binary for this target and names it in `CARGO_BIN_EXE_headwater`, under
//! both `cargo test` and `cargo test --release`.
//!
//! # The root each case runs over
//!
//! A fixture corpus, and the repository's own lock and corpus descriptor. The
//! lock is copied rather than committed here for the reason no rule of this
//! repository is written down twice: `taxonomy resolve --check` holds that file
//! to its sources on every pull request, and a second copy under `fixtures/`
//! would be a resolved taxonomy that nothing checks and that goes stale in
//! silence. So a taxonomy that stops declaring what these documents are fails
//! these tests loudly, which is the report a stale copy would not make.
//!
//! Each root holds one to three documents, so a case costs one process and a
//! walk of three files. The whole target is well under a second.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository this test tree sits in.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// A repository root assembled over one fixture corpus, removed when it is
/// dropped (#1158).
struct Root {
    at: PathBuf,
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

impl Root {
    /// The fixture corpus under `fixtures/<case>`, plus the lock and the corpus
    /// descriptor this repository resolves for itself.
    ///
    /// `label` names the test rather than the case, and it is a parameter for a
    /// reason that cost this file one debugging pass: cargo runs the cases of
    /// one target as threads of one process, so two of them over one fixture
    /// corpus share a process identifier, and a directory named after the case
    /// is a directory one case removes while the other is reading it.
    fn over(case: &str, label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-wiring-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        copy(&fixtures().join(case), &at);
        let headwater = at.join(".headwater");
        std::fs::create_dir_all(&headwater).expect("the declaration directory is there");
        for name in ["taxonomy.lock", "taxonomy.yml"] {
            std::fs::copy(
                repository().join(".headwater").join(name),
                headwater.join(name),
            )
            .expect("the declaration copies");
        }
        without_probe_exclusions(&headwater.join("taxonomy.yml"));
        Root { at }
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.at.join(relative)
    }

    /// One invocation, with the root named rather than inherited from the
    /// working directory, because `cargo test` runs every target from one place
    /// and a case that reached this repository would check the wrong corpus.
    fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }
}

/// What one invocation reported. The two streams are held apart, because
/// `check` writes a run statistic to standard error and the artifact to
/// standard output, and a case that read them merged would assert over both.
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    fn says(&self, text: &str) -> bool {
        self.out.contains(text)
    }
}

/// The copied declaration, less this repository's own exclusion of its probe
/// folders.
///
/// This repository keeps its transcripts and their results outside its corpus
/// (#2227, HW-OBL-0276). A fixture corpus is not this repository, and the
/// `probes` fixture types a transcript under `docs/probe-runs/`, so it keeps
/// that folder in its corpus. Each entry is removed with the indented lines
/// under it. The `corpus:` block is not a source of the lock, so the lock
/// copied beside it stays current.
fn without_probe_exclusions(declaration: &Path) {
    let text = std::fs::read_to_string(declaration).expect("the declaration reads");
    let mut kept = String::new();
    let mut skipping = false;
    for line in text.lines() {
        let entry = line.trim_start().starts_with("- path:");
        if entry {
            skipping = line.trim_end().ends_with("docs/probe-runs/**")
                || line.trim_end().ends_with("docs/probe-results/**");
        } else if skipping && !line.starts_with("      ") {
            skipping = false;
        }
        if !skipping {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    assert!(
        !kept.contains("docs/probe-runs/**"),
        "the copied declaration keeps no exclusion of the probe folders"
    );
    std::fs::write(declaration, kept).expect("the declaration writes");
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

/// One git command, run in `dir` and held to success.
///
/// `headwater change` is the one verb of this binary that runs git, and this
/// helper is not that: it is how the two cases below build the commit history
/// they hand the verb, the way `.githooks/fixtures.sh` builds one for the
/// commit gate. Nothing under test here shells out; the process this file
/// starts under `Root::run` is the only one that does.
fn git(dir: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(arguments)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// A directory under the temporary directory that is removed when this value
/// is dropped, so a case that fails an assertion leaves nothing behind (#1158).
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

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for Scratch {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

/// A directory outside `root`, for the manifest `headwater change` writes.
///
/// The producer names an added file for everything the working tree holds
/// that the index does not, so an out-directory *inside* the corpus it
/// describes would be named as a document the change adds. The two cases
/// below write here for the reason `.githooks/fixtures.sh` writes to a second
/// `mktemp -d`, beside the one it copies the corpus into.
fn out_dir(label: &str) -> Scratch {
    let at = std::env::temp_dir().join(format!(
        "headwater-cli-wiring-change-out-{}-{label}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&at);
    Scratch(at)
}

/// `check --change` reaches the verdict, and not only the parser.
///
/// The failure this holds is silent by construction. A run that carries no
/// change reports every instance of `warrant.promoted` as skipped, which is the
/// right output for a full-corpus run, so a flag that was read and dropped
/// produces exactly the report of a run that passed no flag. Nothing in an exit
/// status or a finding count tells the two apart, and the assertion below is
/// therefore about what the scoped report says that the unscoped one does not.
#[test]
fn a_change_the_flag_named_reaches_the_verdict_and_not_only_the_parser() {
    let root = Root::over("change", "change-reaches-the-verdict");
    let manifest = root.path("manifest.txt");
    let prior = fixtures().join("change-prior/0001-the-warrant-a-person-set.md");
    std::fs::write(
        &manifest,
        format!(
            "headwater change 1\nprior\tdocs/decisions/0001-the-warrant-a-person-set.md\t{}\n",
            prior.display()
        ),
    )
    .expect("the manifest writes");

    // The state under test: one document at the `accepted` warrant, whose
    // prior version stands at `asserted`. Loose on purpose, so that the
    // decisive failure below is the one about the flag.
    let unscoped = root.run(&["check", "--no-cache", "--now", "2026-08-01"]);
    assert_eq!(unscoped.code, Some(0), "{}{}", unscoped.out, unscoped.err);
    assert!(
        unscoped.says("change-scoped-only"),
        "a run carrying no change reports the promotion instance as skipped:\n{}",
        unscoped.out
    );

    let scoped = root.run(&[
        "check",
        "--no-cache",
        "--now",
        "2026-08-01",
        "--change",
        &manifest.display().to_string(),
    ]);
    assert_eq!(scoped.code, Some(0), "{}{}", scoped.out, scoped.err);
    // The decision: the manifest the flag named reached `Context::scoped_to`.
    // Both lines below are false of a run that read the manifest and dropped
    // it, and the second is the reading the change produces.
    assert!(
        scoped.says("a change was read: 1 documents named, 0 added, 1 with a prior version"),
        "the report states the change this run read:\n{}",
        scoped.out
    );
    // The flag does not narrow the run (docs/interfaces/headwater-check.md),
    // so the header says so and never that the run is scoped to the change.
    assert!(
        scoped.says("the findings are over the whole corpus, as in a run")
            && !scoped.says("scoped to a change"),
        "the report states that its findings are over the whole corpus:\n{}",
        scoped.out
    );
    assert!(
        scoped.says("1 promoted from `asserted` to `accepted`"),
        "the run counts the promotion the change carried:\n{}",
        scoped.out
    );
    assert!(
        scoped.out != unscoped.out,
        "a run scoped to a change reports something a full-corpus run does not"
    );

    // Done-when item 2 of #929: the verb produces the same shape of manifest
    // that was hand-written above, over a real commit history rather than a
    // literal string, with a known add *and* a known modify in one change —
    // so a wrong `added` line or a dropped `prior` line fails this case. The
    // hand-written manifest above stays exactly as it was: it is what proves
    // the grammar is stable independent of the producer, and this is the
    // producer.
    let target = "docs/decisions/0001-the-warrant-a-person-set.md";
    let accepted = std::fs::read_to_string(root.path(target)).expect("the accepted text reads");
    std::fs::copy(&prior, root.path(target)).expect("the asserted text lands as the base version");
    git(&root.at, &["init", "-q"]);
    git(&root.at, &["config", "user.email", "fixtures@invalid"]);
    git(&root.at, &["config", "user.name", "fixtures"]);
    git(&root.at, &["add", "-A"]);
    git(&root.at, &["commit", "-q", "-m", "base"]);
    let base = git(&root.at, &["rev-parse", "HEAD"]);
    // Back to the accepted version, which is the modify, plus one new
    // document the base commit never held, which is the add.
    std::fs::write(root.path(target), &accepted).expect("the accepted text returns");
    std::fs::write(
        root.path("docs/decisions/0002-added-by-the-verb-case.md"),
        "the change this verb describes adds this file. Its own content plays no further part.\n",
    )
    .expect("the added file writes");

    let out = out_dir("known-add-and-modify");
    let produced = root.run(&["change", &base, &out.display().to_string()]);
    assert_eq!(produced.code, Some(0), "{}{}", produced.out, produced.err);
    let produced_manifest = out.join("manifest");
    assert_eq!(
        produced.out.trim(),
        headwater_resolve::spelling::slash(&produced_manifest),
        "the verb prints the manifest's own path, with `/` on every host"
    );

    // Held against a hand-recorded manifest, field by field. The prior file's
    // own name is `produce`'s to choose, so this reads it back rather than
    // assuming `prior/1`, and confirms it holds the bytes that stood at
    // `base` — the check a wrong `added` line or a dropped `prior` line fails.
    let manifest_text =
        std::fs::read_to_string(&produced_manifest).expect("the produced manifest reads");
    let mut lines: Vec<&str> = manifest_text.lines().collect();
    lines.sort_unstable();
    assert_eq!(
        lines.len(),
        3,
        "one header line, one `added` line and one `prior` line:\n{manifest_text}"
    );
    assert_eq!(
        lines[0],
        "added\tdocs/decisions/0002-added-by-the-verb-case.md"
    );
    assert_eq!(lines[1], "headwater change 1");
    let prior_line = lines[2];
    let mut fields = prior_line.split('\t');
    assert_eq!(fields.next(), Some("prior"));
    assert_eq!(fields.next(), Some(target));
    let prior_file = fields.next().expect("a third field");
    assert_eq!(fields.next(), None, "a fourth field: {prior_line}");
    assert_eq!(
        std::fs::read_to_string(prior_file).expect("the prior file reads"),
        std::fs::read_to_string(&prior).expect("the fixture's asserted text reads"),
        "the prior file the verb wrote holds the asserted bytes, not the accepted ones"
    );

    // And handed to `check --change`, it reaches the same verdict the
    // hand-written manifest reached above — the tie the adjudication note
    // asks for, so this case is not only about the manifest's own bytes.
    let via_verb = root.run(&[
        "check",
        "--no-cache",
        "--now",
        "2026-08-01",
        "--change",
        &produced_manifest.display().to_string(),
    ]);
    assert_eq!(via_verb.code, Some(0), "{}{}", via_verb.out, via_verb.err);
    assert!(
        via_verb.says("1 promoted from `asserted` to `accepted`"),
        "the manifest the verb produced reaches the same verdict as the hand-written one:\n{}",
        via_verb.out
    );
}

/// The front matter of the governing document the #1376 case writes, with
/// `entry` as its one `governs` entry. `last_verified` is fixed, so every
/// change after the first reads it as unmoved.
fn governing(entry: &str) -> String {
    format!(
        "---\nid: HW-IFACE-run-tool\ntitle: \"The run tool\"\nstatus: current\n\
         status_since: 2026-09-29\nlast_verified: 2026-09-29\nsummary: \"What the run tool \
         does.\"\nprovenance:\n  warrant: asserted\n  agency: agent\n  evidence_basis: \
         unevidenced\nrelations:\n  governs:\n{entry}\n---\n\n# The run tool\n\n\
         It runs.\n"
    )
}

/// The recorded `verified_revision` of the one entry in the governing
/// document, or nothing.
fn recorded(root: &Root) -> Option<String> {
    let text = std::fs::read_to_string(root.path(GOVERNING)).expect("the document reads");
    text.lines()
        .find_map(|line| line.trim().strip_prefix("verified_revision:"))
        .map(|value| value.trim().trim_matches('"').to_string())
}

const GOVERNING: &str = "docs/interfaces/run-tool.md";

/// Whether a report carries a `relation.target.suspect` finding. The rule's
/// name alone is not enough: the report also lists it with its instance count
/// and its scope, so a finding is a line that opens with the name and goes on.
fn reports_suspect(ran: &Ran) -> bool {
    ran.out.lines().any(|line| {
        let line = line.trim_start();
        line.starts_with("relation.target.suspect ") || line.starts_with("relation.target.suspect:")
    })
}

/// Done-when item 2 of #1376, through the binary: a document whose
/// `last_verified` already stands at its value is re-read in a second change
/// to the file it governs. `headwater change --verified` states the re-reading,
/// and `headwater check --fix --change` records the new digest, where a change
/// that states nothing records none. A second `check` then reports no suspect
/// entry.
#[test]
fn a_stated_re_verification_records_the_digest_through_the_verbs() {
    let root = Root::over("change", "stated-re-verification");
    std::fs::create_dir_all(root.path("docs/interfaces")).expect("the shelf is there");
    std::fs::create_dir_all(root.path("tools")).expect("the directory is there");
    std::fs::write(root.path("tools/run.sh"), "#!/bin/sh\necho one\n").expect("it writes");
    std::fs::write(root.path(GOVERNING), governing("    - tools/run.sh")).expect("it writes");
    git(&root.at, &["init", "-q"]);
    git(&root.at, &["config", "user.email", "fixtures@invalid"]);
    git(&root.at, &["config", "user.name", "fixtures"]);
    git(&root.at, &["add", "-A"]);
    git(&root.at, &["commit", "-q", "-m", "base"]);

    // The first stamp of the day. The entry records no digest yet, and the
    // change states the re-reading, so the fix records the digest.
    let first = git(&root.at, &["rev-parse", "HEAD"]);
    let fixed = |base: &str, label: &str, verified: &[&str]| {
        let out = out_dir(label);
        let mut arguments = vec!["change", base, out.to_str().expect("a UTF-8 path")];
        for path in verified {
            arguments.push("--verified");
            arguments.push(path);
        }
        let produced = root.run(&arguments);
        assert_eq!(produced.code, Some(0), "{}{}", produced.out, produced.err);
        // Every `--verified` reaches the manifest, the first and the last
        // alike. The stamp below reads one path only, so it holds neither a
        // verb that kept the first argument nor one that kept the last; this
        // holds both (#1398).
        let written = std::fs::read_to_string(out.join("manifest")).expect("the manifest reads");
        let mut stated: Vec<&str> = written
            .lines()
            .filter_map(|line| line.strip_prefix("verified\t"))
            .collect();
        let mut asked = verified.to_vec();
        asked.sort_unstable();
        stated.sort_unstable();
        assert_eq!(stated, asked, "{label}: the manifest's verified lines");
        let manifest = out.join("manifest").display().to_string();
        let ran = root.run(&["check", "--no-cache", "--fix", "--change", &manifest]);
        assert_eq!(ran.code, Some(0), "{label}: {}{}", ran.out, ran.err);
        ran
    };
    fixed(&first, "stated-first", &[GOVERNING]);
    let stamped = recorded(&root).expect("the first stamp records a digest");
    git(&root.at, &["commit", "-q", "-am", "the first stamp"]);

    // The second governed change of the day. The facet already reads its
    // value, so the change cannot move it.
    std::fs::write(root.path("tools/run.sh"), "#!/bin/sh\necho two\n").expect("it writes");
    let second = git(&root.at, &["rev-parse", "HEAD"]);
    let suspect = root.run(&["check", "--no-cache"]);
    assert!(
        reports_suspect(&suspect),
        "the moved file is a suspect entry:\n{}",
        suspect.out
    );

    // A change that states nothing records nothing: the decision #1259 made.
    fixed(&second, "unstated", &[]);
    assert_eq!(
        recorded(&root),
        Some(stamped.clone()),
        "an unstated change stamped"
    );

    // The same change, stated, records the new digest.
    // Two statements, and the governing document second, so a verb that
    // passed only the first `--verified` would record nothing here.
    fixed(
        &second,
        "stated-second",
        &["docs/decisions/0001-the-warrant-a-person-set.md", GOVERNING],
    );
    let restamped = recorded(&root).expect("the second stamp records a digest");
    assert_ne!(restamped, stamped, "the digest did not move");

    let clean = root.run(&["check", "--no-cache"]);
    assert!(
        !reports_suspect(&clean),
        "the stamped entry is no longer suspect:\n{}",
        clean.out
    );
}

/// #2614 through the binary: the base deleted a document that the tree still
/// holds, because the tree is behind the base. A diff against that base would
/// name the document `added`, and `--fix --change` would stamp its `governs`
/// entry although nobody re-read it. The verb refuses the base and names the
/// merge base, and a change measured from the merge base stamps nothing.
#[test]
fn a_base_ahead_of_the_tree_is_refused_and_its_merge_base_stamps_nothing() {
    let root = Root::over("change", "base-ahead");
    std::fs::create_dir_all(root.path("docs/interfaces")).expect("the shelf is there");
    std::fs::create_dir_all(root.path("tools")).expect("the directory is there");
    std::fs::write(root.path("tools/run.sh"), "#!/bin/sh\necho one\n").expect("it writes");
    std::fs::write(root.path(GOVERNING), governing("    - tools/run.sh")).expect("it writes");
    git(&root.at, &["init", "-q"]);
    git(&root.at, &["config", "user.email", "fixtures@invalid"]);
    git(&root.at, &["config", "user.name", "fixtures"]);
    git(&root.at, &["checkout", "-q", "-b", "behind"]);
    git(&root.at, &["add", "-A"]);
    git(&root.at, &["commit", "-q", "-m", "base"]);
    let fork = git(&root.at, &["rev-parse", "HEAD"]);

    git(&root.at, &["checkout", "-q", "-b", "ahead"]);
    git(&root.at, &["rm", "-q", GOVERNING]);
    std::fs::write(root.path("tools/run.sh"), "#!/bin/sh\necho two\n").expect("it writes");
    git(&root.at, &["commit", "-q", "-am", "the base's own change"]);
    git(&root.at, &["checkout", "-q", "behind"]);

    let refused = out_dir("base-ahead");
    let ran = root.run(&["change", "ahead", refused.to_str().expect("a UTF-8 path")]);
    let written = std::fs::read_to_string(refused.join("manifest")).unwrap_or_default();
    assert_eq!(ran.code, Some(1), "it wrote:\n{written}{}", ran.err);
    assert_eq!(ran.out, "", "a refusal prints nothing on standard output");
    assert!(ran.err.contains(&fork), "no merge base in: {}", ran.err);
    assert!(!refused.exists(), "a refusal wrote into the directory");

    // A stated re-reading does not lift the condition on the base, in either
    // form, and it is the route on which a wrong manifest would stamp.
    for stated in [
        &["--verified", GOVERNING][..],
        &["--verified-edge", GOVERNING, "tools/run.sh"][..],
    ] {
        let mut arguments = vec!["change", "ahead", refused.to_str().expect("a UTF-8 path")];
        arguments.extend(stated);
        let ran = root.run(&arguments);
        assert_eq!(ran.code, Some(1), "{stated:?}: {}", ran.err);
        assert!(ran.err.contains(&fork), "{stated:?}: {}", ran.err);
        assert!(!refused.exists(), "{stated:?} wrote into the directory");
    }

    let out = out_dir("base-ahead-merge-base");
    let ran = root.run(&["change", &fork, out.to_str().expect("a UTF-8 path")]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    let manifest = out.join("manifest");
    assert_eq!(
        std::fs::read_to_string(&manifest).expect("the manifest reads"),
        "headwater change 1\n"
    );
    let manifest = manifest.display().to_string();
    let ran = root.run(&["check", "--no-cache", "--fix", "--change", &manifest]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert_eq!(
        recorded(&root),
        None,
        "a document nobody re-read is stamped"
    );
}

/// #1520 through the binary: the governed file moved in an earlier change, so
/// the change in hand does not carry it. `--verified <document>` re-verifies
/// the document and names no target, so it stamps nothing, because each edge
/// carries its own `verified_revision`. `--verified-edge <document> <target>`
/// names the edge, and `check --fix --change` then records the new digest.
#[test]
fn a_stated_edge_records_the_digest_where_a_stated_document_does_not() {
    let root = Root::over("change", "stated-edge");
    std::fs::create_dir_all(root.path("docs/interfaces")).expect("the shelf is there");
    std::fs::create_dir_all(root.path("tools")).expect("the directory is there");
    std::fs::write(root.path("tools/run.sh"), "#!/bin/sh\necho one\n").expect("it writes");
    std::fs::write(root.path(GOVERNING), governing("    - tools/run.sh")).expect("it writes");
    git(&root.at, &["init", "-q"]);
    git(&root.at, &["config", "user.email", "fixtures@invalid"]);
    git(&root.at, &["config", "user.name", "fixtures"]);
    git(&root.at, &["add", "-A"]);
    git(&root.at, &["commit", "-q", "-m", "base"]);
    let base = git(&root.at, &["rev-parse", "HEAD"]);
    let fixed = |base: &str, label: &str, arguments: &[&str]| {
        let out = out_dir(label);
        let mut all = vec!["change", base, out.to_str().expect("a UTF-8 path")];
        all.extend_from_slice(arguments);
        let produced = root.run(&all);
        assert_eq!(produced.code, Some(0), "{}{}", produced.out, produced.err);
        let manifest = out.join("manifest").display().to_string();
        let written = std::fs::read_to_string(&manifest).expect("the manifest reads");
        let ran = root.run(&["check", "--no-cache", "--fix", "--change", &manifest]);
        assert_eq!(ran.code, Some(0), "{label}: {}{}", ran.out, ran.err);
        written
    };
    fixed(&base, "edge-first", &["--verified", GOVERNING]);
    let stamped = recorded(&root).expect("the first stamp records a digest");
    git(&root.at, &["commit", "-q", "-am", "the first stamp"]);

    // The governed file moves in a change of its own, and nobody re-reads it.
    std::fs::write(root.path("tools/run.sh"), "#!/bin/sh\necho two\n").expect("it writes");
    git(&root.at, &["commit", "-q", "-am", "the hook moves"]);
    let later = git(&root.at, &["rev-parse", "HEAD"]);

    // A later change states the document re-read and carries no target.
    let written = fixed(&later, "edge-document", &["--verified", GOVERNING]);
    assert!(!written.contains("tools/run.sh"), "{written}");
    assert_eq!(
        recorded(&root),
        Some(stamped.clone()),
        "a stated document stamped an edge whose target nobody named"
    );

    // The same change names the edge. Two edges, and the real one second, so
    // a verb that kept only the first pair would record nothing here.
    let written = fixed(
        &later,
        "edge-named",
        &[
            "--verified-edge",
            "docs/decisions/0001-the-warrant-a-person-set.md",
            "tools/other.sh",
            "--verified-edge",
            GOVERNING,
            "tools/run.sh",
        ],
    );
    assert!(
        written.contains(&format!("verified\t{GOVERNING}\ttools/run.sh\n")),
        "{written}"
    );
    let restamped = recorded(&root).expect("the stated edge records a digest");
    assert_ne!(restamped, stamped, "the digest did not move");
    let clean = root.run(&["check", "--no-cache"]);
    assert!(
        !reports_suspect(&clean),
        "the stamped entry is no longer suspect:\n{}",
        clean.out
    );
}

/// The decisive fixture of #929: a corpus that carries no `.githooks/` at
/// all still reaches `warrant.promoted` in the same run that would otherwise
/// report it skipped, because the verb alone — not a script this repository
/// happens to ship — produces the manifest.
///
/// Everything else Done-when asks for (the grammar, the hook's own header)
/// can be right while an adopter is still stuck, because the actual defect
/// #929 exists to close is that only *this* repository's shell script could
/// ever produce a manifest. So the assertion that matters is not "the verb
/// runs here", which a case run from inside this checkout would pass even
/// if the verb secretly depended on something only this repository carries.
/// It is that the fixture root — a fresh directory this test builds, holding
/// none of this repository's own tooling — has no `.githooks/` to reach in
/// the first place, and the rule still evaluates.
#[test]
fn a_shell_script_free_corpus_reaches_the_rule_through_the_verb_alone() {
    let root = Root::over("change", "decisive-fixture-no-githooks");
    assert!(
        !root.path(".githooks").exists(),
        "the decisive fixture carries no shell script of any kind: {}",
        root.path(".githooks").display()
    );

    let target = "docs/decisions/0001-the-warrant-a-person-set.md";
    let prior = fixtures().join("change-prior/0001-the-warrant-a-person-set.md");
    let accepted = std::fs::read_to_string(root.path(target)).expect("the accepted text reads");
    std::fs::copy(&prior, root.path(target)).expect("the asserted text lands as the base version");
    git(&root.at, &["init", "-q"]);
    git(&root.at, &["config", "user.email", "fixtures@invalid"]);
    git(&root.at, &["config", "user.name", "fixtures"]);
    git(&root.at, &["add", "-A"]);
    git(&root.at, &["commit", "-q", "-m", "base"]);
    let base = git(&root.at, &["rev-parse", "HEAD"]);
    std::fs::write(root.path(target), &accepted).expect("the accepted text returns");

    // Before: no manifest of any kind, and still no `.githooks/` in reach.
    // The rule reports the instance as skipped, with the reason named.
    let unscoped = root.run(&["check", "--no-cache", "--now", "2026-08-01"]);
    assert_eq!(unscoped.code, Some(0), "{}{}", unscoped.out, unscoped.err);
    let before = unscoped.out.matches("change-scoped-only").count();
    assert!(
        before >= 1,
        "the rule reports at least one skip with no change described:\n{}",
        unscoped.out
    );

    // The verb, alone, over a corpus that never had a hook to run. This is
    // the whole of the producer step an adopter with no shell script takes.
    let out = out_dir("decisive-fixture");
    let produced = root.run(&["change", &base, &out.display().to_string()]);
    assert_eq!(produced.code, Some(0), "{}{}", produced.out, produced.err);
    let manifest = out.join("manifest");

    let scoped = root.run(&[
        "check",
        "--no-cache",
        "--now",
        "2026-08-01",
        "--change",
        &manifest.display().to_string(),
    ]);
    assert_eq!(scoped.code, Some(0), "{}{}", scoped.out, scoped.err);
    let after = scoped.out.matches("change-scoped-only").count();

    // The decisive assertion: the skip count falls, and the promotion this
    // corpus carries is evaluated rather than skipped, with the manifest the
    // verb wrote and nothing else in reach.
    assert!(
        after < before,
        "the change-scoped-only count did not fall: {before} before, {after} after\nunscoped:\n{}\nscoped:\n{}",
        unscoped.out,
        scoped.out
    );
    assert!(
        scoped.says("1 promoted from `asserted` to `accepted`"),
        "the promotion this corpus carries is evaluated, not skipped:\n{}",
        scoped.out
    );
}

/// `probe grade` reads `Plan::gradable` and never the selection beside it.
///
/// The fixture corpus holds two probes. The first is well formed and the second
/// declares a category outside the closed set, so `Plan::over` returns from
/// inside the loop that composes the selection and leaves exactly one probe
/// behind it. That state is the whole instrument: a plan that refused with an
/// *empty* selection is refused by `plan.selected.is_empty()` as well, and a
/// case built over one would pass against the defect it was written for.
///
/// The transcript this grades cannot confirm against this corpus and no fixture
/// could: the plan refuses, so it composes no selection digest, and a
/// transcript naming one that matched would describe a plan this tree cannot
/// compose. That is why the second assertion is about the intake rather than
/// about a verdict. Under the pre-fix guard the verb walks past the refusal and
/// hands the transcript to `Record::read`, which reports that it reached no
/// grader; under the rule it never gets there.
#[test]
fn a_plan_that_stopped_partway_grades_nothing_through_the_verb() {
    let root = Root::over("probes", "grade-reads-gradable");

    // The state under test, and the reason the case is decisive rather than
    // accidental: the plan refuses and the selection it leaves holds one probe
    // of the two. Loose on purpose.
    let planned = root.run(&["probe", "plan"]);
    assert_eq!(planned.code, Some(0), "{}{}", planned.out, planned.err);
    assert!(
        planned.says("over 1 of the 3 classified documents"),
        "the plan stops partway and leaves a selection of one:\n{}",
        planned.out
    );
    assert!(
        planned.says("This run does not start"),
        "the plan refuses this corpus:\n{}",
        planned.out
    );

    // The decision. Under `plan.selected.is_empty()` the selection holds one
    // probe, the guard does not fire, and the verb walks on into the intake
    // with the part of a selection the planner managed.
    let graded = root.run(&[
        "probe",
        "grade",
        &root
            .path("docs/probe-runs/first-regression.md")
            .display()
            .to_string(),
    ]);
    assert_eq!(graded.code, Some(0), "{}{}", graded.out, graded.err);
    // The interface page names this as the first line a script reads (#1640).
    assert!(
        graded
            .out
            .lines()
            .next()
            .is_some_and(|first| first.starts_with("Nothing was graded. ")),
        "the planner refusal is the first line of standard output:\n{}",
        graded.out
    );
    assert!(
        graded.says("Nothing was graded. `headwater probe plan` refuses this corpus: the probe at docs/probes/0002-the-category-is-outside-the-closed-set.md"),
        "the verb reports the refusal the plan composed, which only `gradable` hands it:\n{}",
        graded.out
    );
    assert!(
        !graded.says("This transcript reached no grader"),
        "the refusal stopped this verb before it read the transcript at all:\n{}",
        graded.out
    );
}

/// `probe grade` exits 0 on a transcript that intake refuses whole, and a
/// script tells that refusal from a grade by the first line of standard output
/// alone (#1640).
///
/// `docs/interfaces/headwater-probe.md`, under `## Exit status`, states the
/// contract: a refusal is a probe result, probe results never gate, and the
/// first line begins `Graded by grader ` on a grade and `This transcript
/// reached no grader: ` on an intake refusal. This case holds both halves
/// through the binary.
///
/// It is built on `probe-stale` and not on `probes`, because the plan of
/// `probes` refuses first and the verb never reads a transcript there. The
/// refused transcripts are written outside `docs/probe-runs/`, so that the
/// committed-transcript count `probe stale` reports does not move. Two of
/// them are refused for different reasons, one with no `Run identity` block
/// and one whose selection digest is not the plan's, because the page states
/// the prefix for every intake refusal and not for one of them.
#[test]
fn probe_grade_exits_0_on_a_refused_transcript_and_its_first_line_says_which() {
    let root = Root::over("probe-stale", "grade-refused-first-line");
    let committed = root.path("docs/probe-runs/first-regression.md");
    let source = std::fs::read_to_string(&committed).expect("the committed transcript reads");

    // The contrast: the committed transcript grades.
    let graded = root.run(&["probe", "grade", &committed.display().to_string()]);
    assert_eq!(graded.code, Some(0), "{}{}", graded.out, graded.err);
    assert!(
        graded
            .out
            .lines()
            .next()
            .is_some_and(|first| first.starts_with("Graded by grader ")),
        "a grade opens with the grader line:\n{}",
        graded.out
    );

    let identity = source
        .find("## Run identity")
        .expect("the fixture carries a Run identity block");
    let events = source
        .find("## Events")
        .expect("the fixture carries an Events block");
    let no_identity = format!("{}{}", &source[..identity], &source[events..]);
    let digest = source
        .find("selection: sha256:")
        .expect("the fixture names its selection");
    let wrong_selection = format!(
        "{}selection: sha256:{}{}",
        &source[..digest],
        "0".repeat(64),
        &source[digest + "selection: sha256:".len() + 64..]
    );

    for (label, transcript) in [
        ("no-identity", no_identity),
        ("wrong-selection", wrong_selection),
    ] {
        let path = root.path(&format!("{label}.md"));
        std::fs::write(&path, transcript).expect("the refused transcript writes");
        let refused = root.run(&["probe", "grade", &path.display().to_string()]);
        assert_eq!(
            refused.code,
            Some(0),
            "{label}: an intake refusal is a probe result and exits 0:\n{}{}",
            refused.out,
            refused.err
        );
        assert!(
            refused
                .out
                .lines()
                .next()
                .is_some_and(|first| first.starts_with("This transcript reached no grader: ")),
            "{label}: the first line of standard output names the refusal:\n{}",
            refused.out
        );
    }
}

/// `probe stale` holds a transcript planned over the whole selection against
/// the whole (#1384, item 2).
///
/// The fixture corpus holds two well-formed probes and one committed
/// transcript whose events name both. Its recorded digest is the digest of the
/// whole selection, and it is the digest of the part its events name as well,
/// because that part is the whole. A `planned_over` that never answered
/// `Whole` would call it a part and report "The read set of the 2 probes of
/// 2", so this case holds the order of the two tests there through the verb.
#[test]
fn probe_stale_holds_a_whole_selection_transcript_against_the_whole() {
    let root = Root::over("probe-stale", "stale-whole-selection");
    let stale = root.run(&["probe", "stale"]);
    assert_eq!(stale.code, Some(0), "{}{}", stale.out, stale.err);
    assert!(
        stale.says(
            "Nothing this run read has moved. The read set covers 2 documents, and the digest \
             the transcript recorded is the digest this corpus composes."
        ),
        "the verb does not hold the transcript against the whole selection:\n{}",
        stale.out
    );
    assert!(
        stale.says("Of 1 committed transcript, this tree moved the read set of 0."),
        "{}",
        stale.out
    );
}

/// The `Session::runs()` call site hands the generator the plan and not the
/// selection.
///
/// `Runs::graded_against` is the rule and it is held by two tests of its own
/// crate. What no test held is the decision, inside the binary, to call it: a
/// caller that composed a plan and never handed it over leaves `Runs` at its
/// default, and the projection then reports that nothing composed a selection
/// and nothing said why. That message and the one below are the two states this
/// case tells apart, and only one of them names the corpus.
#[test]
fn the_generator_is_handed_the_refusal_beside_the_selection() {
    let root = Root::over("probes", "generate-carries-the-refusal");
    let generated = root.run(&["generate"]);
    assert_eq!(
        generated.code,
        Some(0),
        "{}{}",
        generated.out,
        generated.err
    );

    // Loose on purpose, and looser than it reads: a run that composed nothing
    // reports the declaration's pattern here and a run that carries a refusal
    // reports the file it names, so this holds in both states and the decisive
    // failure below is the one about the call site.
    assert!(
        generated.says("probe_result docs/probe-results/"),
        "the probe_result declaration reaches this corpus:\n{}",
        generated.out
    );
    // The decision: the reason is the plan's refusal, which the call site
    // carries only by handing the whole plan over.
    assert!(
        generated.says("it does not compose them over this corpus: the probe at docs/probes/0002-the-category-is-outside-the-closed-set.md"),
        "the projection names the refusal the plan composed:\n{}",
        generated.out
    );
    assert!(
        !generated.says("nothing composed a probe selection and nothing said why"),
        "a refusal reached the generator, so the caller that composed nothing is not this one:\n{}",
        generated.out
    );
}

/// One invocation with no root named, from a directory that is not a corpus.
///
/// [`Root::run`] cannot express this case. It appends `--root` to every
/// invocation unconditionally, and it appends it to a directory it has just
/// filled with a lock and a corpus descriptor, so nothing that helper runs can
/// say what the binary does for a caller who has no repository at all. The bare
/// `Command` below is the difference, and it is the whole point of the case
/// under it.
///
/// The directory is keyed on the process identifier **and** a label, for the
/// reason [`Root::over`] records: cargo runs the cases of one target as threads
/// of one process, so a key that is the pid alone is a directory a second case
/// removes while the first is reading it.
/// Help text with every run of whitespace collapsed to one space.
///
/// Clap lays a help string out at the terminal width, so a sentence a reader
/// sees as one sentence is several lines in the bytes. A case that asserts
/// about the words of a help string reads this form, and a case that asserts
/// about a short phrase clap never breaks may read the bytes.
fn flattened(help: &str) -> String {
    help.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn outside_a_corpus(label: &str, arguments: &[&str]) -> Ran {
    let at = Scratch(std::env::temp_dir().join(format!(
        "headwater-cli-wiring-{}-{label}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).expect("the directory is there");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .current_dir(&at)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// `--version` and `-V` print the constant a `requires_engine` range is read
/// against, from outside a corpus, on standard output alone.
///
/// Before this case the binary answered both spellings with exit 1, nothing on
/// standard output and 25,194 bytes of usage text on standard error, because a
/// word opening with `-` that no arm names reaches `fail`. So the three
/// assertions below each failed, and the first line of the failure named the
/// flag as one this binary does not know.
///
/// # What this case does not prove, and where the guarantee actually lives
///
/// Every crate of this workspace declares `version.workspace = true`, so
/// [`headwater_resolve::release::ENGINE`] and this crate's own
/// `env!("CARGO_PKG_VERSION")` are the same string. The equality below
/// therefore passes against either read, and it cannot tell them apart. **The
/// guarantee is that the implementation names one constant, not that this test
/// holds it there**, and a reviewer has to read the line in `main.rs` to see
/// it. The engine already paid for the other shape: it advertised the
/// placeholder `0.0.0` as `serverInfo.version` over MCP and the value sat wrong
/// through five milestones, because a value exactly one surface reports is a
/// value nobody audits.
#[test]
fn the_version_flag_prints_the_engine_constant_outside_a_corpus() {
    for (label, flag) in [("version-long", "--version"), ("version-short", "-V")] {
        let ran = outside_a_corpus(label, &[flag]);
        assert_eq!(
            ran.code,
            Some(0),
            "`{flag}` is a question rather than a mistake:\n{}{}",
            ran.out,
            ran.err
        );
        assert_eq!(
            ran.err, "",
            "`{flag}` writes nothing to standard error, so a caller may read the answer with the streams apart"
        );
        assert_eq!(
            ran.out.lines().count(),
            1,
            "`{flag}` prints one line and nothing else:\n{}",
            ran.out
        );
        assert_eq!(
            ran.out.trim_end(),
            headwater_resolve::release::ENGINE,
            "`{flag}` prints the version a `requires_engine` range is read against"
        );
    }
}

/// The gap the doc comment above names, closed: this reads the source text of
/// the `--version` arm and holds it to naming the shared constant rather than
/// a local `env!("CARGO_PKG_VERSION")` read.
///
/// [`the_version_flag_prints_the_engine_constant_outside_a_corpus`] cannot tell
/// the two apart, because every crate agrees on the number today. This case
/// reads `main.rs` itself, so a regression to a local `env!` read fails here
/// even while every crate's manifest version still matches by coincidence
/// (#308: `grade::VERSION`, `mcp.rs`'s `serverInfo.version` and
/// `headwater_resolve_version()` each read their own crate's `env!` and
/// disagreed the moment one manifest moved on its own — reproduced by hand:
/// give `resolve`, `probe` and `query` the distinct versions `0.1.7`, `0.1.8`,
/// `0.1.9`, rebuild, and `--version` still said `0.1.7` while
/// `serverInfo.version` said `0.1.9` and `probe plan`'s `harness:` said
/// `0.1.8`, three numbers from one binary, none of them wrong on its own
/// terms).
#[test]
fn the_version_flag_reads_the_named_constant_and_not_a_local_env_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (_, after) = text.split_once("if cli.version {").unwrap_or_else(|| {
        panic!("`if cli.version` is no longer the shape of the version arm in main.rs")
    });
    // The block's own statements are indented eight spaces and its closing
    // brace sits at four, so the split below cannot land inside the `{}` of
    // the `println!` format string the way a plain `split_once('}')` would.
    let (arm, _) = after.split_once("\n    }").unwrap_or_else(|| {
        panic!("no closing brace found for the `if cli.version` arm in main.rs")
    });
    assert!(
        arm.contains("headwater_resolve::release::ENGINE"),
        "the version arm no longer names the shared constant:\n{arm}"
    );
    assert!(
        !arm.contains("env!(\"CARGO_PKG_VERSION\")"),
        "the version arm reads env!(\"CARGO_PKG_VERSION\") directly, which is the crate main.rs \
         happens to sit in and not the number a `requires_engine` range is read against:\n{arm}"
    );
}

/// The binary, the library it loads a corpus through, and the constant
/// `--version` prints are one version (#1959).
///
/// `headwater-api` is published on its own, so a build could pair this binary
/// with a library of another version. A session that library opens would
/// then judge a corpus's engine range against a number this binary does not
/// print. Each `env!` here reads the manifest of the crate it is compiled
/// in, so a manifest that moved on its own fails this case.
#[test]
fn the_binary_and_the_library_it_links_are_built_at_one_version() {
    assert_eq!(
        env!("CARGO_PKG_VERSION"),
        headwater_api::VERSION,
        "headwater-cli and the headwater-api it links carry different versions"
    );
    assert_eq!(
        headwater_api::VERSION,
        headwater_resolve::release::ENGINE,
        "headwater-api and the engine constant `--version` prints carry different versions"
    );
}

/// Every `.rs` file under `engine/`, recursively, skipping `target`.
fn source_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|name| name.to_str()) == Some("target") {
                continue;
            }
            source_files(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// The permanent form of the grep issue #308 ran by hand: exactly one site
/// under `engine/` may define the engine version from `CARGO_PKG_VERSION`, and
/// it is `release.rs`'s own constant. Every other reader takes
/// [`headwater_resolve::release::ENGINE`] rather than reading the number a
/// second time from its own crate's manifest.
///
/// A line that only mentions the read in prose (a comment or a doc comment)
/// is not a second site, so a line whose trimmed text starts with `//` is
/// skipped — which is why this needle is an escaped string rather than a raw
/// one: a raw string literal would put the plain, unescaped text
/// `env!("CARGO_PKG_VERSION")` into this very file, and the walk below would
/// then count its own search pattern as a second site.
#[test]
fn exactly_one_site_defines_the_engine_version_constant() {
    let needle = "env!(\"CARGO_PKG_VERSION\")";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    source_files(&root, &mut files);
    let mut sites: Vec<(PathBuf, usize)> = Vec::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            if line.contains(needle) {
                sites.push((path.clone(), index + 1));
            }
        }
    }
    // Two reads exist to compare versions and not to state one (#1959):
    // `headwater_api::VERSION`, the version that library was built at, and
    // the case `the_binary_and_the_library_it_links_are_built_at_one_version`,
    // which holds this crate's own read equal to it and to the constant. Each
    // file may hold one such line, and a second line in either is a site.
    let comparisons = [
        root.join("crates/api/src/lib.rs"),
        root.join("crates/cli/tests/wiring.rs"),
    ];
    for compared in &comparisons {
        let at = sites.iter().position(|(path, _)| {
            path.canonicalize().ok() == Some(compared.canonicalize().unwrap())
        });
        assert!(
            at.is_some(),
            "{} no longer reads the version it compares: {sites:?}",
            compared.display()
        );
        sites.remove(at.unwrap());
    }
    assert_eq!(
        sites.len(),
        1,
        "a second env!(\"CARGO_PKG_VERSION\") read appeared outside the one site that defines \
         the constant: {sites:?}"
    );
    let defined_in = root.join("crates/resolve/src/release.rs");
    assert_eq!(
        sites[0].0.canonicalize().unwrap(),
        defined_in.canonicalize().unwrap(),
        "the one site reading CARGO_PKG_VERSION is not release.rs's own definition: {sites:?}"
    );
}

/// No binary builds a check cache with a rule-set digest of its own choosing
/// (HW-OBL-0208, item 3).
///
/// The check cache keys every verdict on the identity of the rule set the
/// binary compiles. A test cannot change that rule set in the binary it runs,
/// so no run of `headwater` can show a call site that passed a frozen digest.
/// `Cache::compiled` reads the digest itself, and `Cache::at`, which takes it
/// as an argument, stays for the tests of the check crate, which hold two rule
/// sets in one process.
///
/// So the case holds three things over every `src/` file outside the check
/// crate. The CLI calls `Cache::compiled` once, in `Session::cache`, and that
/// call is the one a test of `check` holds. No other file calls a
/// constructor of the check cache except `Cache::disabled`: a name that a
/// file imports as the check crate's `Cache`, under any alias, or the full
/// path `headwater_check::Cache`, may be followed by `::compiled`,
/// `::disabled` or `::path` alone. And no file names `rules_digest`. A
/// fourth part reads `crates/check/src/cache.rs`, and holds that `Cache` has
/// the three constructors `disabled`, `at` and `compiled`, so that a new
/// constructor that takes a digest is a failure here and a reason to extend
/// this case. A frozen lock digest inside `Session::cache` is held by
/// `tests/cache_key.rs`.
///
/// `check --fix` builds a cache that the report run after it writes over, so
/// a frozen key in the fix run alone costs time and moves no verdict, and no
/// run can show it. That is why both runs share `Session::cache`.
///
/// The needles are split so that this file does not match them, although it
/// is under `tests/` and the walk reads `src/` alone.
#[test]
fn the_cli_builds_its_check_cache_in_one_place_and_names_no_rule_set_digest() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let check = root.join("crates/check/src");
    let allowed = ["compiled", "disabled", "path"];
    let mut files = Vec::new();
    source_files(&root.join("crates"), &mut files);
    let mut sites: Vec<(PathBuf, usize, String)> = Vec::new();
    let mut compiled = 0;
    for path in files {
        if path.starts_with(&check) || !path.components().any(|part| part.as_os_str() == "src") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let code: Vec<&str> = text
            .lines()
            .map(|line| match line.trim_start().starts_with("//") {
                true => "",
                false => line,
            })
            .collect();
        // Every name this file binds to the check crate's `Cache`, read from
        // its `use headwater_check` statements, plus the full path.
        let mut names = vec![concat!("headwater_check::", "Cache").to_string()];
        let joined = code.join("\n");
        for statement in joined.split("use headwater_check").skip(1) {
            let statement = statement.split(';').next().unwrap_or("");
            let mut words = statement
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|word| !word.is_empty())
                .peekable();
            while let Some(word) = words.next() {
                if word != "Cache" {
                    continue;
                }
                match words.peek() {
                    Some(&"as") => {
                        words.next();
                        if let Some(alias) = words.next() {
                            names.push(alias.to_string());
                        }
                    }
                    _ => names.push("Cache".to_string()),
                }
            }
        }
        for (index, line) in code.iter().enumerate() {
            compiled += line.matches(concat!("Cache::", "compiled(")).count();
            if line.contains(concat!("rules_", "digest")) {
                sites.push((path.clone(), index + 1, "names the rule-set digest".into()));
            }
            for name in &names {
                let needle = format!("{name}::");
                let mut rest: &str = line;
                while let Some(at) = rest.find(&needle) {
                    let before = rest[..at].chars().next_back();
                    let after = &rest[at + needle.len()..];
                    rest = after;
                    // `EmbedCache::open` and `headwater_embed::Cache::open` are
                    // not the check crate's `Cache`.
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == ':') {
                        continue;
                    }
                    let called: String = after
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    if !allowed.contains(&called.as_str()) {
                        sites.push((path.clone(), index + 1, format!("calls {name}::{called}")));
                    }
                }
            }
        }
    }
    assert!(
        sites.is_empty(),
        "a source file outside the check crate builds a check cache through a constructor that \
         takes the rule-set digest, or names that digest; call `Session::cache`: {sites:?}"
    );
    assert_eq!(
        compiled, 1,
        "`Session::cache` is the one place the CLI builds a check cache, so a test of `check` \
         holds the cache of `check --fix` too"
    );

    let cache = std::fs::read_to_string(check.join("cache.rs")).expect("cache.rs reads");
    let (_, body) = cache
        .split_once("\nimpl Cache {")
        .expect("cache.rs carries `impl Cache`");
    let body = body.split("\n}\n").next().unwrap_or("");
    // A signature that rustfmt wraps runs over several lines, so each one is
    // read from its name to the brace that opens its body.
    let mut constructors: Vec<&str> = body
        .split("\n    pub fn ")
        .skip(1)
        .filter(|item| {
            let signature = item.split('{').next().unwrap_or("");
            signature.contains("-> Self") || signature.contains("-> Cache")
        })
        .filter_map(|item| item.split('(').next())
        .collect();
    constructors.sort_unstable();
    assert_eq!(
        constructors,
        ["at", "compiled", "disabled"],
        "the check cache gained or lost a constructor; extend this case to hold it"
    );
}

/// A command line this binary cannot parse is refused in a few lines, and the
/// grammar is one command away rather than under the sentence.
///
/// Two invocations, because the two reach `fail` from different places: an
/// unknown flag is refused by the parse of the verb that did not declare it,
/// and an unknown first word is refused by the external-subcommand form that
/// `headwater_cli::Verb` declares. A case over one of them says nothing about
/// the other.
///
/// # What each assertion holds, and why none of them is a byte count
///
/// The marker is `--root <path>`, a line of the help body that no refusal
/// message contains. Its **absence** is what says the grammar did not print.
/// The obvious alternative — pinning the length of standard error — passes for
/// the wrong reason the moment anybody rewords a message, and fails for the
/// wrong reason the moment anybody edits the help, which is a fixture nobody
/// reads. #306 asked for the marker for that reason.
///
/// Absence alone is satisfied by a binary that prints nothing at all, so three
/// assertions stand beside it: the word the caller got wrong is echoed back,
/// `headwater --help` is named as where the grammar is, and the whole refusal
/// fits in five lines. Together they say the refusal is short **and** still
/// tells the caller what happened.
///
/// The status is asserted as exactly 1 rather than as non-zero. This binary
/// promises one failing status and no other — `docs/interfaces/headwater-check.md`
/// states fifteen reasons for exit 1 under the sentence "There is no third
/// status" — so a 2 here would be a defect that a `!= 0` assertion would pass.
///
/// Standard output is asserted empty, because a refusal that puts one byte
/// there corrupts every caller that reads a report from this binary by pipe.
///
/// # This case was watched failing
///
/// Against the parent commit `6e29f5d`, `headwater check --nonsense` wrote 0
/// bytes to standard output and **25,473 bytes over 360 lines** to standard
/// error, carrying the marker 27 times, and `headwater versoin` wrote 25,655
/// bytes over 360 lines. The exit status and the empty standard output already
/// held; the marker, the line bound and the pointer did not.
#[test]
fn a_refused_command_line_names_the_grammar_rather_than_printing_it() {
    for (label, arguments, offender) in [
        (
            "unknown-flag",
            ["check", "--nonsense"].as_slice(),
            "--nonsense",
        ),
        ("unknown-verb", ["versoin"].as_slice(), "versoin"),
    ] {
        let ran = outside_a_corpus(label, arguments);
        assert_eq!(
            ran.code,
            Some(1),
            "`headwater {}` is refused with the one failing status this binary has:\n{}",
            arguments.join(" "),
            ran.err
        );
        assert_eq!(
            ran.out, "",
            "a refusal writes nothing to standard output, so a caller reading a report by pipe reads a report or nothing"
        );
        assert!(
            !ran.err.contains("--root <path>"),
            "`headwater {}` printed the usage body: `--root <path>` is a line of it and it is on standard error:\n{}",
            arguments.join(" "),
            ran.err
        );
        assert!(
            ran.err.contains(offender),
            "`headwater {}` says `{offender}` back to the caller, so the refusal names what was wrong:\n{}",
            arguments.join(" "),
            ran.err
        );
        assert!(
            ran.err.contains("headwater --help"),
            "`headwater {}` names where the grammar is:\n{}",
            arguments.join(" "),
            ran.err
        );
        assert!(
            ran.err.lines().count() <= 5,
            "`headwater {}` refuses in five lines or fewer, and it wrote {}:\n{}",
            arguments.join(" "),
            ran.err.lines().count(),
            ran.err
        );
    }
}

/// A refusal that is a fact about the corpus does not name the grammar.
///
/// `headwater init` over a fixture root refuses because `Root::over` already
/// wrote `.headwater/taxonomy.yml` there — nothing about `headwater init`
/// itself is wrong, it is the form `--help` shows. #331 moves this site from
/// `fail` to `refuse`, which drops the grammar pointer this refusal never
/// earned. This fails on `main`, where every such refusal still names it.
#[test]
fn a_refusal_about_the_corpus_does_not_name_the_grammar() {
    let root = Root::over("change", "corpus-fact-no-grammar-pointer");
    let ran = root.run(&["init"]);
    assert_eq!(
        ran.code,
        Some(1),
        "`headwater init` over an already-bound root fails:\n{}",
        ran.err
    );
    assert!(
        ran.err.contains(headwater_resolve::package::CONSUMER),
        "the refusal names the file that is already there:\n{}",
        ran.err
    );
    assert!(
        !ran.err.contains("headwater --help"),
        "a corpus fact reached through a correct command line names the grammar, and should not:\n{}",
        ran.err
    );
}

/// `--help` answers on standard output alone, and it is not a failure.
///
/// Every refusal of this binary points at `headwater --help` and prints none of
/// the grammar itself, so this is the one surface the grammar has. Nothing else
/// holds it: a change that stopped printing it, or that moved it to standard
/// error beside the refusals, would take the whole surface away with the rest of
/// the suite green.
///
/// The first two assertions are the ones
/// [`the_version_flag_prints_the_engine_constant_outside_a_corpus`] makes about
/// `--version`, for the same reason: a question is answered on standard output
/// with exit 0, and standard error stays empty so a caller may keep the two
/// apart.
///
/// # What is asserted about the body, and what used to be
///
/// That it names `--root <path>`, which is the marker the refusals must not
/// carry, and that it names every verb the dispatch table carries. Until the
/// parser migration the second of those was `lines().count() > 100`, which was a
/// proxy for "the grammar is here" against a 357-line literal. A count is a
/// fixture nobody reads: it passes for the wrong reason as soon as the layout
/// moves, and [#321](https://github.com/headwater-ai/headwater/issues/321) moves
/// it deliberately. The verb list is the thing the count stood in for, and it is
/// held directly.
#[test]
fn the_help_flag_answers_on_standard_output_outside_a_corpus() {
    for (label, flag) in [("help-long", "--help"), ("help-short", "-h")] {
        let ran = outside_a_corpus(label, &[flag]);
        assert_eq!(
            ran.code,
            Some(0),
            "`{flag}` is a question rather than a mistake:\n{}{}",
            ran.out,
            ran.err
        );
        assert_eq!(
            ran.err, "",
            "`{flag}` writes nothing to standard error, so a caller may read the answer with the streams apart"
        );
        assert!(
            ran.out.contains("--root <path>"),
            "`{flag}` is where the grammar is, and `--root <path>` is a line of it:\n{}",
            ran.out
        );
        for verb in headwater_verbs::VERBS {
            assert!(
                ran.out.contains(verb.name),
                "`{flag}` is where a caller finds a verb, and it does not name `{}`:\n{}",
                verb.name,
                ran.out
            );
        }
    }
}

/// A flag that belongs to another verb is refused rather than accepted and
/// ignored.
///
/// This is the reversal
/// [HW-DR-0033](../../../../docs/decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md)
/// records, at the surface a caller meets. `--level` is read by `conformance`
/// and by nothing else. Under the flat namespace `headwater check --level L0`
/// exited **0** and wrote the whole report, which
/// `docs/interfaces/headwater-check.md` stated as a promise, and a caller who
/// believed the flag had done something read a report that ignored it.
///
/// # The corpus is the point of this case rather than a setting for it
///
/// The first invocation is not scaffolding. Run from a directory that is not a
/// corpus, `headwater check` exits 1 with nothing on standard output *whatever*
/// the parser does, so the asserted outcome would be the ambient one and
/// deleting the refusal would break nothing. Over this fixture root `check`
/// exits 0 and writes a report, so exit 1 with an empty standard output is
/// reachable through the refusal and through nothing else.
///
/// The last invocation is the other direction: the flag still reaches the verb
/// that declares it, so what was withdrawn is the namespace and not the flag.
#[test]
fn a_flag_that_belongs_to_another_verb_is_refused_rather_than_ignored() {
    let root = Root::over("change", "level-belongs-to-conformance");

    let ran = root.run(&["check", "--no-cache", "--now", "2026-08-01"]);
    assert_eq!(
        ran.code,
        Some(0),
        "over this root the verb succeeds, which is what makes the refusal below the only route to a 1:\n{}{}",
        ran.out,
        ran.err
    );
    assert!(
        !ran.out.is_empty(),
        "over this root the verb writes a report, which is what makes an empty standard output below decisive"
    );

    let refused = root.run(&[
        "check",
        "--level",
        "L0",
        "--no-cache",
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(
        refused.code,
        Some(1),
        "`--level` is not a flag `check` reads, and this binary has one failing status:\n{}{}",
        refused.out,
        refused.err
    );
    assert_eq!(
        refused.out, "",
        "a refused command line writes no report, so a caller reading by pipe reads a report or nothing"
    );
    assert!(
        refused.err.contains("--level"),
        "the refusal names the flag the caller wrote:\n{}",
        refused.err
    );

    let read = root.run(&["conformance", "--level", "L0", "--now", "2026-08-01"]);
    assert!(
        !read.err.contains("--level"),
        "`--level` reaches the verb that declares it, whatever that verb then reports:\n{}",
        read.err
    );
}

// ---------------------------------------------------------------------------
// Which of the three refusal helpers each site calls. #455 settled the eight
// sites #331 could not, and the test it settled them by is one question: is
// there a spelling of this request that gets past this refusal? The three cases
// below are the three answers.
// ---------------------------------------------------------------------------

/// A verb this binary parses and this engine has never implemented does not
/// send the caller to the grammar.
///
/// `query` is a real member of `headwater_verbs::VERBS`, on purpose (#146: a
/// wait a caller cannot discover is a wait nobody reads), so `headwater --help`
/// lists it and repeats the sentence the refusal just made. There is no other
/// spelling of the request, so #455 moves this site to `refuse`.
///
/// This case was watched failing against `a316a23`, where the run wrote two
/// lines and the second was ``headwater: run `headwater --help` for the
/// grammar``.
#[test]
fn a_verb_this_engine_never_implemented_does_not_name_the_grammar() {
    let ran = outside_a_corpus("query-states-a-wait", &["query", "anything"]);
    assert_eq!(
        ran.code,
        Some(1),
        "`headwater query` is refused with the one failing status this binary has:\n{}",
        ran.err
    );
    assert_eq!(
        ran.out, "",
        "a refusal writes nothing to standard output, so a caller reading by pipe reads a report or nothing"
    );
    assert!(
        ran.err.contains("no document states what an expression is"),
        "the refusal states the wait rather than a fault:\n{}",
        ran.err
    );
    assert!(
        !ran.err.contains("headwater --help"),
        "the grammar lists `query` and says the same thing, so this points the caller at a repeat of the sentence above it:\n{}",
        ran.err
    );
}

/// The one site of the eight #455 keeps at `fail`, and the measurement that
/// keeps it there.
///
/// `taxonomy vendor` with no pin names two remedies: write `taxonomy.digest`
/// into the consumer declaration, or pass `--expect`. The second is a flag, and
/// the second half below is the proof it is a complete route — the run with
/// `--expect` reaches past this site, to the artifact that is not a published
/// package. A caller who does not know `--expect` exists is the caller the
/// grammar pointer is for.
///
/// This case is green throughout rather than red then green. It is the recorded
/// evidence for a ruling that would otherwise be an assertion in a comment that
/// nothing holds.
#[test]
fn a_refusal_a_flag_repairs_still_names_the_grammar() {
    let root = Root::over("change", "vendor-pin-names-the-grammar");
    let at = root.path(".headwater/taxonomy.yml");
    let text = std::fs::read_to_string(&at).expect("the declaration reads");
    let without: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("digest:"))
        .map(|line| format!("{line}\n"))
        .collect();
    std::fs::write(&at, without).expect("the declaration writes");
    let fetched = root.path("fetched");
    std::fs::create_dir_all(&fetched).expect("the directory is there");
    let fetched = fetched.to_str().expect("the path is utf-8").to_string();

    let ran = root.run(&["taxonomy", "vendor", &fetched]);
    assert_eq!(
        ran.code,
        Some(1),
        "an unpinned artifact is refused:\n{}",
        ran.err
    );
    assert!(
        ran.err.contains("nothing pins this artifact"),
        "the refusal is the pin site and not something earlier:\n{}",
        ran.err
    );
    assert!(
        ran.err.contains("headwater --help"),
        "a refusal a flag repairs names where that flag is written down:\n{}",
        ran.err
    );

    let ran = root.run(&[
        "taxonomy",
        "vendor",
        &fetched,
        "--expect",
        "sha256:0000000000000000000000000000000000000000000000000000000000000000",
    ]);
    assert!(
        !ran.err.contains("nothing pins this artifact"),
        "`--expect` is a complete route past the pin, which is why the site stays at `fail`:\n{}",
        ran.err
    );
}

/// The two refusals nothing can execute, held by reading the source.
///
/// Both fire only if this engine emitted YAML it cannot read back. No command
/// line reaches either, so no case can drive them, and the population they
/// belong to is the whole point of `defect`. What is held here is the mapping
/// from the message to the helper that carries it, which is the same shape as
/// [`the_version_flag_reads_the_named_constant_and_not_a_local_env_read`].
///
/// This case was watched failing against `a316a23`, where both needles resolved
/// to `fail(`.
#[test]
fn every_refusal_about_a_value_this_run_built_goes_out_through_defect() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
    let text = std::fs::read_to_string(&path).expect("main.rs reads");
    for needle in [
        "the payload this run built is not a mapping",
        "the payload this run built does not load",
    ] {
        let (before, _) = text
            .split_once(needle)
            .unwrap_or_else(|| panic!("`{needle}` is no longer a message in main.rs"));
        let (_, helper) = ["fail(", "refuse(", "defect("]
            .iter()
            .filter_map(|opener| before.rfind(opener).map(|at| (at, *opener)))
            .max()
            .expect("a refusal helper opens the call");
        assert_eq!(
            helper, "defect(",
            "`{needle}` goes out through `{helper}`. A value this run's own code built is a \
             defect of this engine rather than a fact about the caller or the corpus"
        );
    }
}

/// What `defect` prints, which nothing held until a review found it.
///
/// The case above asserts which helper opens a call and says nothing about what
/// that helper writes. A review rewrote `defect`'s body to print a
/// `github.com` address and to drop the engine constant, and the whole suite
/// stayed green. Both properties are stated in the doc comment and in the
/// interface contract, so both are assertions this repository makes to a
/// caller, and neither was held.
///
/// This reads the source rather than driving the binary, and the reason is the
/// point of the helper rather than a gap in this case. Both call sites are
/// unreachable: every scalar the payload carries goes through `quoted`, so no
/// corpus and no command line produces a payload that fails to load. A case
/// that drove the site would need a route that no longer exists.
///
/// The URL assertion is not decoration. This repository has no published home
/// (Q31 is open), so an address in caller-facing output would be an address
/// that answers nothing.
#[test]
fn the_defect_helper_names_the_engine_version_and_no_address() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
    let text = std::fs::read_to_string(&path).expect("main.rs reads");
    let (_, after) = text
        .split_once("fn defect(message: &str) -> ExitCode {")
        .expect("`fn defect` is no longer the shape of the helper in main.rs");
    let (body, _) = after
        .split_once("\n}")
        .expect("no closing brace found for `fn defect` in main.rs");
    assert!(
        body.contains("headwater_resolve::release::ENGINE"),
        "a report of a defect needs the version it was found in, and this names no version:\n{body}"
    );
    for address in ["http://", "https://", "github.com"] {
        assert!(
            !body.contains(address),
            "`defect` writes `{address}` to a caller. This repository has no published home, so \
             the address would answer nothing:\n{body}"
        );
    }
    assert!(
        body.contains("ExitCode::FAILURE"),
        "this binary has one failing status and `defect` returns it:\n{body}"
    );
}

/// A refusal the consumer declaration caused does not name the grammar.
///
/// `headwater import` reads `.headwater/taxonomy.yml` through
/// `headwater_import::declared`, which is the file `refuse`'s own doc comment
/// names as its population. An `imports` entry that names no `at` is a fact
/// about that file alone, and no spelling of `headwater import` gets past it.
///
/// This is the ninth site. #455 named eight and this was not among them, but
/// #331's first Done-when bullet is a predicate over every call site of `fail`,
/// so a site left here is that bullet unmet. Found by a review of #460 rather
/// than by the reading that produced the eight.
///
/// This case was watched failing before the site moved, where the run wrote the
/// message and then ``headwater: run `headwater --help` for the grammar``.
#[test]
fn a_refusal_the_consumer_declaration_caused_does_not_name_the_grammar() {
    let root = Root::over("change", "import-declaration-no-grammar-pointer");
    let at = root.path(".headwater/taxonomy.yml");
    let mut text = std::fs::read_to_string(&at).expect("the declaration reads");
    text.push_str("\nimports:\n  upstream:\n    channel: stable\n");
    std::fs::write(&at, text).expect("the declaration writes");

    let ran = root.run(&["import"]);
    assert_eq!(
        ran.code,
        Some(1),
        "an import declaration this engine cannot read is refused:\n{}",
        ran.err
    );
    assert!(
        ran.err.contains("`imports.upstream` names no `at`"),
        "the refusal names the entry that is incomplete:\n{}",
        ran.err
    );
    assert!(
        !ran.err.contains("headwater --help"),
        "the consumer declaration is a fixed location this engine reads on every run, and no \
         command line reaches past what it says:\n{}",
        ran.err
    );
}

/// Every scalar `headwater infer` writes survives a load, whatever it holds.
///
/// The two `defect` sites in `infer` were reachable when they were written, and
/// a review reached both. A newline in `--owner` wrote a raw line break inside
/// a double-quoted scalar, and a `}` in a document's filename broke the
/// unquoted flow mapping the pairs were emitted as. In both cases the run
/// printed that neither the corpus nor the command line caused it, which was
/// false.
///
/// A third route was worse than either: a comma in a filename did not fail at
/// all. The flow mapping read `docs/spec/a,b.md` as the value `docs/spec/a`,
/// the run exited 0, and the lock declared debt against a document that does
/// not exist.
///
/// So this drives the three routes rather than the helper. `--write` is what
/// makes the case decisive: without it the payload is printed and never loaded,
/// and the load is the step that used to fail.
///
/// Windows refuses a `"` in a file name, so the quotation mark case runs on
/// Unix alone, and the brace and the comma run everywhere.
#[test]
fn a_payload_this_verb_writes_loads_whatever_a_path_or_an_owner_holds() {
    let root = Root::over("change", "infer-quotes-every-scalar");
    // The one case here that reaches the resolver, because `--write` resolves
    // before it writes and the lock it produces is this case's evidence.
    // `Root::over` copies the two declarations every other case needs, and a
    // resolution needs the sources behind them as well.
    copy(
        &repository().join(headwater_resolve::package::PACKAGES),
        &root.path(headwater_resolve::package::PACKAGES),
    );
    std::fs::copy(
        repository().join(".headwater/overlay.yml"),
        root.path(".headwater/overlay.yml"),
    )
    .expect("the overlay copies");
    for (label, name) in [
        ("a closing brace", "91-brace}here.md"),
        ("a comma", "91-comma,here.md"),
        ("a quotation mark", "91-quote\"here.md"),
    ]
    .into_iter()
    .filter(|(_, name)| cfg!(unix) || !name.contains('"'))
    {
        let from = root.path("docs/decisions/0001-the-warrant-a-person-set.md");
        let to = root.path(&format!("docs/decisions/{name}"));
        std::fs::copy(&from, &to).unwrap_or_else(|why| panic!("the {label} case copies: {why}"));
    }

    let ran = root.run(&[
        "infer",
        "--write",
        "--owner",
        "alice\nbob\r\tcarol",
        "--now",
        "2026-08-01",
    ]);
    assert!(
        !ran.err.contains("does not load"),
        "the payload loads back, so no scalar this run wrote broke it:\n{}",
        ran.err
    );
    assert!(
        !ran.err.contains("this is a defect in engine"),
        "no input reaches the defect helper, which is what makes that helper's population empty:\n{}",
        ran.err
    );
    assert_eq!(
        ran.code,
        Some(0),
        "the run completes:\n{}{}",
        ran.out,
        ran.err
    );

    let lock = std::fs::read_to_string(root.path(".headwater/taxonomy.lock"))
        .expect("the lock reads back");
    assert!(
        lock.contains("91-comma,here.md"),
        "a comma in a path used to truncate the value silently, and the lock declared debt \
         against a document that does not exist:\n{lock}"
    );
    assert!(
        lock.contains("91-brace}here.md"),
        "a closing brace in a path used to break the payload:\n{lock}"
    );

    // The fourth route, and the one repairing the other three exposed. The lock
    // writer escaped `\n` and `\t` and let a `\r` through raw, so `--write`
    // exited 0 and wrote a file the next command could not read. Nothing short
    // of reading it back says whether that is fixed.
    let read = root.run(&["check", "--no-cache", "--now", "2026-08-01"]);
    assert!(
        !read.err.contains("the lock cannot be read"),
        "the lock this run wrote loads again. A carriage return in an owner used to write a lock \
         no later command could read, with this run still exiting 0:\n{}",
        read.err
    );
    assert_eq!(
        read.code,
        Some(0),
        "and the corpus still checks over it:\n{}{}",
        read.out,
        read.err
    );
}

/// A discriminator stated on the command line reaches the terminal as a
/// refusal, and no document is written.
///
/// The library grain records this in the scaffolder's transcript. What only the
/// binary can say is the other three halves of it: the exit status a caller
/// scripts against, the one line on standard error, and the absence of a file.
/// Before [#338](https://github.com/headwater-ai/headwater/issues/338) this
/// command exited 0, printed nothing about the value it was handed, and left a
/// `design_spec` on the shelf.
///
/// The unnarrowed run beside it is the control. Without it a case could pass
/// because the fixture root refuses `headwater new` for some reason of its own,
/// and the flag would never be what the exit status measured.
#[test]
fn a_discriminator_stated_on_the_command_line_refuses_and_writes_nothing() {
    let root = Root::over("change", "facet-names-the-discriminator");

    let refused = root.run(&[
        "new",
        "design_spec",
        "--title",
        "A part the caller renamed",
        "--facet",
        "doc_type=review_record",
    ]);
    assert_eq!(
        refused.code,
        Some(1),
        "a value for the discriminator refuses:\n{}{}",
        refused.out,
        refused.err
    );
    assert!(
        refused.err.contains("review_record") && refused.err.contains("design_spec"),
        "the refusal names the value stated and the kind that decides it:\n{}",
        refused.err
    );
    assert!(
        !refused.out.contains("wrote"),
        "nothing is reported as written:\n{}",
        refused.out
    );
    let shelf = root.path("docs/spec");
    assert!(
        !shelf.exists(),
        "and nothing is on the shelf: {}",
        shelf.display()
    );

    // The control. The same command with no `--facet` writes the document, so
    // the exit status above is the flag and not the root.
    let wrote = root.run(&["new", "design_spec", "--title", "A part the caller renamed"]);
    assert_eq!(
        wrote.code,
        Some(0),
        "the same run with no stated facet writes:\n{}{}",
        wrote.out,
        wrote.err
    );
    let written = root.path("docs/spec/a-part-the-caller-renamed.md");
    let text = std::fs::read_to_string(&written).expect("the document reads");
    assert!(
        text.contains("doc_type: design_spec"),
        "and the discriminator it writes is the kind:\n{text}"
    );
}

/// The `--change` help names the header a manifest must open with, and a
/// manifest written from that help reads.
///
/// # The defect this holds
///
/// The help carried into #335 from the pre-clap parser described a manifest as
/// nothing but its `added` and `prior` lines. It said "Each line names one
/// document the change carries", and it never mentioned the
/// `headwater change 1` first line that
/// [`headwater_check::change::FORMAT`] requires. A caller who wrote the file
/// the help described was refused, and the sentence sat wrong across a parser
/// rewrite with every gate green, because no rule of this engine reads a
/// sentence about this engine.
///
/// # Why both halves are here
///
/// The string half alone would pass against a help that named the header and a
/// reader that stopped requiring it. The behavior half alone is
/// `a_change_the_flag_named_reaches_the_verdict_and_not_only_the_parser`
/// above, which writes the header and so never sees the refusal. The pair is
/// the claim: *the manifest the help describes is the manifest the verb
/// accepts*, and it is the shape #339 asks for over the 64 restored strings.
#[test]
fn the_change_help_names_the_header_a_manifest_must_open_with() {
    let help = outside_a_corpus("change-help", &["check", "--help"]);
    assert_eq!(
        help.code,
        Some(0),
        "`check --help` is a question rather than a mistake:\n{}{}",
        help.out,
        help.err
    );
    // The decision. This line fails against the string as #335 restored it.
    assert!(
        flattened(&help.out).contains("headwater change 1"),
        "the `--change` help names the header a manifest opens with:\n{}",
        help.out
    );

    // And the behavior the sentence now describes, both ways round.
    let root = Root::over("change", "change-help-header");
    let prior = fixtures().join("change-prior/0001-the-warrant-a-person-set.md");
    let body = format!(
        "prior\tdocs/decisions/0001-the-warrant-a-person-set.md\t{}\n",
        prior.display()
    );

    let headless = root.path("headless.txt");
    std::fs::write(&headless, &body).expect("the manifest writes");
    let refused = root.run(&[
        "check",
        "--no-cache",
        "--now",
        "2026-08-01",
        "--change",
        &headless.display().to_string(),
    ]);
    assert_eq!(
        refused.code,
        Some(1),
        "a manifest with no header is refused rather than read:\n{}{}",
        refused.out,
        refused.err
    );
    assert!(
        refused.err.contains("headwater change 1"),
        "and the refusal names the line that is missing:\n{}",
        refused.err
    );

    let headed = root.path("headed.txt");
    std::fs::write(
        &headed,
        format!("{}\n{body}", headwater_check::change::FORMAT),
    )
    .expect("the manifest writes");
    let read = root.run(&[
        "check",
        "--no-cache",
        "--now",
        "2026-08-01",
        "--change",
        &headed.display().to_string(),
    ]);
    assert_eq!(
        read.code,
        Some(0),
        "the same manifest under that header reads:\n{}{}",
        read.out,
        read.err
    );
    assert!(
        read.says("a change was read:"),
        "and the run read it:\n{}",
        read.out
    );
}

/// `route` never claims silence, because it is never silent.
///
/// # The defect this holds
///
/// The restored description said "It is silent when nothing matches." The verb
/// prints at least four lines and exits 0 on a task that matches no purpose,
/// and it does so deliberately:
/// `headwater_query::route` makes silence a *property of the pointer set*
/// rather than of the output, so that a caller can tell "no purpose answers
/// this" from "the corpus declares none". A caller reading the old help
/// learned the opposite and would have waited for output that a working run
/// already wrote.
///
/// The two halves are the same pair as the case above: the string must not
/// promise silence, and the verb must not be silent.
#[test]
fn route_promises_no_silence_and_is_never_silent() {
    let help = outside_a_corpus("route-help", &["route", "--help"]);
    assert_eq!(
        help.code,
        Some(0),
        "`route --help` is a question rather than a mistake:\n{}{}",
        help.out,
        help.err
    );
    // The decision. This line fails against the string as #335 restored it.
    assert!(
        !flattened(&help.out).contains("silent when nothing matches"),
        "the description does not promise a silence this verb never keeps:\n{}",
        help.out
    );

    let root = Root::over("change", "route-is-never-silent");
    let ran = root.run(&["route", "a task no purpose of this corpus answers"]);
    assert_eq!(
        ran.code,
        Some(0),
        "a route that matches nothing is a result rather than a mistake:\n{}{}",
        ran.out,
        ran.err
    );
    assert_eq!(
        ran.err, "",
        "and it writes nothing to standard error:\n{}",
        ran.err
    );
    assert!(
        ran.out.lines().count() >= 3,
        "a route that matches nothing still writes its report:\n{}",
        ran.out
    );
    assert!(
        ran.out.contains("no purpose") || ran.out.contains("declares no purpose"),
        "and it says which of the two reasons applies:\n{}",
        ran.out
    );
}

/// `check --format` states which target declares its loss inside the artifact,
/// and only SARIF does.
///
/// # The defect this holds
///
/// The restored help ended "Each names what it could not carry", which is
/// false of three of the four targets. `text` and `json` declare an empty loss
/// set, so there is nothing for them to name. `markdown` declares four losses
/// in `headwater_adapter::markdown::LOSS` and deliberately writes none of them
/// into the artifact, because a job summary is prose and "an artifact that
/// declared its own loss would be declaring it to a person who cannot act on
/// it". So a consumer who read the help and looked in the Markdown for the
/// loss set found none, and the sentence was a claim about the source read as
/// a claim about the output.
#[test]
fn only_the_sarif_artifact_declares_its_own_loss_set() {
    let help = outside_a_corpus("format-help", &["check", "--help"]);
    assert_eq!(help.code, Some(0), "{}{}", help.out, help.err);
    // The decision. This line fails against the string as #335 restored it.
    // The comparison is over the flattened help, because clap wraps a help
    // string across lines and a sentence read for its words is not there to
    // find in the laid-out form.
    assert!(
        !flattened(&help.out).contains("Each names what it could not carry"),
        "the help does not claim a loss set every target writes:\n{}",
        help.out
    );

    let root = Root::over("change", "loss-set-per-target");
    let mut carries = Vec::new();
    for target in ["text", "json", "sarif", "markdown"] {
        let ran = root.run(&[
            "check",
            "--no-cache",
            "--now",
            "2026-08-01",
            "--format",
            target,
        ]);
        assert_eq!(
            ran.code,
            Some(0),
            "`--format {target}` writes an artifact:\n{}{}",
            ran.out,
            ran.err
        );
        carries.push((target, ran.out.contains("loss_set")));
    }
    assert_eq!(
        carries,
        vec![
            ("text", false),
            ("json", false),
            ("sarif", true),
            ("markdown", false)
        ],
        "only the SARIF artifact carries its own loss set"
    );
}

/// `capture` pools readings across taxonomies, and its description says so.
///
/// # The defect this holds
///
/// The restored description ended "it never averages readings taken under two
/// taxonomies". It does. `main.rs` reads the distinct locks in the store, and
/// where there is more than one it prints the pooled fraction anyway and warns
/// that the number is not a trend. The description named the remedy that was
/// considered and rejected, so a reader learned the verb refuses a comparison
/// it in fact makes.
///
/// The store below carries two readings under two different locks, which is
/// the smallest input that separates the two arms.
#[test]
fn capture_pools_across_taxonomies_and_names_every_one() {
    let help = outside_a_corpus("capture-help", &["capture", "--help"]);
    assert_eq!(help.code, Some(0), "{}{}", help.out, help.err);
    // The decision. This line fails against the string as #335 restored it.
    assert!(
        !flattened(&help.out).contains("never averages readings taken under two taxonomies"),
        "the description does not claim a refusal this verb never makes:\n{}",
        help.out
    );

    let root = Root::over("change", "capture-pools-across-locks");
    let store = root.path(".headwater/capture-cost.jsonl");
    std::fs::write(
        &store,
        "{\"lock\":\"sha256:aaaa\",\"date\":\"2026-08-01\",\"kind\":\"decision\",\
         \"document\":\"docs/decisions/0001-the-warrant-a-person-set.md\",\"id\":\"DR-ONE\",\
         \"fields\":[4,5],\"sections\":[3,3],\"identifier\":[1,1],\"edge_halves\":[0,0]}\n\
         {\"lock\":\"sha256:bbbb\",\"date\":\"2026-08-02\",\"kind\":\"decision\",\
         \"document\":\"docs/decisions/0001-the-warrant-a-person-set.md\",\"id\":\"DR-TWO\",\
         \"fields\":[2,5],\"sections\":[3,3],\"identifier\":[1,1],\"edge_halves\":[0,0]}\n",
    )
    .expect("the store writes");

    let ran = root.run(&["capture"]);
    assert_eq!(
        ran.code,
        Some(0),
        "`capture` reads the store back:\n{}{}",
        ran.out,
        ran.err
    );
    assert!(
        ran.says("2 readings"),
        "it read both readings:\n{}",
        ran.out
    );
    // The behavior the corrected sentence describes: one fraction over both,
    // 4 + 2 supplied of 5 + 5 fields plus the sections and the identifiers.
    assert!(
        ran.says("14 of 18"),
        "it pools the two readings into one fraction:\n{}",
        ran.out
    );
    assert!(
        ran.says("2 taxonomies produced these readings"),
        "and it names the count of taxonomies it pooled across:\n{}",
        ran.out
    );
    // With the three-lock case below, two counts hold the sentence, so no
    // single literal can pass both (HW-OBL-0157).
    assert!(
        ran.says("across 2 denominators"),
        "and the denominators it states are the two it pooled:\n{}",
        ran.out
    );
    for lock in ["sha256:aaaa", "sha256:bbbb"] {
        assert!(ran.says(lock), "and it names {lock}:\n{}", ran.out);
    }
}

/// `capture` states the number of denominators it pooled across, not "two".
///
/// # The defect this holds
///
/// HW-OBL-0157: the arm for more than one lock bound the count and then wrote
/// the literal "across two denominators", so a store under 61 taxonomies said
/// "61 taxonomies produced these readings, so the aggregate above is across
/// two denominators". The case above uses two locks, where the literal and
/// the count agree, so it could not see the defect.
///
/// The first store carries four readings under three locks, two of them under
/// `sha256:aaaa`, so the count is of distinct locks and not of readings. The
/// second store carries two readings under one lock, which is the arm that
/// says the readings share a denominator.
#[test]
fn capture_states_the_count_of_denominators_it_pooled_across() {
    let reading = |lock: &str, date: &str, id: &str| {
        format!(
            "{{\"lock\":\"{lock}\",\"date\":\"{date}\",\"kind\":\"decision\",\
             \"document\":\"docs/decisions/0001-the-warrant-a-person-set.md\",\"id\":\"{id}\",\
             \"fields\":[4,5],\"sections\":[3,3],\"identifier\":[1,1],\"edge_halves\":[0,0]}}\n"
        )
    };

    let root = Root::over("change", "capture-states-its-denominators");
    std::fs::write(
        root.path(".headwater/capture-cost.jsonl"),
        [
            reading("sha256:aaaa", "2026-08-01", "DR-ONE"),
            reading("sha256:bbbb", "2026-08-02", "DR-TWO"),
            reading("sha256:cccc", "2026-08-03", "DR-THREE"),
            reading("sha256:aaaa", "2026-08-04", "DR-FOUR"),
        ]
        .concat(),
    )
    .expect("the store writes");
    let ran = root.run(&["capture"]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert!(
        ran.says("4 readings"),
        "it read every reading:\n{}",
        ran.out
    );
    assert!(
        ran.says("3 taxonomies produced these readings"),
        "it counts distinct locks, not readings:\n{}",
        ran.out
    );
    // The decision. This line fails against the literal "two".
    assert!(
        ran.says("across 3 denominators"),
        "it states the number of denominators it pooled across:\n{}",
        ran.out
    );
    assert!(
        !ran.out.contains("two denominators"),
        "it never says two when the count is three:\n{}",
        ran.out
    );
    for lock in ["sha256:aaaa", "sha256:bbbb", "sha256:cccc"] {
        assert!(ran.says(lock), "and it names {lock}:\n{}", ran.out);
    }

    let one = Root::over("change", "capture-shares-one-denominator");
    std::fs::write(
        one.path(".headwater/capture-cost.jsonl"),
        [
            reading("sha256:aaaa", "2026-08-01", "DR-ONE"),
            reading("sha256:aaaa", "2026-08-02", "DR-TWO"),
        ]
        .concat(),
    )
    .expect("the store writes");
    let ran = one.run(&["capture"]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert!(
        ran.says("every reading was taken under sha256:aaaa, so they share a denominator"),
        "two readings under one lock share its denominator:\n{}",
        ran.out
    );
    assert!(
        !ran.out.contains("taxonomies produced these readings"),
        "and one lock is not a pool across taxonomies:\n{}",
        ran.out
    );
}

/// **The decisive case for the `check-rule` resolver.** A rule identifier this
/// engine ships binds, and one it does not is refused by name.
///
/// It runs the binary rather than a function, and that is the whole point of
/// putting it in this file. `Resolvers::over(&corpus)` is called at 37 sites
/// under `engine/crates/*/tests/` and at one site in `main.rs`. A case built
/// through any of the 37 sees no check-rule resolver, so it reports that
/// `check_rule` names a resolver this run does not have, which is exactly what
/// the tree said before this resolver existed. Only a run of the binary
/// assembles the set the way a user does.
///
/// Both arms are asserted, and the second is what stops the first from passing
/// vacuously: a resolver that refused every string would also refuse the typo,
/// and a resolver that bound every string would bind it too.
#[test]
fn a_check_rule_this_engine_ships_is_an_edge_endpoint_and_a_typo_is_not() {
    let root = Root::over("check-rule-anchor", "check-rule-binds-and-refuses");
    let ran = root.run(&["check", "--no-cache", "--now", "2026-09-06"]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);

    // The binding arm. The report names the anchor kind, the identifier and
    // the resolver that owns it, so a reader can see which component answered.
    assert!(
        ran.says("check_rule `section.required.missing` via check-rule"),
        "a rule this engine ships is a bound target:\n{}",
        ran.out
    );

    // The refusal arm. The identifier is in the message, because the author is
    // looking at the line that spells it.
    assert!(
        ran.says("this engine implements no rule `no.such.rule`"),
        "a rule this engine does not ship is refused by name:\n{}",
        ran.out
    );
    // And it is refused rather than normalized into something that binds.
    assert!(
        !ran.says("check_rule `no.such.rule` via check-rule"),
        "nothing guessed a binding for it:\n{}",
        ran.out
    );

    // **The measured limit #411 left, closed here.** A bound anchor edge is a
    // target the graph reports, and `Adjacency::of` in `headwater_check::scope`
    // now admits it as a neighbour, so `relation.participation.overdue` sees
    // the `verified_by` edge onto `section.required.missing` and the
    // requirement reaches something. #855 is the measurement that corrected
    // the adjudication of #411, which predicted the opposite; this assertion
    // is what closes it.
    let overdue = root.run(&["check", "--no-cache", "--now", "2026-12-31"]);
    assert_eq!(overdue.code, Some(0), "{}{}", overdue.out, overdue.err);
    assert!(
        !overdue.says("`requirement-verified`: 116 days"),
        "a bound check-rule anchor now settles the participation expectation:\n{}",
        overdue.out
    );
}

/// `probe plan --delta` prints the delta the declaration parses, in every form
/// the plan accepts, so that `tools/probe/ablate.sh` reads it from here and
/// parses no YAML itself (#1472, verify round 3, finding 3).
///
/// The declaration is this repository's own, with the `components` block of
/// the campaign tier rewritten in the four forms a hand-written reader got
/// wrong: a comment after `components:`, a quoted key, a flow sequence with a
/// trailing comma, and a flow sequence over several lines with a comment
/// before its closing bracket. No corpus is loaded, so the root holds the
/// declaration alone.
#[test]
fn probe_plan_delta_prints_the_parsed_delta_of_each_arm() {
    let at = std::env::temp_dir().join(format!(
        "headwater-cli-wiring-{}-probe-delta",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    let root = Root { at };
    let declared = std::fs::read_to_string(repository().join(".headwater/probe.yml"))
        .expect("this repository declares its probes");
    let block = "    components:\n      no-hook: [.claude/settings.json]\n      no-skills: [.claude/skills]\n      no-claude-md: [CLAUDE.md]\n      mcp: [.mcp.json]\n";
    assert!(
        declared.contains(block),
        "the campaign tier's components block moved, so this case no longer rewrites it"
    );
    let awkward = "    components: # the component arms\n      \"no-hook\": [.claude/settings.json, ]\n      no-skills: [\n        .claude/skills, # every skill\n        .claude/commands # and every command\n      ]\n      no-claude-md: [CLAUDE.md]\n      mcp: [.mcp.json]\n";
    std::fs::write(
        root.path(".headwater/probe.yml"),
        declared.replace(block, awkward),
    )
    .expect("the declaration writes");

    let delta = |arm: &str| {
        root.run(&[
            "probe", "plan", "--tier", "campaign", "--arm", arm, "--delta",
        ])
    };

    let no_hook = delta("no-hook");
    assert_eq!(no_hook.code, Some(0), "{}{}", no_hook.out, no_hook.err);
    assert_eq!(no_hook.out, "- .claude/settings.json\n", "{}", no_hook.err);

    let no_skills = delta("no-skills");
    assert_eq!(
        no_skills.code,
        Some(0),
        "{}{}",
        no_skills.out,
        no_skills.err
    );
    assert_eq!(no_skills.out, "- .claude/skills\n- .claude/commands\n");

    let mcp = delta("mcp");
    assert_eq!(mcp.code, Some(0), "{}{}", mcp.out, mcp.err);
    assert_eq!(mcp.out, "+ .mcp.json\n", "an adding arm prints `+`");

    let present = delta("present");
    assert_eq!(present.code, Some(0), "{}{}", present.out, present.err);
    assert_eq!(
        present.out, "",
        "the present arm differs from itself by nothing"
    );

    let absent = delta("absent");
    assert_eq!(absent.code, Some(0), "{}{}", absent.out, absent.err);
    assert!(
        absent.out.lines().count() > 0 && absent.out.lines().all(|line| line.starts_with("- ")),
        "the absent arm prints its ablation as removed paths:\n{}",
        absent.out
    );

    // An arm the tier does not run is refused with status 1, because a
    // script that builds a tree from this output must not build one from
    // nothing. The plan itself refuses the same arm at status 0.
    let regression = root.run(&[
        "probe",
        "plan",
        "--tier",
        "regression",
        "--arm",
        "no-hook",
        "--delta",
    ]);
    assert_eq!(
        regression.code,
        Some(1),
        "{}{}",
        regression.out,
        regression.err
    );
    assert_eq!(regression.out, "", "a refused delta prints no path");
    assert!(
        regression.err.contains("does not run the `no-hook` arm"),
        "{}",
        regression.err
    );

    // `--delta` without `--arm` is a command-line error.
    let bare = root.run(&["probe", "plan", "--tier", "campaign", "--delta"]);
    assert_ne!(bare.code, Some(0), "{}{}", bare.out, bare.err);
}

/// `probe plan --scenario <n> --delta` prints the tree of one scenario of
/// the additive campaign against the present tree, from the committed
/// declaration and with no corpus, so that `tools/probe/ablate.sh` builds a
/// scenario from it (#1774). The hooks layer writes the `settings.json` that
/// `headwater init --harness` writes where it is held, and every scenario
/// removes each `tooling` path (#1872).
#[test]
fn probe_plan_scenario_delta_prints_what_a_scenario_holds() {
    let at = std::env::temp_dir().join(format!(
        "headwater-cli-wiring-{}-probe-scenario",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    let root = Root { at };
    std::fs::copy(
        repository().join(".headwater/probe.yml"),
        root.path(".headwater/probe.yml"),
    )
    .expect("the declaration copies");

    let four = root.run(&["probe", "plan", "--scenario", "4", "--delta"]);
    assert_eq!(four.code, Some(0), "{}{}", four.out, four.err);
    let lines: Vec<&str> = four.out.lines().collect();
    for line in [
        "= docs docs",
        "= hooks engine/crates/cli/harness/hooks/review.sh",
        "+ hooks .claude/settings.json",
        "- mcp .mcp.json",
        "- tooling CLAUDE.md",
        "- tooling .githooks",
    ] {
        assert!(
            lines.contains(&line),
            "scenario 4 prints `{line}`:\n{}",
            four.out
        );
    }
    assert!(
        lines
            .iter()
            .all(|line| line.starts_with("- ") || line.starts_with("= ") || line.starts_with("+ ")),
        "{}",
        four.out
    );

    let six = root.run(&["probe", "plan", "--scenario", "6", "--delta"]);
    assert_eq!(six.code, Some(0), "{}{}", six.out, six.err);
    let lines: Vec<&str> = six.out.lines().collect();
    for line in [
        "+ hooks .claude/settings.json",
        "+ mcp .mcp.json",
        "= skills .agents/skills",
        "- tooling CLAUDE.md",
        "- tooling AGENTS.md",
    ] {
        assert!(
            lines.contains(&line),
            "scenario 6 prints `{line}`:\n{}",
            six.out
        );
    }
    assert!(
        lines
            .iter()
            .filter(|line| line.starts_with("- "))
            .all(|line| line.starts_with("- tooling ")),
        "scenario 6 holds every layer and removes only the tooling:\n{}",
        six.out
    );

    let zero = root.run(&["probe", "plan", "--scenario", "0", "--delta"]);
    assert_eq!(zero.code, Some(0), "{}{}", zero.out, zero.err);
    assert!(
        zero.out.lines().count() > 0 && zero.out.lines().all(|line| line.starts_with("- ")),
        "plain code removes the path of every layer:\n{}",
        zero.out
    );

    // A scenario the declaration does not carry is refused with status 1 and
    // prints no path, because a script builds a tree from this output.
    let seven = root.run(&["probe", "plan", "--scenario", "7", "--delta"]);
    assert_eq!(seven.code, Some(1), "{}{}", seven.out, seven.err);
    assert_eq!(seven.out, "", "a refused delta prints no path");
    assert!(
        seven
            .err
            .contains("declares no scenario 7. It declares 0, 1, 2, 3, 4, 5, 6"),
        "{}",
        seven.err
    );

    // `--scenario` needs `--delta`, and it cannot be used with `--arm`.
    for words in [
        &["probe", "plan", "--scenario", "5"][..],
        &[
            "probe",
            "plan",
            "--tier",
            "campaign",
            "--arm",
            "no-hook",
            "--scenario",
            "5",
            "--delta",
        ][..],
        &[
            "probe",
            "plan",
            "--scenario",
            "5",
            "--instrument",
            "--delta",
        ][..],
    ] {
        let refused = root.run(words);
        assert_eq!(
            refused.code,
            Some(1),
            "{words:?}: {}{}",
            refused.out,
            refused.err
        );
        assert_eq!(refused.out, "", "{words:?}");
    }
}

/// `probe plan --instrument` prints the `instrument` sequence the declaration
/// parses, one path per line, in every form the engine accepts, so that
/// `tools/probe/ablate.sh` reads it from here and parses no YAML itself
/// (#1472, clause 8). A hand-written reader matched a block sequence at two
/// spaces alone, so a block at four spaces printed nothing and every arm then
/// kept the answer key.
#[test]
fn probe_plan_instrument_prints_the_parsed_instrument() {
    let at = std::env::temp_dir().join(format!(
        "headwater-cli-wiring-{}-probe-instrument",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    let root = Root { at };
    let declared = std::fs::read_to_string(repository().join(".headwater/probe.yml"))
        .expect("this repository declares its probes");
    let block = "instrument:\n  - docs/probes\n  - docs/probe-runs\n  - docs/probe-results\n  - .headwater/export.json\n  - .claude/rules\n";
    assert!(
        declared.contains(block),
        "the instrument block moved, so this case no longer rewrites it"
    );
    let expected =
        "docs/probes\ndocs/probe-runs\ndocs/probe-results\n.headwater/export.json\n.claude/rules\n";
    for (form, written) in [
        ("block", block.to_string()),
        (
            "four-space block",
            "instrument:\n    - docs/probes\n    - docs/probe-runs\n    - docs/probe-results\n    - .headwater/export.json\n    - .claude/rules\n"
                .to_string(),
        ),
        (
            "flow",
            "instrument: [docs/probes, \"docs/probe-runs\", docs/probe-results, .headwater/export.json, .claude/rules] # the answer key\n"
                .to_string(),
        ),
    ] {
        std::fs::write(
            root.path(".headwater/probe.yml"),
            declared.replace(block, &written),
        )
        .expect("the declaration writes");
        let printed = root.run(&["probe", "plan", "--instrument"]);
        assert_eq!(
            printed.code,
            Some(0),
            "{form}: {}{}",
            printed.out,
            printed.err
        );
        assert_eq!(printed.out, expected, "{form}: {}", printed.err);
    }

    // An unsafe entry is refused at status 1 and prints no path, because a
    // script removes each printed path with `rm -rf`.
    std::fs::write(
        root.path(".headwater/probe.yml"),
        declared.replace(block, "instrument:\n  - docs/probes\n  - ../outside\n"),
    )
    .expect("the declaration writes");
    let unsafe_entry = root.run(&["probe", "plan", "--instrument"]);
    assert_eq!(
        unsafe_entry.code,
        Some(1),
        "{}{}",
        unsafe_entry.out,
        unsafe_entry.err
    );
    assert_eq!(unsafe_entry.out, "", "a refused instrument prints no path");

    // `--instrument` and `--delta` are two outputs, and one run prints one.
    std::fs::write(root.path(".headwater/probe.yml"), &declared).expect("the declaration writes");
    let both = root.run(&[
        "probe",
        "plan",
        "--tier",
        "campaign",
        "--arm",
        "absent",
        "--delta",
        "--instrument",
    ]);
    assert_ne!(both.code, Some(0), "{}{}", both.out, both.err);
}

/// `probe plan --folds` and `probe plan --answer-keys <probe>` print the two
/// lists `tools/probe/seal.sh` reads, one path per line, in every form the
/// engine accepts, so that the seal parses no YAML itself (#1472, clause 8).
/// Its hand-written readers took a two-space block of folds and a flow
/// sequence of keys alone. A block of keys printed nothing, so the seal kept
/// the key in every arm.
#[test]
fn probe_plan_folds_and_answer_keys_print_the_parsed_lists() {
    let at = std::env::temp_dir().join(format!(
        "headwater-cli-wiring-{}-probe-folds-keys",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    let root = Root { at };
    let declared = std::fs::read_to_string(repository().join(".headwater/probe.yml"))
        .expect("this repository declares its probes");
    let start = declared
        .find("\nfolds:\n")
        .expect("this repository declares its folds")
        + 1;
    let end = start
        + declared[start..]
            .find("\n\n")
            .expect("the folds block ends at a blank line")
        + 1;
    let block = &declared[start..end];
    let expected: String = block
        .lines()
        .skip(1)
        .map(|line| format!("{}\n", line.trim_start_matches("  - ")))
        .collect();
    assert!(expected.contains(".headwater/probe.yml\n"), "{expected}");
    let four_space: String = block
        .lines()
        .map(|line| match line.strip_prefix("  - ") {
            Some(path) => format!("    - {path}\n"),
            None => format!("{line}\n"),
        })
        .collect();
    let flow = format!(
        "folds: [{}] # the folds\n",
        expected.lines().collect::<Vec<_>>().join(", ")
    );
    for (form, written) in [
        ("block", block.to_string()),
        ("four-space block", four_space),
        ("flow", flow),
    ] {
        std::fs::write(
            root.path(".headwater/probe.yml"),
            declared.replace(block, &written),
        )
        .expect("the declaration writes");
        let printed = root.run(&["probe", "plan", "--folds"]);
        assert_eq!(
            printed.code,
            Some(0),
            "{form}: {}{}",
            printed.out,
            printed.err
        );
        assert_eq!(printed.out, expected, "{form}: {}", printed.err);
    }

    // The answer keys, in the same three forms. A probe that declares no key
    // prints nothing and exits 0.
    let keys_at = declared
        .find("\nanswer_keys:\n")
        .expect("this repository declares answer keys")
        + 1;
    let keys_end = keys_at
        + declared[keys_at..]
            .find("\n\n")
            .expect("the answer keys end at a blank line")
        + 1;
    let keys = &declared[keys_at..keys_end];
    let probe = "PROBE-FIX-keyed";
    for (form, written) in [
        (
            "block",
            format!("answer_keys:\n  {probe}:\n  - docs/a.md\n  - docs/b.md\n"),
        ),
        (
            "four-space block",
            format!("answer_keys:\n    {probe}:\n        - docs/a.md\n        - docs/b.md\n"),
        ),
        (
            "flow",
            format!("answer_keys:\n  {probe}: [docs/a.md, \"docs/b.md\"] # the keys\n"),
        ),
    ] {
        std::fs::write(
            root.path(".headwater/probe.yml"),
            declared.replace(keys, &written),
        )
        .expect("the declaration writes");
        let printed = root.run(&["probe", "plan", "--answer-keys", probe]);
        assert_eq!(
            printed.code,
            Some(0),
            "{form}: {}{}",
            printed.out,
            printed.err
        );
        assert_eq!(
            printed.out, "docs/a.md\ndocs/b.md\n",
            "{form}: {}",
            printed.err
        );
        let none = root.run(&["probe", "plan", "--answer-keys", "PROBE-FIX-unkeyed"]);
        assert_eq!(none.code, Some(0), "{form}: {}{}", none.out, none.err);
        assert_eq!(none.out, "", "{form}: a probe with no key prints nothing");
        // A prefix of a declared probe is a probe with no key, so the seal
        // never removes the key of another probe.
        let prefix = root.run(&["probe", "plan", "--answer-keys", "PROBE-FIX-key"]);
        assert_eq!(prefix.code, Some(0), "{form}: {}{}", prefix.out, prefix.err);
        assert_eq!(prefix.out, "", "{form}: a prefix of a probe matches no key");
    }

    // An unsafe entry in either list refuses the whole declaration at status
    // 1, and neither flag prints a path, because the seal removes each key
    // with `rm`.
    for (list, written) in [
        (
            "folds",
            declared.replace(block, "folds:\n  - tools/x.spec\n  - ../outside\n"),
        ),
        (
            "answer keys",
            declared.replace(
                keys,
                &format!("answer_keys:\n  {probe}: [docs/a.md, ../outside]\n"),
            ),
        ),
    ] {
        std::fs::write(root.path(".headwater/probe.yml"), written).expect("the declaration writes");
        for flags in [vec!["--folds"], vec!["--answer-keys", probe]] {
            let mut args = vec!["probe", "plan"];
            args.extend(flags.iter().copied());
            let refused = root.run(&args);
            assert_eq!(
                refused.code,
                Some(1),
                "{list} {flags:?}: {}{}",
                refused.out,
                refused.err
            );
            assert_eq!(
                refused.out, "",
                "{list} {flags:?}: a refused declaration prints no path"
            );
        }
    }

    // Each of the four printing flags is one output, and one run prints one.
    std::fs::write(root.path(".headwater/probe.yml"), &declared).expect("the declaration writes");
    for pair in [
        ["--folds", "--instrument"],
        ["--folds", "--delta"],
        ["--answer-keys", "--instrument"],
        ["--answer-keys", "--delta"],
        ["--answer-keys", "--folds"],
    ] {
        let mut args = vec!["probe", "plan", "--tier", "campaign", "--arm", "absent"];
        for flag in pair {
            args.push(flag);
            if flag == "--answer-keys" {
                args.push(probe);
            }
        }
        let both = root.run(&args);
        assert_ne!(both.code, Some(0), "{pair:?}: {}{}", both.out, both.err);
        assert_eq!(both.out, "", "{pair:?}");
    }
}

/// `probe plan --oracles` prints each declared command oracle as tab-separated
/// lines, so that `tools/probe/probe-transform.sh` and `tools/probe/campaign.sh`
/// parse no YAML (#1834). A declaration with none prints nothing, an unsafe one
/// prints nothing and exits 1, and the flag refuses a second list beside it.
#[test]
fn probe_plan_oracles_print_the_parsed_declaration() {
    let at = std::env::temp_dir().join(format!(
        "headwater-cli-wiring-{}-probe-oracles",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".headwater")).expect("the declaration directory is there");
    let root = Root { at };
    let tiers = "tiers:\n  regression:\n    budget_cents: 2000\n    session_cost_cents: 25\n    \
                 repetitions: 1\n    arms: [present]\n";
    let oracles = "oracles:\n  unit-tests:\n    paths: [src/**, tests/*.rs]\n    command: cargo \
                   test --test hidden -- --nocapture\n    parser: cargo-test\n    holds: \
                   [tests/hidden.rs]\n  site:\n    paths: [site/**]\n    command: sh \
                   tools/site/refresh.sh --check\n    parser: exit\n";
    std::fs::write(
        root.path(".headwater/probe.yml"),
        format!("{oracles}{tiers}"),
    )
    .expect("the declaration writes");
    let printed = root.run(&["probe", "plan", "--oracles"]);
    assert_eq!(printed.code, Some(0), "{}{}", printed.out, printed.err);
    assert_eq!(
        printed.out,
        "unit-tests\tparser\tcargo-test\n\
         unit-tests\tcommand\tcargo test --test hidden -- --nocapture\n\
         unit-tests\tpath\tsrc/**\n\
         unit-tests\tpath\ttests/*.rs\n\
         unit-tests\thold\ttests/hidden.rs\n\
         site\tparser\texit\n\
         site\tcommand\tsh tools/site/refresh.sh --check\n\
         site\tpath\tsite/**\n",
        "{}",
        printed.err
    );

    std::fs::write(root.path(".headwater/probe.yml"), tiers).expect("the declaration writes");
    let none = root.run(&["probe", "plan", "--oracles"]);
    assert_eq!(none.code, Some(0), "{}", none.err);
    assert_eq!(none.out, "");

    std::fs::write(
        root.path(".headwater/probe.yml"),
        format!("{}{tiers}", oracles.replace("[site/**]", "[../site]")),
    )
    .expect("the declaration writes");
    let unsafe_path = root.run(&["probe", "plan", "--oracles"]);
    assert_eq!(unsafe_path.code, Some(1), "{}", unsafe_path.err);
    assert_eq!(unsafe_path.out, "");
    assert!(unsafe_path.err.contains("../site"), "{}", unsafe_path.err);

    for other in ["--folds", "--instrument"] {
        let both = root.run(&["probe", "plan", "--oracles", other]);
        assert_ne!(both.code, Some(0), "{other}: {}{}", both.out, both.err);
        assert_eq!(both.out, "", "{other}");
    }
}

/// One invocation of the binary over `root`, for the cases below that need two
/// roots: a publisher and a consumer. [`Root::run`] names the one fixture root
/// it was made over, and these cases hold no fixture corpus.
fn run_at(root: &Path, arguments: &[&str]) -> Ran {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Publish the smallest package `taxonomy publish` takes, `acme/x`, into
/// `<scratch>/artifact`, and return the digest it printed.
///
/// `doctrine` is the `contents.doctrine` value the manifest declares, with
/// prose planted at that path, or `None` for a manifest that declares none.
fn publish_acme_x(scratch: &Path, doctrine: Option<&str>) -> String {
    let package = scratch.join("publisher/.headwater/packages/acme-x");
    std::fs::create_dir_all(&package).expect("the package directory is made");
    let mut manifest =
        String::from("package: acme/x\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n");
    if let Some(at) = doctrine {
        manifest.push_str(&format!("  doctrine: {at}\n"));
        std::fs::create_dir_all(package.join(at)).expect("the doctrine directory is made");
        std::fs::write(package.join(at).join("method.md"), "# Method\n\nWhy.\n")
            .expect("the prose writes");
    }
    std::fs::write(package.join("package.yml"), manifest).expect("the manifest writes");
    std::fs::write(
        package.join("taxonomy.yml"),
        "taxonomy: acme/x\nversion: 1.0.0\npurposes:\n  rationale: {intent: explain why a choice was made}\nkinds:\n  memo: {purpose: rationale}\nshelves:\n  memos: {path: docs/memos/**, homogeneous: true, kind: memo}\n",
    )
    .expect("the taxonomy source writes");

    let artifact = scratch.join("artifact");
    let published = run_at(
        &scratch.join("publisher"),
        &[
            "taxonomy",
            "publish",
            "--from",
            package.to_str().expect("the path is UTF-8"),
            "--out",
            artifact.to_str().expect("the path is UTF-8"),
        ],
    );
    assert_eq!(
        published.code,
        Some(0),
        "{}{}",
        published.out,
        published.err
    );
    published
        .out
        .lines()
        .find_map(|line| line.trim().strip_prefix("digest "))
        .unwrap_or_else(|| panic!("publish printed no digest: {}", published.out))
        .to_string()
}

/// `taxonomy vendor` names the doctrine directory the artifact declares, under
/// the directory it installed into, and names none where none is declared
/// (HW-OBL-0132, #1494).
///
/// Until #1494 the CLI re-derived the installed directory by flattening the
/// package name a second time, and read the declared path back off the
/// installed manifest with `.ok()`. A read that failed there printed no
/// doctrine line, exited 0, and no test noticed. Both values now travel out of
/// `package::vendor` in `Vendored`, so the line is printed from what the run
/// that installed the package held, and this case holds the line itself.
///
/// The declared directory is two segments deep and the name is scoped, so a
/// reporter that guessed `doctrine/` or kept the `/` in `acme/x` prints a line
/// this case refuses.
#[test]
fn taxonomy_vendor_reports_the_doctrine_directory_the_artifact_declares() {
    for (label, doctrine) in [("with", Some("prose/method")), ("without", None)] {
        let scratch = out_dir(&format!("vendor-doctrine-{label}"));
        let digest = publish_acme_x(&scratch, doctrine);
        let consumer = scratch.join("consumer");
        std::fs::create_dir_all(&consumer).expect("the consumer root is made");
        let artifact = scratch.join("artifact");

        let vendored = run_at(
            &consumer,
            &[
                "taxonomy",
                "vendor",
                artifact.to_str().expect("the path is UTF-8"),
                "--expect",
                &digest,
            ],
        );
        assert_eq!(
            vendored.code,
            Some(0),
            "{label}: {}{}",
            vendored.out,
            vendored.err
        );
        assert!(
            vendored.says("vendored acme/x 1.0.0"),
            "{label}: {}",
            vendored.out
        );
        let lines: Vec<&str> = vendored
            .out
            .lines()
            .filter(|line| line.contains("doctrine at"))
            .collect();
        match doctrine {
            Some(_) => {
                assert_eq!(
                    lines,
                    ["  doctrine at .headwater/packages/acme-x/prose/method"],
                    "{}",
                    vendored.out
                );
                assert!(
                    consumer
                        .join(".headwater/packages/acme-x/prose/method/method.md")
                        .is_file(),
                    "the line names a directory that did not arrive"
                );
            }
            None => assert!(lines.is_empty(), "{}", vendored.out),
        }
    }
}

/// `probe record` composes the plan that lets a transcript whose lock moved be
/// read over this tree, and hands its selection to the intake (#1292, #1494).
///
/// The committed transcript of `probe-stale` names a lock that is not the lock
/// of any tree, and its read set is the one this tree composes. So the intake
/// reads it, but only where the caller read `.headwater/probe.yml`, composed a
/// plan and handed `Tree::selected` the selection. The verb exits 0 whatever it
/// decided, because a record is a probe result and never a gate. A binary that
/// read the declaration from the wrong path, or passed `selected: None`, refused
/// the transcript with the same exit code, and nothing but this case noticed.
///
/// The contrast is the corpus with no budget declaration. There the verb has no
/// plan, so it refuses the transcript as it did before #1292, and the refusal
/// names that no read set was composed.
#[test]
fn probe_record_reads_a_moved_lock_transcript_through_the_plan_it_composed() {
    let root = Root::over("probe-stale", "record-composes-the-plan");
    let committed = root
        .path("docs/probe-runs/first-regression.md")
        .display()
        .to_string();

    let read = root.run(&["probe", "record", &committed]);
    assert_eq!(read.code, Some(0), "{}{}", read.out, read.err);
    assert!(
        read.says(
            "The read set of its probes is the one this tree composes, so the move reaches no \
             document a verdict reads, and the transcript is read over this tree."
        ),
        "the verb did not hand the intake the selection its plan composed:\n{}",
        read.out
    );
    assert!(
        read.says("2 events over 2 of the 2 probes this corpus declares"),
        "{}",
        read.out
    );

    std::fs::remove_file(root.path(".headwater/probe.yml")).expect("the declaration is removed");
    let refused = root.run(&["probe", "record", &committed]);
    assert_eq!(refused.code, Some(0), "{}{}", refused.out, refused.err);
    assert!(
        refused
            .says("no read set was composed over its probes to show that the move left them alone"),
        "with no budget declaration there is no plan, and the moved lock refuses the file:\n{}",
        refused.out
    );
}

/// `probe grade` grades a run planned over part of the selection against that
/// part, the way `generate` grades it (#980, #1494).
///
/// The binary composes the plan, and then for each transcript it asks
/// `grade::narrowed` for the part the run was planned over and grades against
/// that part where there is one. A binary that skipped the narrowing graded
/// such a run against the whole selection and exited 0, as a grade always does.
///
/// The transcript here is the committed one with the events of one probe
/// removed, and its `selection` set to the digest that `probe plan --exclude`
/// prints for the other probe alone. So its recorded selection is the digest of
/// the part its events name, and the grade is over one probe of one.
#[test]
fn probe_grade_grades_a_part_planned_run_against_the_part() {
    let root = Root::over("probe-stale", "grade-narrows-to-the-part");
    let other = "HW-PROBE-the-session-reads-the-other-document";
    let planned = root.run(&["probe", "plan", "--exclude", other]);
    assert_eq!(planned.code, Some(0), "{}{}", planned.out, planned.err);
    let part = planned
        .out
        .lines()
        .find_map(|line| line.strip_prefix("selection: "))
        .expect("the plan prints the digest of its selection")
        .to_string();
    assert!(part.starts_with("sha256:"), "{}", planned.out);

    let source = std::fs::read_to_string(root.path("docs/probe-runs/first-regression.md"))
        .expect("the committed transcript reads");
    let at = source
        .find("selection: sha256:")
        .expect("the fixture names its selection");
    let end = at + "selection: ".len() + "sha256:".len() + 64;
    let mut transcript = format!("{}selection: {part}{}", &source[..at], &source[end..]);
    let event = transcript
        .find(&format!("- probe: {other}"))
        .expect("the fixture names the other probe in its events");
    let close = event
        + transcript[event..]
            .find("```")
            .expect("the events block closes");
    transcript.replace_range(event..close, "");
    let path = root.path("part.md");
    std::fs::write(&path, transcript).expect("the part transcript writes");

    let graded = root.run(&["probe", "grade", &path.display().to_string()]);
    assert_eq!(graded.code, Some(0), "{}{}", graded.out, graded.err);
    assert!(
        graded
            .out
            .lines()
            .next()
            .is_some_and(|first| first.starts_with("Graded by grader ")),
        "the part transcript grades:\n{}",
        graded.out
    );
    assert!(
        !graded.says(other),
        "a run planned over one probe names no verdict for the probe it did not plan:\n{}",
        graded.out
    );
    assert!(
        graded.says("0 of 1 graded sessions satisfied their expectation"),
        "the rate is over the part the run was planned over:\n{}",
        graded.out
    );
}

/// `mcp` offers the two write tools under `--write` and only there (#1494).
///
/// The binary maps the flag onto `Server::writing`: `None` without it, and the
/// two closures that scaffold and fix with it. The query crate holds what a
/// server does with each value. What no test held is the mapping, and both of
/// its wrong forms exit 0: a server that dropped the closures under `--write`
/// refuses every write over the protocol, and a server that kept them without
/// the flag writes into a working tree that nobody opened to writes.
#[test]
fn mcp_offers_the_write_tools_under_write_and_only_there() {
    use std::io::Write;
    let root = Root::over("probe-stale", "mcp-write-flag");
    let listed = |write: bool| -> String {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        command.arg("mcp");
        if write {
            command.arg("--write");
        }
        let mut child = command
            .args(["--now", "2026-11-20", "--root"])
            .arg(&root.at)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("the binary runs");
        let mut input = child.stdin.take().expect("the standard input is piped");
        input
            .write_all(
                b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n\
                  {\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n",
            )
            .expect("the requests write");
        drop(input);
        let output = child.wait_with_output().expect("the server ends");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .find(|line| line.contains("\"id\":2"))
            .expect("the server answers the tool list")
            .to_string()
    };

    let read_only = listed(false);
    assert!(read_only.contains("\"name\":\"check\""), "{read_only}");
    for tool in ["new", "fix"] {
        assert!(
            !read_only.contains(&format!("\"name\":\"{tool}\"")),
            "without `--write` the server offers no `{tool}` tool: {read_only}"
        );
    }

    let writing = listed(true);
    for tool in ["new", "fix"] {
        assert!(
            writing.contains(&format!("\"name\":\"{tool}\"")),
            "under `--write` the server offers the `{tool}` tool: {writing}"
        );
    }
}

/// `infer` dates the debt it proposes ninety days past the run's clock where
/// no `--until` is given, and on the given date where one is (#1494).
///
/// The binary makes this choice itself, out of `DEFAULT_WINDOW`, before the
/// adoption crate sees a date. Both wrong forms exit 0 with a proposal that
/// reads as well formed: a window that moved, and a `--until` that the default
/// overrode. `docs/interfaces/headwater-infer.md` states the window.
#[test]
fn infer_dates_its_debt_ninety_days_out_unless_until_names_a_date() {
    let root = Root::over("probe-stale", "infer-default-window");

    let defaulted = root.run(&["infer", "--owner", "a test", "--now", "2026-01-01"]);
    assert_eq!(
        defaulted.code,
        Some(0),
        "{}{}",
        defaulted.out,
        defaulted.err
    );
    assert!(
        defaulted.says(", expiring 2026-04-01"),
        "the default window is ninety days from the run's clock:\n{}",
        defaulted.out
    );
    assert!(defaulted.says("until: 2026-04-01"), "{}", defaulted.out);

    let named = root.run(&[
        "infer",
        "--owner",
        "a test",
        "--now",
        "2026-01-01",
        "--until",
        "2026-02-02",
    ]);
    assert_eq!(named.code, Some(0), "{}{}", named.out, named.err);
    assert!(
        named.says(", expiring 2026-02-02") && !named.says("2026-04-01"),
        "a named `--until` is the date, and the default does not apply:\n{}",
        named.out
    );
}
