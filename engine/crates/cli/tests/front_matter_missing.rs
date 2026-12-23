// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of a file that a shelf claims and that has no
//! front matter, with and without a control that names
//! `census.front_matter.missing` (#1737, the adopter's R23).
//!
//! # The defect this target exists for
//!
//! A file on a shelf with no `---` block is a census row, `untyped`, and no
//! rule named it, so a corpus whose only defect was such a file passed a
//! strict run. `census.document.untyped` reads only a path that no shelf
//! claims, and `census.entry.unread` reads only a block the census could not
//! read. The rule is off by default, because a corpus in migration holds such
//! files on purpose. It runs only where a control of the lock names it
//! (HW-DR-0148), and the posture of that control decides whether its warning
//! blocks.
//!
//! # Why these cases drive the binary
//!
//! On `document_untyped.rs`'s terms: only a run of the binary proves that an
//! overlay control turns the rule on and that the census rows reach it.

use crate::common;

use std::path::PathBuf;

const RULE: &str = "census.front_matter.missing";
const UNTYPED: &str = "census.document.untyped";

/// The control an adopter adds to turn `rule` on, with the posture left to
/// the case. `OB-COV-1` is an obligation the standard package declares.
fn control(name: &str, rule: &str, posture: &str) -> String {
    format!(
        "  controls.{name}:\n    mechanism: check:{rule}\n    discharges: [OB-COV-1]\n    \
         trigger: pull_request\n    posture: {posture}\n    acts: detective\n"
    )
}

fn this_rule(posture: &str) -> String {
    control("CT-COV-MISSING", RULE, posture)
}

/// The version of headwater/standard this repository vendors, read from its
/// own consumer declaration, so the scratch corpus pins what is on disk.
fn vendored_version() -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the consumer declaration reads");
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the declaration pins a version")
        .to_string()
}

/// One decision on the decisions shelf, typed, so that it raises nothing.
const TYPED: &str = "---\nid: ACME-DR-0001\ntitle: A decision that is typed\nstatus: \
    current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision on a \
    shelf, which types it.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
    evidence_basis: unevidenced\n---\n\n# A decision that is typed\n\n## Context\n\nA \
    fixture.\n\n## Decision\n\nIt is typed.\n\n## Consequences\n\nThe check reads it.\n";

/// The file of the defect: on the decisions shelf, with no front matter.
const PLAIN: &str = "docs/corpus/decisions/0002-plain.md";

/// A file under the corpus root that no shelf claims, with no front matter.
/// It is `census.document.untyped`'s row and never this rule's.
const README: &str = "docs/corpus/README.md";

struct Root {
    at: PathBuf,
}

impl Root {
    /// The corpus, with `add` appended to the overlay's `add` block and
    /// `corpus` appended to the consumer declaration's `corpus` block.
    fn new(label: &str, add: &str, corpus: &str) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-front-matter-missing-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        copy(
            &common::repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let root = Root { at };
        root.write(
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {}\n  bundles: []\n  \
                 overlay: .headwater/overlay.yml\ncorpus:\n  root: docs/corpus\n{corpus}",
                vendored_version()
            ),
        );
        root.write(
            ".headwater/overlay.yml",
            &format!(
                "namespace: ACME\nadd:\n{add}  shelves.placeholder:\n    title: Placeholder\n    \
                 path: docs/corpus/placeholder/**\n    homogeneous: true\n    kind: \
                 decision\noverride:\n  shelves.decisions.path: docs/corpus/decisions/**\n"
            ),
        );
        root.write(PLAIN, "# Plain\n\nThis file has no front matter.\n");
        root.write(README, "# Corpus\n\nThis file has no front matter.\n");
        root.write(
            "docs/corpus/decisions/0001-a-decision-that-is-typed.md",
            TYPED,
        );
        root.write(
            ".headwater/ids/decision_id/ACME-DR-0001",
            "docs/corpus/decisions/0001-a-decision-that-is-typed.md\n",
        );
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the scratch corpus resolves\n{resolved:?}"
        );
        root
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"));
        common::fence(&mut command, &self.at);
        let output = command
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

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// The `<path>:<line>:<column> <severity>` line of each finding of
    /// `rule` in a text report, which `Finding::render` writes one line above
    /// the rule.
    fn of(&self, rule: &str) -> Vec<String> {
        let lines: Vec<&str> = self.out.lines().collect();
        lines
            .windows(2)
            .filter(|pair| {
                let line = pair[1].trim_start();
                line.starts_with(&format!("{rule} (")) || line.starts_with(&format!("{rule}: "))
            })
            .map(|pair| pair[0].trim().to_string())
            .collect()
    }

    /// The text report with every run of whitespace made one space, so that
    /// a message the report wraps compares as one sentence.
    fn words(&self) -> String {
        self.out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Whether the report counts an instance of `rule`.
    fn instantiates(&self, rule: &str) -> bool {
        self.out
            .lines()
            .any(|line| line.trim_start().ends_with(&format!("instances of {rule}")))
    }
}

