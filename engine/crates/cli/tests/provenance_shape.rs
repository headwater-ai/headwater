// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of a provenance block whose shape is not the
//! one [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#provenance-is-recorded-not-assumed) states.
//!
//! [HW-OBL-0030](../../../../docs/obligations/0030-the-provenance-block-belongs-to-the-engine-and-nothing-states.md)
//! named the defect: a block with a misspelled `warrant` key passed a strict
//! run at exit 0, because both warrant rules read a block with no `warrant`
//! key as one that declares no warrant. The claim is about an exit status and
//! a report, which are the caller's, so the case drives the built binary over
//! a scratch repository with one scaffolded document, as `warrant_value.rs`
//! does.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The rule these cases read.
const RULE: &str = "provenance.shape.invalid";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch repository holding one scaffolded decision record.
struct Root {
    at: PathBuf,
    document: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-provenance-shape-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");

        let repository = repository();
        copy(
            &repository.join(headwater_resolve::package::PACKAGES),
            &at.join(headwater_resolve::package::PACKAGES),
        );
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        for name in ["taxonomy.yml", "overlay.yml"] {
            let to = at.join(".headwater").join(name);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the declaration directory is there");
            std::fs::copy(repository.join(".headwater").join(name), to)
                .expect("the declaration copies");
        }

        // The overlay lists four paths outside the corpus root under
        // `regimes.language.ste_house.outside_root` (HW-DR-0084), and a path
        // that matches no file is an error of a strict run, so each gets a
        // stub that obeys the regime.
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
        ] {
            let to = at.join(entry);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the directory is there");
            std::fs::write(to, "# A stub\n\nThis file stands in for the real one.\n")
                .expect("the stub writes");
        }
        // The overlay declares a governed scope, and a pattern that matches no
        // entry of the tree is an error of a strict run (#2099), so one entry
        // under each pattern stands in for the code the copy does not carry.
        for entry in [
            "engine/crates/stub/src/lib.rs",
            "engine/crates/cli/harness/stub",
            ".githooks/stub",
            ".claude/hooks/stub",
            ".claude/agents/stub",
            ".claude/skills/stub",
            "tools/stub",
            "site/stub",
        ] {
            let to = at.join(entry);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the scope directory is there");
            std::fs::write(to, "").expect("the scope entry writes");
        }

        let mut root = Root {
            at,
            document: PathBuf::new(),
        };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the fixture resolves\n{}{}",
            resolved.out,
            resolved.err
        );

        // Scaffolded rather than written out here, so a taxonomy that adds a
        // required facet fails this fixture rather than typing the document as
        // nothing and raising the finding for another reason.
        let made = root.run(&["new", "decision", "--title", "A scratch ruling"]);
        assert_eq!(
            made.code,
            Some(0),
            "the corpus document scaffolds\n{}{}",
            made.out,
            made.err
        );
        root.document = std::fs::read_dir(root.at.join("docs/decisions"))
            .expect("the decisions shelf is there")
            .map(|entry| entry.expect("the entry reads").path())
            .find(|path| path.extension().is_some_and(|kind| kind == "md"))
            .expect("the scaffolder wrote a document");
        root
    }

    /// The path the check layer names, relative to the corpus root.
    fn named(&self) -> String {
        let name = self.document.file_name().expect("the document has a name");
        format!("docs/decisions/{}", name.to_string_lossy())
    }

    /// Replace the provenance block with this one. The scaffolder writes
    /// `warrant: asserted` alone (#1409), so the block it wrote is taken out
    /// first, or the front matter holds the key twice.
    fn block(&self, block: &str) {
        let text = std::fs::read_to_string(&self.document).expect("the document reads");
        let body = text
            .strip_prefix("---\n")
            .expect("the document opens front matter");
        let close = body.find("\n---\n").expect("the front matter closes");
        let scaffolded = "provenance:\n  warrant: asserted\n";
        let facets = format!("{}\n", &body[..close]);
        assert!(
            facets.contains(scaffolded),
            "the scaffolder wrote no `warrant: asserted`:\n{facets}"
        );
        let written = format!(
            "---\n{}{}{}",
            facets.replacen(scaffolded, "", 1),
            block.trim_end_matches('\n'),
            &body[close..]
        );
        std::fs::write(&self.document, written).expect("the document writes");
    }

    /// The findings of this rule at the scratch document, each as the lines of
    /// the text report that carry it. A finding opens on a line indented by
    /// two spaces that names the path, and its message and fix follow on lines
    /// indented further.
    fn findings(&self, ran: &Ran) -> Vec<String> {
        let opens = format!("{}:", self.named());
        let mut found = Vec::new();
        let mut current: Option<String> = None;
        for line in ran.out.lines() {
            if !line.starts_with("   ") {
                found.extend(current.take());
                if line.trim_start().starts_with(&opens) {
                    current = Some(line.to_string());
                }
            } else if let Some(block) = current.as_mut() {
                block.push('\n');
                block.push_str(line);
            }
        }
        found.extend(current);
        found.retain(|block| block.contains(RULE));
        found
    }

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

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart. `headwater check` reports on one and states a
/// run statistic on the other, and a case that merged them reads the wrong one.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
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

