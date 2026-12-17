// SPDX-License-Identifier: Apache-2.0
//! What `check` makes of the present gaps of a governed scope, with and
//! without a control that names `relation.scope.unreached` (#2460, the
//! adopter's R36).
//!
//! # The defect this target exists for
//!
//! `relation.scope.ungoverned` reads a change, so a run with no change skips
//! it, and `headwater infer` proposes debt only from a full run. So a module
//! that the team knows has no specification was reported by no run, and no
//! debt pair could hold it. `taxonomy audit` read the gap and nothing else
//! did. The rule is off unless a control names it (HW-DR-0148), so an engine
//! upgrade gives no adopter new findings.
//!
//! The corpus is the one of `check/fixtures/scope-marker.taxonomy.yml`, over
//! the vendored package: a scope `scope-marker-src/**` with `marker:
//! pom.xml`, and one decision that governs the module `a/` in full and one
//! file of `d/`. `c/` stands with nothing reaching it. HW-DR-0175 rules the
//! reading.

mod common;

use std::path::PathBuf;

const RULE: &str = "relation.scope.unreached";

/// The scope entry with a marker, as an overlay `add` line.
const MARKED: &str =
    "  anchors.code_path.scope:\n    - {pattern: scope-marker-src/**, marker: pom.xml}\n";

/// The same entry as a plain pattern.
const PLAIN: &str = "  anchors.code_path.scope:\n    - scope-marker-src/**\n";

/// The control that turns the rule on, at `posture`. `OB-REL-12` is the
/// obligation the standard package declares for the governed scope.
fn control(posture: &str) -> String {
    format!(
        "  controls.CT-SCOPE-UNREACHED:\n    mechanism: check:{RULE}\n    discharges: \
         [OB-REL-12]\n    trigger: pull_request\n    posture: {posture}\n    acts: detective\n"
    )
}

/// The files of the scope: a module the decision governs in full, one
/// nothing reaches, and one it reaches in part.
const TREE: [&str; 8] = [
    "scope-marker-src/a/pom.xml",
    "scope-marker-src/a/A.java",
    "scope-marker-src/c/pom.xml",
    "scope-marker-src/c/C1.java",
    "scope-marker-src/c/C2.java",
    "scope-marker-src/d/pom.xml",
    "scope-marker-src/d/D1.java",
    "scope-marker-src/d/D2.java",
];

const DECISION: &str = "---\nid: ACME-DR-0001\ntitle: The modules\nstatus: current\n\
    status_since: 2020-01-01\nlast_verified: 2026-12-01\nsummary: The decision that governs \
    two modules.\nprovenance:\n  warrant: accepted\n  accepted_by: a.person\n  agency: human\n  \
    evidence_basis: unevidenced\nrelations:\n  governs:\n    - scope-marker-src/a/**\n    - \
    scope-marker-src/d/D1.java\n---\n\n# The modules\n\n## Context\n\nA fixture.\n\n## \
    Decision\n\nIt governs `a/` and one file of `d/`.\n\n## Consequences\n\nThe check reads \
    it.\n";

fn vendored_version() -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the consumer declaration reads");
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the declaration pins a version")
        .to_string()
}

struct Root {
    at: PathBuf,
}

