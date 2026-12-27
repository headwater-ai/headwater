// SPDX-License-Identifier: Apache-2.0
//! [#2834](https://github.com/headwater-ai/headwater/issues/2834): a relation
//! target of `""`, or of spaces alone, names no document, also where one
//! document writes `id: ""`.
//!
//! The index holds a blank `id` as it holds any other text, so a blank target
//! bound to the one document that has it. `check` then reported no unresolved
//! target, `check --fix` wrote `supersedes` into that document, and `explain`
//! named it as the replacement. The binary is the subject, because those are
//! three verbs over one binding. Each case runs over a kind with an identifier
//! scheme and over a kind with none, whose blank `id` no pattern refuses.

use std::path::{Path, PathBuf};
use std::process::Command;

const NOW: &str = "2026-12-27";

/// A kind with no identifier scheme, on a shelf of its own.
const PAGES: &str = "
  kinds.page:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house

  shelves.pages:
    title: The pages
    path: docs/pages/**
    homogeneous: true
    kind: page
";

/// The shelf of each arm: `decision` declares a scheme, and `page` none.
const SHELVES: [&str; 2] = ["docs/decisions", "docs/pages"];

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

/// A scratch corpus over this repository's taxonomy, with two documents on
/// one shelf.
struct Root {
    at: PathBuf,
    shelf: &'static str,
}

impl Root {
    /// `first` and `second` are the front-matter lines of `0001-a.md` and
    /// `0002-b.md` that a case is about.
    fn new(label: &str, shelf: &'static str, first: &str, second: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-blank-target-{}-{label}-{}",
            std::process::id(),
            shelf.replace('/', "-")
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(shelf)).expect("the shelf is made");
        let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("the repository root resolves");
        for tree in [headwater_resolve::package::PACKAGES, "docs/taxonomies"] {
            copy(&repository.join(tree), &at.join(tree));
        }
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            at.join(".headwater/taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(overlay.contains("\nadd:\n"), "the overlay has `add:`");
        std::fs::write(
            at.join(".headwater/overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{PAGES}\n"), 1),
        )
        .expect("the overlay writes");
        for (name, title, extra) in [("0001-a.md", "A", first), ("0002-b.md", "B", second)] {
            std::fs::write(
                at.join(shelf).join(name),
                format!("---\ntitle: {title}\nstatus_since: 2026-12-01\nlast_verified: 2026-12-01\nsummary: A fixture document.\n{extra}---\n\n# {title}\n\nA fixture.\n"),
            )
            .expect("the document writes");
        }
        let root = Root { at, shelf };
        root.run(&["taxonomy", "resolve"]);
        assert!(
            root.at.join(".headwater/taxonomy.lock").is_file(),
            "the fixture resolves"
        );
        root
    }

    /// The case of the issue: A is replaced by `target`, and B writes `id`.
    fn replaced(label: &str, shelf: &'static str, target: &str, id: &str) -> Root {
        Root::new(
            label,
            shelf,
            &format!("id: HW-DR-0001\nstatus: superseded\nrelations:\n  superseded_by: {target}\n"),
            &format!("id: {id}\nstatus: current\n"),
        )
    }

    /// Standard output, on one line, so that no wrap splits a message.
    fn run(&self, arguments: &[&str]) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        String::from_utf8_lossy(&output.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn check(&self) -> String {
        self.run(&["check", "--now", NOW])
    }

    fn explain_first(&self) -> String {
        self.run(&["explain", &format!("{}/0001-a.md", self.shelf)])
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.at.join(self.shelf).join(name)).expect("the document reads")
    }

    /// `check --fix`, which leaves both documents as they were.
    fn fix_writes_no_relation(&self) {
        let before = (self.read("0001-a.md"), self.read("0002-b.md"));
        self.run(&["check", "--fix", "--now", NOW]);
        assert_eq!(
            (self.read("0001-a.md"), self.read("0002-b.md")),
            before,
            "{}: `check --fix` writes nothing",
            self.shelf
        );
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The finding, as it opens for the relation of these cases.
const UNRESOLVED: &str =
    "relation.target.unresolved (OB-REL-4): `HW-DR-0001` declares `superseded_by:";

#[test]
fn a_blank_target_binds_to_no_document_of_a_kind_with_a_scheme() {
    a_blank_target_binds_to_nothing(&SHELVES[..1]);
}

#[test]
fn a_blank_target_binds_to_no_document_of_a_kind_with_no_scheme() {
    a_blank_target_binds_to_nothing(&SHELVES[1..]);
}

fn a_blank_target_binds_to_nothing(shelves: &[&'static str]) {
    for &shelf in shelves {
        for (label, target, id) in [
            ("empty", "\"\"", "\"\""),
            ("spaces", "\"  \"", "\"  \""),
            ("tab", "\"\\t\"", "\"\\t\""),
            ("item", "[\"\"]", "\"\""),
            ("blank-former", "\"\"", "HW-DR-0002\nformer_ids: [\"\"]"),
            ("mapping", "[{to: \"\"}]", "\"\""),
        ] {
            let root = Root::replaced(label, shelf, target, id);
            let check = root.check();
            assert!(
                check.contains(UNRESOLVED),
                "{shelf} {label}: the blank target is reported\n{check}"
            );
            let explain = root.explain_first();
            assert!(
                explain.contains("superseded_by") && !explain.contains("0002-b.md"),
                "{shelf} {label}: `explain` names no replacement\n{explain}"
            );
            let blank = root.run(&["explain", ""]);
            assert!(
                !blank.contains("0002-b.md"),
                "{shelf} {label}: a blank name finds no document\n{blank}"
            );
            root.fix_writes_no_relation();
        }
    }
}

/// The three neighbors that stay as they were: a real identifier, a former
/// one, and a null target, which declares no edge.
#[test]
fn a_real_a_former_and_a_null_target_read_as_before() {
    for shelf in SHELVES {
        for (label, target, id) in [
            ("real", "HW-DR-0002", "HW-DR-0002"),
            (
                "former",
                "HW-DR-0009",
                "HW-DR-0002\nformer_ids: [HW-DR-0009]",
            ),
        ] {
            let root = Root::replaced(label, shelf, target, id);
            let check = root.check();
            assert!(!check.contains(UNRESOLVED), "{shelf} {label}\n{check}");
            let explain = root.explain_first();
            assert!(explain.contains("0002-b.md"), "{shelf} {label}\n{explain}");
            root.run(&["check", "--fix", "--now", NOW]);
            let second = root.read("0002-b.md");
            assert!(
                second.contains("supersedes") && second.contains("HW-DR-0001"),
                "{shelf} {label}: the other half is written\n{second}"
            );
        }
        let root = Root::replaced("null", shelf, "", "\"\"");
        let check = root.check();
        assert!(!check.contains(UNRESOLVED), "{shelf} null\n{check}");
        root.fix_writes_no_relation();
    }
}
