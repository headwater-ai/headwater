// SPDX-License-Identifier: Apache-2.0
//! What the built binary makes of a citation scope (#2023, HW-DR-0122):
//! `anchors.test_site.scope` on the `comment-scan` anchor kind of the
//! requirement-verification entry.
//!
//! - `taxonomy validate` binds the pattern as a walk of the source tree, so
//!   the scope is valid. Before #2023 it refused the pattern, because
//!   `validate` registers no `comment-scan` resolver and that resolver binds no
//!   pattern on its own.
//! - `check --fix` writes each cited file under `cited_in` on the cited
//!   verification, and a second `check` reports nothing of the rule.
//! - A cached run after a new citation reports the new pair, because the
//!   rule is never cached.
//! - `taxonomy audit` names no row for the citation scope, because it counts
//!   in no coverage reading.
//!
//! The root each case runs over is this repository's vendored package, its
//! overlay with the one scope line added and its consumer declaration, with
//! one stub under each governed scope pattern, as `scope_unmatched.rs` builds
//! it. The validate case lives here and not in `validate.rs`.

use crate::common;

use std::path::PathBuf;
use std::process::Command;

const RULE: &str = "relation.citation.undeclared";
/// A finding of the rule opens with these words in the text report, which
/// names the obligation the rule reaches in headwater/standard 5.6.0. The
/// rule's name alone is no test, because the report lists every rule by name.
const FINDING: &str = "relation.citation.undeclared (OB-REL-16): `";
const NOW: &str = "2026-11-30";

struct Root {
    at: PathBuf,
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Root {
    /// The copy with the citation scope `tests/**` and one verification,
    /// `HW-VER-0001`, which declares no `cited_in` edge.
    fn new(label: &str) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-citation-fix-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        let repository = common::repository();
        common::copy(
            &repository.join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        common::copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        for name in ["taxonomy.yml", "overlay.yml"] {
            std::fs::copy(
                repository.join(".headwater").join(name),
                at.join(".headwater").join(name),
            )
            .expect("the declaration copies");
        }
        let root = Root { at };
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
            root.write(entry, "");
        }
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
        ] {
            root.write(entry, "# A stub\n");
        }
        let overlay = root.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let anchor = "  anchors.test_site.pattern: \"HW-VER-\"\n";
        assert!(
            text.contains(anchor),
            "the overlay declares the citation prefix"
        );
        std::fs::write(
            &overlay,
            text.replacen(
                anchor,
                &format!("{anchor}  anchors.test_site.scope:\n    - tests/**\n"),
                1,
            ),
        )
        .expect("the overlay writes");
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the root resolves: {resolved:?}");
        let made = root.run(&[
            "new",
            "verification",
            "--title",
            "The replay test measures twenty replays",
            "--drafted-by",
            "test",
            "--now",
            NOW,
        ]);
        assert_eq!(made.code, Some(0), "the verification scaffolds: {made:?}");
        assert!(
            made.out.contains("HW-VER-0001"),
            "the first verification is HW-VER-0001: {made:?}"
        );
        root.write(
            "tests/a_test.rs",
            "// HW-VER-0001: the replay test.\nfn a() {}\n",
        );
        root.write(
            "tests/b_test.py",
            "# HW-VER-0001: the replay test.\ndef b():\n    pass\n",
        );
        root
    }

    fn write(&self, entry: &str, text: &str) {
        let to = self.at.join(entry);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the entry writes");
    }

    fn verification(&self) -> String {
        std::fs::read_to_string(
            self.at
                .join("docs/verifications/0001-the-replay-test-measures-twenty-replays.md"),
        )
        .expect("the verification reads")
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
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

    /// The findings of the rule in one text report, and the run.
    fn findings(&self, cached: bool) -> (Vec<String>, Ran) {
        let mut arguments = vec!["check", "--now", NOW];
        if !cached {
            arguments.push("--no-cache");
        }
        let ran = self.run(&arguments);
        let found = ran
            .out
            .lines()
            .filter_map(|line| line.trim().strip_prefix(FINDING))
            .map(|rest| rest.split('`').next().unwrap_or_default().to_string())
            .collect();
        (found, ran)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

#[test]
fn validate_binds_a_citation_scope_as_a_walk_of_the_source_tree() {
    let root = Root::new("validate");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(0), "the citation scope is valid: {ran:?}");
    assert!(
        !ran.out.contains("carries none by that name") && !ran.err.contains("carries none"),
        "{ran:?}"
    );
}

#[test]
fn check_fix_writes_each_cited_file_under_cited_in_and_a_second_check_is_clean() {
    let root = Root::new("fix");
    let (before, ran) = root.findings(false);
    assert_eq!(
        before,
        vec!["tests/a_test.rs".to_string(), "tests/b_test.py".to_string()],
        "one finding for each cited file: {ran:?}"
    );
    let fixed = root.run(&["check", "--fix", "--now", NOW, "--no-cache"]);
    assert_eq!(fixed.code, Some(0), "{fixed:?}");
    let text = root.verification();
    assert!(
        text.contains("relations:\n  cited_in:\n    - tests/a_test.rs\n    - tests/b_test.py\n"),
        "the fix wrote both edges:\n{text}"
    );
    let (after, ran) = root.findings(false);
    assert!(
        after.is_empty(),
        "the second run is clean of {RULE}: {ran:?}"
    );
}

#[test]
fn a_cached_run_reports_a_citation_added_after_the_cache_was_written() {
    let root = Root::new("cache");
    let (first, ran) = root.findings(true);
    assert_eq!(first.len(), 2, "{ran:?}");
    root.write(
        "tests/c_test.rs",
        "// HW-VER-0001: a third citation.\nfn c() {}\n",
    );
    let (second, ran) = root.findings(true);
    assert_eq!(
        second,
        vec![
            "tests/a_test.rs".to_string(),
            "tests/b_test.py".to_string(),
            "tests/c_test.rs".to_string(),
        ],
        "the warm run reads the new citation: {ran:?}"
    );
}

#[test]
fn audit_names_no_row_for_a_citation_scope() {
    let root = Root::new("audit");
    let ran = root.run(&["taxonomy", "audit"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("`site/**`"),
        "the governed scope is still counted: {ran:?}"
    );
    assert!(
        !ran.out.contains("`tests/**`"),
        "the citation scope counts in no coverage reading: {}",
        ran.out
    );
}
