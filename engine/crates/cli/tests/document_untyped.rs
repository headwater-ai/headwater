// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of a file under the corpus root that no shelf
//! claims, with and without a control that names `census.document.untyped`
//! (#2341, the adopter's R4).
//!
//! # The defect this target exists for
//!
//! The adopter's R3 reproduction: `corpus.root: docs/planner`, and a shelf
//! written as `docs/proposals/**`, a path from the repository root that
//! claims nothing under the corpus root. Two of three files were on no shelf,
//! each was a census row and no finding, and a strict run exited 0. So a wrong
//! shelf path took every document under it out of every check, and nothing
//! said so.
//!
//! The rule is off by default, because a corpus can leave a file untyped on
//! purpose and the adopter's own trial corpus held 240 such files. It runs
//! only where a control of the lock names it (HW-DR-0148), and the posture of
//! that control decides whether its warning blocks.
//!
//! # Why these cases drive the binary
//!
//! The gate that makes the instance reads the controls of the lock, and the
//! set the rule reads comes from the census. A test inside the check crate
//! proves the rule reads the set. Only a run of the binary proves that an
//! overlay control turns the rule on and that the set reaches it. Each case
//! assembles a scratch corpus from the vendored package with no bundle, an
//! overlay that declares the R3 shelf, and the files of the reproduction.

use crate::common;

use std::path::PathBuf;

const RULE: &str = "census.document.untyped";

