// SPDX-License-Identifier: Apache-2.0
//! `check --fix` over this repository's own taxonomy, where headwater/standard
//! declares `overrides` with a source-owned `scope` (#1721).
//!
//! One loser has two winners. Winner one writes `overrides` with a scope, and
//! the loser carries no back-link to it. Winner two writes `overrides` with a
//! scope, and the loser carries a back-link to it with another scope. One run
//! of `check --fix` writes the missing back-link with its scope and corrects
//! the wrong one from its winner. The loser then holds two `overridden_by`
//! entries of different scope, and a second run reports neither rule.
//!
//! A third winner writes nothing, and the loser carries a back-link to it with
//! a scope, so the fix writes `overrides` on that winner with the scope. Each
//! scope holds a colon or ` #`, as free prose does, so the writer quotes it or
//! the front matter it writes does not parse.
//!
//! The case runs the shipped package, so it also holds that the base declares
//! the relation and that `check` resolves it with no overlay line.

use std::path::{Path, PathBuf};
use std::process::Command;

const RECIPROCITY: &str = "relation.reciprocity.missing";
const DIVERGED: &str = "relation.attribute.diverged";

/// The pinned date every run here takes, so the fix cannot read a clock.
const NOW: &str = "2026-11-30";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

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
    /// The label keeps two cases apart: cargo runs them as threads of one
    /// process, so the pid alone names one directory for both.
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-overrides-scope-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        let root = Root { at };
        let repository = repository();
        copy(
            &repository.join(headwater_resolve::package::PACKAGES),
            &root.at.join(headwater_resolve::package::PACKAGES),
        );
        copy(
            &repository.join("docs/taxonomies"),
            &root.at.join("docs/taxonomies"),
        );
        for file in [".headwater/taxonomy.yml", ".headwater/overlay.yml"] {
            std::fs::copy(repository.join(file), root.at.join(file))
                .expect("the declaration copies");
        }
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves\n{resolved:?}");
        root
    }

    /// Scaffold one live decision and return its path and its identifier.
    fn decision(&self, title: &str) -> (PathBuf, String) {
        let made = self.run(&["new", "decision", "--title", title, "--now", NOW]);
        assert_eq!(made.code, Some(0), "the decision scaffolds\n{made:?}");
        let wrote = made
            .out
            .lines()
            .find_map(|line| line.strip_prefix("wrote "))
            .expect("the scaffolder names the file it wrote");
        let path = self.at.join(wrote.trim());
        let text = std::fs::read_to_string(&path).expect("the document reads");
        let id = text
            .lines()
            .find_map(|line| line.strip_prefix("id: "))
            .expect("the scaffolder wrote an identifier")
            .trim()
            .to_string();
        set_facet(&path, "status", "current");
        (path, id)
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

    /// The findings of `rule` in one JSON report of `check`.
    fn count(&self, rule: &str) -> (usize, Ran) {
        let checked = self.run(&["check", "--format", "json", "--no-cache", "--now", NOW]);
        let dense: String = checked.out.split_whitespace().collect();
        // A finding opens with its rule and its severity. The report's table
        // of rules opens with the rule and its scope, so it does not match.
        let opened = format!("\"rule\":\"{rule}\",\"severity\":");
        (dense.matches(&opened).count(), checked)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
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

/// Write `key: value` into the front matter of `path`, replacing the line
/// that opens with `key:`.
fn set_facet(path: &Path, key: &str, value: &str) {
    let text = std::fs::read_to_string(path).expect("the document reads");
    let prefix = format!("{key}:");
    let lines: Vec<String> = text
        .lines()
        .map(|line| match line.starts_with(&prefix) {
            true => format!("{key}: {value}"),
            false => line.to_string(),
        })
        .collect();
    std::fs::write(path, format!("{}\n", lines.join("\n"))).expect("the document writes");
}

/// Put `lines` into the front matter of `path`, before the block closes.
fn into_front_matter(path: &Path, lines: &str) {
    let text = std::fs::read_to_string(path).expect("the document reads");
    let body = text
        .strip_prefix("---\n")
        .expect("the document opens a block");
    let (block, rest) = body.split_once("\n---\n").expect("the block closes");
    std::fs::write(path, format!("---\n{block}\n{lines}---\n{rest}")).expect("the document writes");
}

/// The front matter of `path`, without its fences.
fn front_matter(path: &Path) -> String {
    let text = std::fs::read_to_string(path).expect("the document reads");
    let body = text
        .strip_prefix("---\n")
        .expect("the document opens a block");
    body.split_once("\n---\n")
        .expect("the block closes")
        .0
        .to_string()
}

#[test]
fn check_fix_writes_each_back_link_with_the_scope_of_its_winner() {
    let root = Root::new("fix");
    let (loser, loser_id) = root.decision("The loser of two adjudications");
    let (one, one_id) = root.decision("The first winner over the loser");
    let (two, two_id) = root.decision("The second winner over the loser");
    let (three, three_id) = root.decision("The third winner over the loser");
    into_front_matter(
        &one,
        &format!(
            "relations:\n  overrides:\n    - {{to: {loser_id}, scope: \"Only part 3: the audit\"}}\n"
        ),
    );
    into_front_matter(
        &two,
        &format!(
            "relations:\n  overrides:\n    - {{to: {loser_id}, scope: \"the retention period # not backups\"}}\n"
        ),
    );
    into_front_matter(
        &loser,
        &format!(
            "relations:\n  overridden_by:\n    - {{to: {two_id}, scope: \"something else\"}}\n    - {{to: {three_id}, scope: \"a: b\"}}\n"
        ),
    );
    let winners_before = (front_matter(&one), front_matter(&two));

    let (missing, before) = root.count(RECIPROCITY);
    assert_eq!(
        missing, 2,
        "winner one's back-link and winner three's edge are missing\n{}{}",
        before.out, before.err
    );
    let (diverged, before) = root.count(DIVERGED);
    assert_eq!(
        diverged, 1,
        "the back-link to winner two diverges\n{}{}",
        before.out, before.err
    );
    let (unusable, before) = root.count("relation.declaration.unusable");
    assert_eq!(
        unusable, 0,
        "the base resolves `overrides` with no overlay line\n{}",
        before.out
    );

    let fixed = root.run(&["check", "--fix", "--no-cache", "--now", NOW]);
    assert!(
        !fixed.err.contains("refused"),
        "no file refuses the patch it was offered\n{}",
        fixed.err
    );
    let block = front_matter(&loser);
    for (id, scope) in [
        (&one_id, "Only part 3: the audit"),
        (&two_id, "the retention period # not backups"),
        (&three_id, "a: b"),
    ] {
        let entries: Vec<&str> = block
            .lines()
            .filter(|line| line.contains(id.as_str()))
            .collect();
        assert_eq!(
            entries.len(),
            1,
            "the loser names {id} once\n{block}\n{}",
            fixed.err
        );
        let at = block
            .lines()
            .position(|line| line.contains(id.as_str()))
            .expect("the entry is there");
        let entry: Vec<&str> = block.lines().skip(at).take(2).collect();
        assert!(
            entry.join("\n").contains(scope),
            "the entry for {id} carries the scope `{scope}`\n{block}\n{}",
            fixed.err
        );
    }
    assert!(
        !block.contains("something else"),
        "the wrong scope is gone\n{block}"
    );
    assert_eq!(
        (front_matter(&one), front_matter(&two)),
        winners_before,
        "the fix writes no winner that has its edge, because each owns its scope"
    );
    let third = front_matter(&three);
    assert!(
        third.contains(&format!("to: {loser_id}")) && third.contains("scope: \"a: b\""),
        "winner three gets its edge with the scope, quoted\n{third}\n{}",
        fixed.err
    );

    let (missing, after) = root.count(RECIPROCITY);
    assert_eq!(missing, 0, "no back-link is missing\n{}", after.out);
    let (diverged, after) = root.count(DIVERGED);
    assert_eq!(diverged, 0, "no back-link diverges\n{}", after.out);
}
