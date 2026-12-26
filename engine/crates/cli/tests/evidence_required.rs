// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of an evidence basis that owes something it
//! does not have (#2376).
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#evidence-has-three-honest-states-not-two)
//! states what each of the three honest states requires. `evidenced` requires
//! a resolving edge of the evidence family, and `reconstructed` requires the
//! sources it was reconstructed from. Before #2376 no rule read either, and a
//! strict run passed a corpus that wrote one of each at exit 0.
//!
//! The claim is about an exit status and a report, which are the caller's, so
//! the cases drive the built binary over a scratch repository with scaffolded
//! documents, as `provenance_shape.rs` does.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The rule that reads `evidenced`.
const ABSENT: &str = "warrant.evidence.absent";

/// The rule that reads an owed provenance member.
const MISSING: &str = "provenance.member.missing";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch repository holding scaffolded decision records.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-evidence-required-{}-{label}",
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

        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the fixture resolves\n{}{}",
            resolved.out,
            resolved.err
        );
        root
    }

    /// Scaffold one decision record and return its path relative to the
    /// root. Scaffolded rather than written out here, so a taxonomy that adds
    /// a required facet fails this fixture rather than typing the document as
    /// nothing and raising a finding for another reason.
    fn decision(&self, title: &str) -> String {
        let before = self.decisions();
        let made = self.run(&["new", "decision", "--title", title]);
        assert_eq!(
            made.code,
            Some(0),
            "the decision scaffolds\n{}{}",
            made.out,
            made.err
        );
        let after = self.decisions();
        let new = after
            .into_iter()
            .find(|path| !before.contains(path))
            .expect("the scaffolder wrote a document");
        format!("docs/decisions/{new}")
    }

    fn decisions(&self) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.at.join("docs/decisions")) else {
            return Vec::new();
        };
        entries
            .map(|entry| entry.expect("the entry reads").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".md"))
            .collect()
    }

    /// Replace the provenance block of one document with this one. The
    /// scaffolder writes `warrant: asserted` alone (#1409), so the block it
    /// wrote is taken out first, or the front matter holds the key twice. An
    /// empty block leaves the document with none.
    fn block(&self, document: &str, block: &str) {
        let path = self.at.join(document);
        let text = std::fs::read_to_string(&path).expect("the document reads");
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
        let kept = facets.replacen(scaffolded, "", 1);
        let written = format!(
            "---\n{}{}{}",
            kept.trim_end_matches('\n'),
            match block.is_empty() {
                true => String::new(),
                false => format!("\n{}", block.trim_end_matches('\n')),
            },
            &body[close..]
        );
        std::fs::write(&path, written).expect("the document writes");
    }

    /// The findings of one rule at one document, each as the lines of the
    /// text report that carry it. A finding opens on a line indented by two
    /// spaces that names the path, and its message and fix follow on lines
    /// indented further.
    fn findings(&self, ran: &Ran, document: &str, rule: &str) -> Vec<String> {
        let opens = format!("{document}:");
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
        found.retain(|block| block.contains(rule));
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

/// The decisive case. One strict run over two documents: `evidenced` with no
/// evidence edge gets exactly one `warrant.evidence.absent`, `reconstructed`
/// with no `reconstructed_from` gets exactly one `provenance.member.missing`,
/// and the run fails, because the second is an error. Before #2376 the run
/// reported neither and passed at exit 0.
#[test]
fn an_evidence_basis_that_owes_something_gets_one_finding_each() {
    let root = Root::new("both");
    let evidenced = root.decision("A ruling that claims evidence");
    let reconstructed = root.decision("A ruling that was reconstructed");
    root.block(
        &evidenced,
        "provenance:\n  warrant: asserted\n  evidence_basis: evidenced\n",
    );
    root.block(
        &reconstructed,
        "provenance:\n  warrant: asserted\n  evidence_basis: reconstructed\n",
    );
    let ran = root.run(&["check", "--strict", "--no-cache"]);

    let absent = root.findings(&ran, &evidenced, ABSENT);
    assert_eq!(
        absent.len(),
        1,
        "`evidenced` with no evidence edge did not get exactly one `{ABSENT}`\n{}",
        ran.out
    );
    assert_eq!(
        root.findings(&ran, &evidenced, MISSING),
        Vec::<String>::new(),
        "`evidenced` owes no provenance member\n{}",
        ran.out
    );
    let missing = root.findings(&ran, &reconstructed, MISSING);
    assert_eq!(
        missing.len(),
        1,
        "`reconstructed` with no source did not get exactly one `{MISSING}`\n{}",
        ran.out
    );
    assert!(
        missing[0].contains("reconstructed_from"),
        "the finding does not name the member it owes\n{}",
        missing[0]
    );
    assert_eq!(
        root.findings(&ran, &reconstructed, ABSENT),
        Vec::<String>::new(),
        "`reconstructed` owes no evidence edge\n{}",
        ran.out
    );
    assert_eq!(
        ran.code,
        Some(1),
        "a `reconstructed` document with no source passed a strict run\n{}{}",
        ran.out,
        ran.err
    );
}

/// The warning alone does not fail a strict run: `evidenced` with no edge is
/// reported, and the run exits 0, because the author picks among three
/// repairs and the rule reads edges and never prose (HW-DR-0142).
#[test]
fn an_evidenced_claim_with_no_edge_warns_and_passes() {
    let root = Root::new("warn");
    let evidenced = root.decision("A ruling that claims evidence");
    root.block(
        &evidenced,
        "provenance:\n  warrant: asserted\n  evidence_basis: evidenced\n",
    );
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        root.findings(&ran, &evidenced, ABSENT).len(),
        1,
        "no `{ABSENT}` on the claim\n{}",
        ran.out
    );
    assert_eq!(
        ran.code,
        Some(0),
        "a warning failed a strict run\n{}{}",
        ran.out,
        ran.err
    );
}

/// The same corpus with no provenance block in any document gives no finding
/// of either rule, and the strict run passes: a corpus that declares no
/// provenance meets neither requirement.
#[test]
fn a_corpus_with_no_provenance_block_gets_neither_finding() {
    let root = Root::new("none");
    let first = root.decision("A ruling that claims evidence");
    let second = root.decision("A ruling that was reconstructed");
    root.block(&first, "");
    root.block(&second, "");
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    for document in [&first, &second] {
        for rule in [ABSENT, MISSING] {
            assert_eq!(
                root.findings(&ran, document, rule),
                Vec::<String>::new(),
                "{document} with no provenance block got `{rule}`\n{}",
                ran.out
            );
        }
    }
    assert_eq!(
        ran.code,
        Some(0),
        "a corpus with no provenance block failed a strict run\n{}{}",
        ran.out,
        ran.err
    );
}