/// The control an adopter adds to turn the rule on, with the posture left to
/// the case. `OB-COV-1` is an obligation the standard package declares.
fn control(posture: &str) -> String {
    format!(
        "  controls.CT-COV-UNTYPED:\n    mechanism: check:{RULE}\n    discharges: [OB-COV-1]\n    \
         trigger: pull_request\n    posture: {posture}\n    acts: detective\n"
    )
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

/// The typed document of the reproduction: one decision on the one shelf
/// that claims a path under the corpus root, so that it raises nothing.
const TYPED: &str = "---\nid: ACME-DR-0001\ntitle: A decision that is typed\nstatus: \
    current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision on a \
    shelf, which types it.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
    evidence_basis: unevidenced\n---\n\n# A decision that is typed\n\n## Context\n\nA \
    fixture.\n\n## Decision\n\nIt is typed.\n\n## Consequences\n\nThe check reads it.\n";

/// The two files of the reproduction that no shelf claims: one with front
/// matter, on no shelf because the shelf path is written from the wrong base,
/// and one with none.
const PROPOSAL: &str = "docs/planner/proposals/x.md";
const README: &str = "docs/planner/README.md";

struct Root {
    at: PathBuf,
}

impl Root {
    /// The R3 reproduction, with `add` appended to the overlay's `add` block
    /// and `corpus` appended to the consumer declaration's `corpus` block.
    fn new(label: &str, add: &str, corpus: &str) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-document-untyped-{}-{label}",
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
                 overlay: .headwater/overlay.yml\ncorpus:\n  root: docs/planner\n{corpus}",
                vendored_version()
            ),
        );
        root.write(
            ".headwater/overlay.yml",
            &format!(
                "namespace: ACME\nadd:\n  shelves.proposals:\n    title: Proposals\n    path: \
                 docs/proposals/**\n    homogeneous: true\n    kind: decision\n{add}override:\n  \
                 shelves.decisions.path: docs/planner/decisions/**\n"
            ),
        );
        root.write(
            PROPOSAL,
            "---\nid: ACME-DR-0002\ntitle: A proposal\n---\n\n# A proposal\n",
        );
        root.write(README, "# Planner\n\nThis file has no front matter.\n");
        root.write(
            "docs/planner/decisions/0001-a-decision-that-is-typed.md",
            TYPED,
        );
        root.write(
            ".headwater/ids/decision_id/ACME-DR-0001",
            "docs/planner/decisions/0001-a-decision-that-is-typed.md\n",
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
    /// the rule. The rule is followed by ` (` and the obligation or by `: `
    /// and the message, which the "blocks a strict run" block never writes.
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

/// The decisive case. With a blocking control that names the rule, the R3
/// reproduction fails a strict run with one warning at each file no shelf
/// claims, the one with front matter and the one without. With no control,
/// the same tree makes no instance of the rule, raises nothing and passes.
#[test]
fn the_r3_reproduction_fails_strict_with_one_finding_per_untyped_document_when_a_control_names_the_rule(
) {
    let on = Root::new("on", &control("blocking"), "");
    let checked = on.run(&["check", "--strict"]);
    let found = checked.of(RULE);
    assert_eq!(
        found,
        vec![
            format!("{README}:1:1 ▲ warn"),
            format!("{PROPOSAL}:1:1 ▲ warn")
        ],
        "one warning at each untyped file\n{}{}",
        checked.out,
        checked.err
    );
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert!(
        checked
            .out
            .contains(&format!("{RULE} blocked by CT-COV-UNTYPED")),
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

/// (a) An advisory control reports the same two warnings and does not fail
/// the strict run.
#[test]
fn an_advisory_control_reports_without_failing_strict() {
    let root = Root::new("advisory", &control("advisory"), "");
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(checked.of(RULE).len(), 2, "{}", checked.out);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// (b) A file named under `corpus.exclude` is untyped on purpose, so the
/// rule leaves it alone.
#[test]
fn an_excluded_file_is_not_reported() {
    let root = Root::new(
        "exclude",
        &control("blocking"),
        &format!("  exclude:\n    - path: {README}\n      reason: untyped on purpose\n"),
    );
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec![format!("{PROPOSAL}:1:1 ▲ warn")],
        "{}{}",
        checked.out,
        checked.err
    );
}

/// (d) A warm run. The added file has no front matter, so it carries no
/// document and its row is in no read set: only the digest of the set in the
/// key moves. A key without it serves the verdict from before the file
/// arrived.
#[test]
fn a_warm_run_reports_an_untyped_file_added_after_the_cache_was_written() {
    let root = Root::new("warm", &control("blocking"), "");
    let first = root.run(&["check", "--strict"]);
    assert_eq!(first.of(RULE).len(), 2, "{}", first.out);
    root.write("docs/planner/notes.md", "# Notes\n\nNo front matter.\n");
    let second = root.run(&["check", "--strict"]);
    assert_eq!(
        second.of(RULE),
        vec![
            format!("{README}:1:1 ▲ warn"),
            "docs/planner/notes.md:1:1 ▲ warn".to_string(),
            format!("{PROPOSAL}:1:1 ▲ warn"),
        ],
        "{}",
        second.out
    );
}

/// (c) The neighbor rule disagrees on one input. A document on a
/// heterogeneous shelf whose discriminator names no kind is
/// `shelf.discriminator.unresolved` and not this rule, because a shelf claims
/// it. A file no shelf claims is this rule and not that one.
#[test]
fn a_discriminator_stop_is_the_neighbor_rule_and_a_path_on_no_shelf_is_this_one() {
    let mixed = "  shelves.mixed:\n    title: Mixed\n    path: docs/planner/mixed/**\n    \
                 homogeneous: false\n    discriminator: status\n    kinds: [decision, \
                 specification]\n";
    let root = Root::new("neighbor", &format!("{}{mixed}", control("blocking")), "");
    root.write(
        "docs/planner/mixed/odd.md",
        "---\nstatus: current\ntitle: A kind the shelf does not admit\n---\n\n# A kind the shelf does not admit\n",
    );
    let checked = root.run(&["check", "--strict"]);
    let neighbor = checked.of("shelf.discriminator.unresolved");
    assert_eq!(neighbor.len(), 1, "{}", checked.out);
    assert!(
        neighbor[0].starts_with("docs/planner/mixed/odd.md:"),
        "{neighbor:?}"
    );
    assert_eq!(
        checked.of(RULE),
        vec![
            format!("{README}:1:1 ▲ warn"),
            format!("{PROPOSAL}:1:1 ▲ warn")
        ],
        "{}",
        checked.out
    );
}

/// A file that is not Markdown is not a document, so the rule does not read
/// it.
#[test]
fn a_file_that_is_not_markdown_is_not_reported() {
    let root = Root::new("not-markdown", &control("blocking"), "");
    root.write("docs/planner/diagram.txt", "not a document\n");
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(checked.of(RULE).len(), 2, "{}", checked.out);
}

/// The default report counts a file that is not a document and writes no row
/// for it, and `--verbose` writes the row (#2393). An untyped file and an
/// unreadable one keep their rows in both forms, because each asks something
/// of its reader and a file that is not a document asks nothing.
#[test]
fn a_file_that_is_not_a_document_is_counted_and_listed_only_under_verbose() {
    const IMAGE: &str = "docs/planner/diagram.png";
    const BROKEN: &str = "docs/planner/decisions/0002-broken.md";
    let root = Root::new("not-a-document-row", "", "");
    root.write(IMAGE, "PNG\n");
    root.write(BROKEN, "---\nid: ACME-DR-0002\n\n# Never closed\n");
    let brief = root.run(&["check"]);
    assert_eq!(brief.code, Some(0), "{brief:?}");
    let verbose = root.run(&["check", "--verbose"]);
    assert_eq!(verbose.code, Some(0), "{verbose:?}");
    for ran in [&brief, &verbose] {
        assert!(
            ran.out.contains("      1 not a document\n"),
            "the census counts the image:\n{}",
            ran.out
        );
        for (path, class) in [
            (README, "untyped"),
            (PROPOSAL, "untyped"),
            (BROKEN, "unreadable"),
        ] {
            assert!(
                ran.out.contains(&format!("  {path}\n    {class}: ")),
                "the {class} row of {path} is written:\n{}",
                ran.out
            );
        }
    }
    assert!(
        !brief.out.contains("diagram.png"),
        "the default report names the image:\n{}",
        brief.out
    );
    assert!(
        verbose.out.contains(&format!(
            "  {IMAGE}\n    not a document: not a Markdown file\n"
        )),
        "`--verbose` writes the image's row:\n{}",
        verbose.out
    );
}