fn copy(from: &std::path::Path, to: &std::path::Path) {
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

/// The decisive case. With a blocking control that names the rule, a shelf
/// file with no front matter beside one typed decision fails a strict run
/// with one warning, whose message is the census row's sentence. With no
/// control, the same tree makes no instance of the rule, raises nothing and
/// passes.
#[test]
fn a_shelf_file_with_no_front_matter_fails_strict_when_a_control_names_the_rule() {
    let on = Root::new("on", &this_rule("blocking"), "");
    let checked = on.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec![format!("{PLAIN}:1:1 ▲ warn")],
        "one warning at the shelf file\n{}{}",
        checked.out,
        checked.err
    );
    // The message is the census row's sentence, owed facets and all. The
    // text report wraps it, so the words are compared with the wrapping
    // undone.
    assert!(
        checked.words().contains(&format!(
            "{RULE} (OB-COV-1): no front matter, so nobody has typed this file. It sits on \
             the `decisions` shelf, which types every file `decision`. Type it in place: open \
             it with a `---` block that gives `status`, `status_since`, `summary` and \
             `last_verified`."
        )),
        "the message is the census row's sentence\n{}",
        checked.out
    );
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert!(
        checked
            .out
            .contains(&format!("{RULE} blocked by CT-COV-MISSING")),
        "{}",
        checked.out
    );

    let off = Root::new("off", "", "");
    let checked = off.run(&["check", "--strict"]);
    assert!(checked.of(RULE).is_empty(), "{}", checked.out);
    assert!(
        !checked.instantiates(RULE),
        "no instance where no control names the rule\n{}",
        checked.out
    );
    assert!(
        checked
            .out
            .contains("every rule this engine carries reaches one obligation"),
        "an opt-in rule that no control names is not reported as unbound\n{}",
        checked.out
    );
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// An advisory control reports the same warning and does not fail the strict
/// run.
#[test]
fn an_advisory_control_reports_without_failing_strict() {
    let root = Root::new("advisory", &this_rule("advisory"), "");
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec![format!("{PLAIN}:1:1 ▲ warn")],
        "{}",
        checked.out
    );
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// A file named under `corpus.exclude` is untyped on purpose, so the rule
/// leaves it alone and the strict run passes.
#[test]
fn an_excluded_file_is_not_reported() {
    let root = Root::new(
        "exclude",
        &this_rule("blocking"),
        &format!("  exclude:\n    - path: {PLAIN}\n      reason: untyped on purpose\n"),
    );
    let checked = root.run(&["check", "--strict"]);
    assert!(checked.of(RULE).is_empty(), "{}", checked.out);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// The neighbor rule disagrees on one input. With both controls on, the file
/// no shelf claims is `census.document.untyped` alone, and the shelf file is
/// this rule alone: one finding each, and no file reported twice.
#[test]
fn a_path_on_no_shelf_is_the_neighbor_rule_and_a_shelf_file_is_this_one() {
    let both = format!(
        "{}{}",
        this_rule("blocking"),
        control("CT-COV-UNTYPED", UNTYPED, "blocking")
    );
    let root = Root::new("neighbor", &both, "");
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec![format!("{PLAIN}:1:1 ▲ warn")],
        "{}",
        checked.out
    );
    assert_eq!(
        checked.of(UNTYPED),
        vec![format!("{README}:1:1 ▲ warn")],
        "{}",
        checked.out
    );
}

/// A warm run. The added file has no front matter, so it carries no document
/// and its row is in no read set: only the digest of the set in the key
/// moves. A key without it serves the verdict from before the file arrived,
/// and from before the file gained its block.
#[test]
fn a_warm_run_follows_a_shelf_file_that_arrives_and_then_gains_front_matter() {
    const LATE: &str = "docs/corpus/decisions/0003-late.md";
    let root = Root::new("warm", &this_rule("blocking"), "");
    let first = root.run(&["check", "--strict"]);
    assert_eq!(first.of(RULE).len(), 1, "{}", first.out);
    root.write(LATE, "# Late\n\nNo front matter.\n");
    let second = root.run(&["check", "--strict"]);
    assert_eq!(
        second.of(RULE),
        vec![format!("{PLAIN}:1:1 ▲ warn"), format!("{LATE}:1:1 ▲ warn")],
        "{}",
        second.out
    );
    root.write(PLAIN, &TYPED.replace("ACME-DR-0001", "ACME-DR-0002"));
    root.write(LATE, &TYPED.replace("ACME-DR-0001", "ACME-DR-0003"));
    let third = root.run(&["check", "--strict"]);
    assert!(
        third.of(RULE).is_empty(),
        "front matter ends the finding on a warm run\n{}",
        third.out
    );
    let cold = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(third.out, cold.out, "a warm run and a cold one agree");
}

/// A shelf that admits several kinds and names no default kind still claims
/// the file, so the rule reports it, with the census sentence that names the
/// discriminator.
#[test]
fn a_file_on_a_heterogeneous_shelf_is_reported() {
    const MIXED: &str = "docs/corpus/mixed/plain.md";
    let mixed = "  shelves.mixed:\n    title: Mixed\n    path: docs/corpus/mixed/**\n    \
                 homogeneous: false\n    discriminator: status\n    kinds: [decision, \
                 specification]\n";
    let root = Root::new(
        "heterogeneous",
        &format!("{}{mixed}", this_rule("blocking")),
        "",
    );
    root.write(MIXED, "# Mixed\n\nNo front matter.\n");
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec![format!("{PLAIN}:1:1 ▲ warn"), format!("{MIXED}:1:1 ▲ warn")],
        "{}{}",
        checked.out,
        checked.err
    );
    assert!(
        checked
            .words()
            .contains("It sits on the `mixed` shelf, which admits `decision` and `specification`"),
        "{}",
        checked.out
    );
}