impl Root {
    /// The corpus with the overlay `add` block `add`.
    fn new(label: &str, add: &str) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-scope-unreached-{}-{label}",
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
                 overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n",
                vendored_version()
            ),
        );
        root.write(
            ".headwater/overlay.yml",
            &format!("namespace: ACME\nadd:\n{add}"),
        );
        for file in TREE {
            root.write(file, "x\n");
        }
        root.write("docs/decisions/0001-the-modules.md", DECISION);
        root.write(
            ".headwater/ids/decision_id/ACME-DR-0001",
            "docs/decisions/0001-the-modules.md\n",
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

    fn lock(&self) -> String {
        std::fs::read_to_string(self.at.join(".headwater/taxonomy.lock")).expect("the lock reads")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// The path line above each finding of the rule, as the text report
    /// writes it, with no line, column or severity.
    fn paths(&self) -> Vec<String> {
        let lines: Vec<&str> = self.out.lines().map(str::trim).collect();
        let mut found: Vec<String> = (1..lines.len())
            .filter(|at| lines[*at].starts_with(&format!("{RULE} (")))
            .filter_map(|at| lines[at - 1].split([':', ' ']).next().map(str::to_string))
            .collect();
        found.sort();
        found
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

/// The decisive case. Under a blocking control, `check` with no change
/// reports the one module that nothing reaches, at its folder, and neither the
/// module the decision governs nor the one it reaches in part. `infer
/// --write` proposes the folder pair, and a strict run then passes with the
/// finding pending, until the task expires. With no control the rule reports
/// nothing.
#[test]
fn a_standing_module_that_nothing_reaches_is_one_finding_and_one_debt_pair() {
    let root = Root::new("decisive", &format!("{MARKED}{}", control("blocking")));
    let ran = root.run(&["check"]);
    assert_eq!(ran.paths(), ["scope-marker-src/c"], "{ran:?}");
    let strict = root.run(&["check", "--strict"]);
    assert_eq!(strict.code, Some(1), "a blocking control fails: {strict:?}");

    let inferred = root.run(&["infer", "--owner", "team", "--write"]);
    assert_eq!(inferred.code, Some(0), "{inferred:?}");
    let lock = root.lock();
    assert!(
        lock.contains("path: scope-marker-src/c") && lock.contains(RULE),
        "the lock holds the folder pair:\n{lock}"
    );
    assert!(
        !lock.contains("path: scope-marker-src/d") && !lock.contains("path: scope-marker-src/a"),
        "no pair for a reached module:\n{lock}"
    );
    let held = root.run(&["check", "--strict"]);
    assert_eq!(held.code, Some(0), "the pair holds the finding: {held:?}");
    assert!(
        held.out.contains("1 held as debt: 0 errors, 1 warning"),
        "the one finding is held as pending debt: {held:?}"
    );
    // Past the task's `until`, the pair holds nothing and the finding is back.
    assert!(lock.contains("until: "), "the task is dated:\n{lock}");
    let expired = root.run(&["check", "--strict", "--now", "2099-01-01"]);
    assert_eq!(expired.code, Some(1), "an expired task fails: {expired:?}");
    assert_eq!(expired.paths(), ["scope-marker-src/c"], "{expired:?}");

    // With no control the rule gives no finding, and the register does not
    // name it as a rule that reaches no obligation (HW-DR-0148).
    let off = Root::new("no-control", MARKED);
    let ran = off.run(&["check"]);
    assert_eq!(ran.paths(), Vec::<String>::new(), "{ran:?}");
    assert!(
        !ran.out.contains(RULE),
        "the report never names the rule: {ran:?}"
    );
}

/// Under an entry with no marker the rule reads per file: each ungoverned
/// file is one finding, so the partly reached module's `D2.java` is one too.
/// At `posture: advisory` a strict run reports them and passes.
#[test]
fn a_plain_entry_reports_each_ungoverned_file() {
    let root = Root::new("plain", &format!("{PLAIN}{}", control("advisory")));
    let ran = root.run(&["check"]);
    assert_eq!(
        ran.paths(),
        [
            "scope-marker-src/c/C1.java",
            "scope-marker-src/c/C2.java",
            "scope-marker-src/c/pom.xml",
            "scope-marker-src/d/D2.java",
            "scope-marker-src/d/pom.xml",
        ],
        "{ran:?}"
    );
    // An advisory control reports and fails no strict run.
    let strict = root.run(&["check", "--strict"]);
    assert_eq!(
        strict.code,
        Some(0),
        "an advisory control passes: {strict:?}"
    );
    assert_eq!(strict.paths().len(), 5, "{strict:?}");
}