/// The decisive case: a misspelled `warrant` key stops a strict run, and the
/// finding names the key. Before this rule the run passed at exit 0.
#[test]
fn a_misspelled_warrant_key_stops_a_strict_run() {
    let root = Root::new("misspelled");
    root.block("provenance:\n  warant: accepted\n  agency: human\n  accepted_by: a.person\n");
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        ran.code,
        Some(1),
        "a block with `warant` passed a strict run\n{}{}",
        ran.out,
        ran.err
    );
    let findings = root.findings(&ran);
    assert!(
        findings.iter().any(|line| line.contains("`warant`")),
        "no `{RULE}` finding on {} names `warant`\n{}",
        root.named(),
        ran.out
    );
}

/// The negative arm: the seven members of the specification's example, with
/// `drafted_by` and `accepted_by` each as a two-item sequence, raise no
/// finding of this rule. Both members take a list, so each is held here.
#[test]
fn the_seven_members_of_the_specification_are_not_reported() {
    let root = Root::new("seven");
    root.block(
        "provenance:\n  warrant: accepted\n  agency: mixed\n  drafted_by:\n    - claude-opus-5\n    - a.person\n  activity: scaffold+draft\n  accepted_by:\n    - a.person\n    - b.person\n  evidence_basis: reconstructed\n  reconstructed_from: \"commit 4a2f1c, design session 2026-07-15\"\n",
    );
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        root.findings(&ran),
        Vec::<String>::new(),
        "the specification's block was reported\n{}",
        ran.out
    );
    assert_eq!(
        ran.code,
        Some(0),
        "the specification's block does not pass a strict run\n{}{}",
        ran.out,
        ran.err
    );
}

/// A member of the wrong kind is reported, and the finding names the member.
#[test]
fn a_member_of_the_wrong_kind_is_reported() {
    let root = Root::new("kind");
    root.block(
        "provenance:\n  warrant: accepted\n  agency:\n    who: agent\n  accepted_by: a.person\n",
    );
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        ran.code,
        Some(1),
        "a mapping at `agency` passed\n{}{}",
        ran.out,
        ran.err
    );
    assert!(
        root.findings(&ran)
            .iter()
            .any(|line| line.contains("`agency`")),
        "no `{RULE}` finding names `agency`\n{}",
        ran.out
    );
}

/// A sequence is admitted at `drafted_by` only when each item is a scalar, so
/// a mapping inside the list is reported and the finding names the member.
#[test]
fn a_sequence_that_holds_a_mapping_is_reported() {
    let root = Root::new("item");
    root.block(
        "provenance:\n  warrant: asserted\n  drafted_by:\n    - a.person\n    - name: an.agent\n",
    );
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        ran.code,
        Some(1),
        "a mapping inside `drafted_by` passed\n{}{}",
        ran.out,
        ran.err
    );
    assert!(
        root.findings(&ran)
            .iter()
            .any(|line| line.contains("`drafted_by`")),
        "no `{RULE}` finding names `drafted_by`\n{}",
        ran.out
    );
}

/// The same at `accepted_by`, the other member that takes a list: a mapping
/// inside it is reported, and the finding names the member.
#[test]
fn a_sequence_at_accepted_by_that_holds_a_mapping_is_reported() {
    let root = Root::new("acceptor-item");
    root.block(
        "provenance:\n  warrant: accepted\n  accepted_by:\n    - a.person\n    - name: b.person\n",
    );
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        ran.code,
        Some(1),
        "a mapping inside `accepted_by` passed\n{}{}",
        ran.out,
        ran.err
    );
    assert!(
        root.findings(&ran)
            .iter()
            .any(|line| line.contains("`accepted_by`")),
        "no `{RULE}` finding names `accepted_by`\n{}",
        ran.out
    );
}

/// A sequence at a member that takes one scalar is reported: only the two
/// members that name people take a list.
#[test]
fn a_sequence_at_a_scalar_member_is_reported() {
    let root = Root::new("list");
    root.block("provenance:\n  warrant: asserted\n  activity:\n    - scaffold\n    - draft\n");
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        ran.code,
        Some(1),
        "a sequence at `activity` passed\n{}{}",
        ran.out,
        ran.err
    );
    assert!(
        root.findings(&ran)
            .iter()
            .any(|line| line.contains("`activity`")),
        "no `{RULE}` finding names `activity`\n{}",
        ran.out
    );
}

/// A null is not a shape defect: a `provenance:` key with no value, and a
/// member with no value, raise no finding of this rule. The absent warrant is
/// another obligation's.
#[test]
fn a_null_block_and_a_null_member_are_not_reported() {
    for (label, block) in [
        ("null-block", "provenance:\n"),
        (
            "null-member",
            "provenance:\n  warrant: asserted\n  agency:\n",
        ),
    ] {
        let root = Root::new(label);
        root.block(block);
        let ran = root.run(&["check", "--no-cache"]);
        assert_eq!(
            root.findings(&ran),
            Vec::<String>::new(),
            "{label} was reported\n{}",
            ran.out
        );
    }
}

/// A block that is not a mapping is reported.
#[test]
fn a_block_that_is_not_a_mapping_is_reported() {
    let root = Root::new("scalar");
    root.block("provenance: accepted\n");
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        ran.code,
        Some(1),
        "a scalar block passed\n{}{}",
        ran.out,
        ran.err
    );
    assert!(
        !root.findings(&ran).is_empty(),
        "no `{RULE}` finding on a scalar block\n{}",
        ran.out
    );
}
