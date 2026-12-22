// SPDX-License-Identifier: Apache-2.0
//! What `headwater new` writes for a kind that owes a section only while a
//! facet holds one value, and what `headwater check` then reads (#2374,
//! HW-DR-0182).
//!
//! The scaffolder writes a prompt under each heading a kind requires, and
//! `scaffold.placeholder.unwritten` warns about a prompt left in place. A
//! section owed only in a later state would carry that prompt, and that
//! warning, from the day the document is made until the day it reaches the
//! state. So `new` leaves the section out and names it in its report, and
//! `check` reports it as missing only once the document reaches the state.
//!
//! The case drives the binary, for the reason `new_into_a_folder.rs` gives:
//! the claim is about the file that lands and the run that reads it, and the
//! second `check` reads a warm cache, so a verdict cached before the edit
//! must not survive it.

use std::path::{Path, PathBuf};
use std::process::Command;

/// One kind that owes `Review` only while `status` is `current`, and one
/// that owes it only while the folder its document joins binds `motion_track`
/// to `fast`.
const DECLARED: &str = "
  identifier_schemes.motion_doc_id: {pattern: \"{namespace}-MOT-{seq:04d}\", namespace: HW, allocation: reconcile-first}

  kinds.motion_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: motion_doc_id}
    sections:
      require: [Context]
      require_when:
        Review: {status: current}

  shelves.motion_docs:
    title: The motions
    path: docs/motions/**
    homogeneous: true
    kind: motion_doc

  facets.motion_track:
    values: [fast, slow]
    volatility: stable
    guidance:
      fast: the motion skips the open period
      slow: the motion waits out the open period

  identifier_schemes.track_doc_id: {pattern: \"{namespace}-TRK-{seq:04d}\", namespace: HW, allocation: reconcile-first}

  kinds.track_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: track_doc_id}
    sections:
      require: [Context]
      require_when:
        Review: {motion_track: fast}

  shelves.track_docs:
    title: The tracked motions
    path: docs/tracks/{motion_track}/**
    homogeneous: true
    kind: track_doc
";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch repository with this repository's taxonomy and the one shelf.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-new-conditional-section-{}-{label}",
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
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            at.join(".headwater/taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(
            overlay.contains("\nadd:\n"),
            "the overlay opens its additions with `add:`, where the scratch kinds go"
        );
        std::fs::write(
            at.join(".headwater/overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{DECLARED}\n"), 1),
        )
        .expect("the overlay writes");
        // One entry under each governed scope this repository declares, for
        // the reason `bound_facet.rs` gives, so a strict run over complete
        // documents exits 0.
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
            ".claude/agents/stub.md",
            ".claude/hooks/stub.md",
            ".claude/skills/stub.md",
            ".githooks/stub.md",
            "engine/crates/stub/src/lib.rs",
            "engine/crates/cli/harness/stub.md",
            "site/stub.md",
            "tools/stub.md",
        ] {
            let to = at.join(entry);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the directory is there");
            std::fs::write(to, "# A stub\n\nThis file stands in for the real one.\n")
                .expect("the stub writes");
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

    /// `new <kind> --title <title>` with a summary and a pinned date, then
    /// `extra`.
    fn new_document(&self, kind: &str, title: &str, extra: &[&str]) -> Ran {
        let mut arguments = vec![
            "new",
            kind,
            "--title",
            title,
            "--summary",
            "A motion that owes its review once it is current.",
            "--now",
            "2026-12-16",
        ];
        arguments.extend_from_slice(extra);
        self.run(&arguments)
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

const RULE: &str = "section.required.missing";

/// The findings of `rule` that a text `check` report gives at `path`, each as
/// its message, joined from the wrapped lines the report prints it on. The
/// report heads each finding with a line that opens with the path, two spaces
/// in, and indents the rule and its message four spaces in.
fn reported(out: &str, rule: &str, path: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut at_path = false;
    let mut open = false;
    for line in out.lines() {
        if line.starts_with("  ") && !line.starts_with("   ") {
            let head = line.trim_start().split([' ', ':']).next().unwrap_or("");
            at_path = head == path;
            open = false;
            continue;
        }
        let text = line.trim();
        if at_path && line.starts_with("    ") && !line.starts_with("     ") {
            open = text.starts_with(&format!("{rule} "));
            if open {
                found.push(text.to_string());
            }
            continue;
        }
        if open && line.starts_with("      ") {
            let last = found.last_mut().expect("a finding is open");
            last.push(' ');
            last.push_str(text);
        } else {
            open = false;
        }
    }
    found
}

#[test]
fn new_leaves_out_a_section_owed_later_and_check_reports_it_once_owed() {
    let root = Root::new("motion");
    let made = root.new_document("motion_doc", "A motion", &[]);
    assert_eq!(made.code, Some(0), "{}{}", made.out, made.err);
    let report = format!("{}{}", made.out, made.err);
    assert!(
        report.contains("section `Context` — the kind requires it"),
        "{report}"
    );
    assert!(
        report.contains(
            "section `Review` — owed while `status` is `current`, so this run did not write it"
        ),
        "{report}"
    );

    let path = "docs/motions/a-motion.md";
    let written = std::fs::read_to_string(root.at.join(path)).expect("the document is written");
    assert!(written.contains("\n## Context\n"), "{written}");
    assert!(!written.contains("## Review"), "{written}");
    let opening = written
        .lines()
        .find_map(|line| line.strip_prefix("status: "))
        .expect("the document states a status")
        .to_string();
    assert_ne!(opening, "current", "{written}");

    // Twice, so the second run reads the verdicts the first one cached.
    for _ in 0..2 {
        let checked = root.run(&["check"]);
        assert!(
            reported(&checked.out, RULE, path).is_empty(),
            "a document at its opening state owes no Review\n{}",
            checked.out
        );
    }

    std::fs::write(
        root.at.join(path),
        written.replacen(&format!("status: {opening}\n"), "status: current\n", 1),
    )
    .expect("the status is set by hand");
    let checked = root.run(&["check"]);
    let found = reported(&checked.out, RULE, path);
    assert_eq!(found.len(), 1, "{}", checked.out);
    assert!(found[0].contains("`Review`"), "{}", checked.out);
}

/// A value the folder supplies holds a condition, so `new` writes the heading
/// into a fast-track folder and leaves it out of a slow-track one. The folder
/// supplies the value, so the document does not restate it (HW-DR-0139), and
/// a reading of the written fields alone would leave both out.
#[test]
fn new_reads_the_condition_on_the_value_its_folder_binds() {
    let root = Root::new("track");
    let fast = root.new_document(
        "track_doc",
        "A fast motion",
        &["--facet", "motion_track=fast"],
    );
    assert_eq!(fast.code, Some(0), "{}{}", fast.out, fast.err);
    let slow = root.new_document(
        "track_doc",
        "A slow motion",
        &["--facet", "motion_track=slow"],
    );
    assert_eq!(slow.code, Some(0), "{}{}", slow.out, slow.err);

    let fast = std::fs::read_to_string(root.at.join("docs/tracks/fast/a-fast-motion.md"))
        .expect("the fast document is written");
    assert!(!fast.contains("motion_track:"), "{fast}");
    assert!(fast.contains("\n## Review\n"), "{fast}");
    let slow = std::fs::read_to_string(root.at.join("docs/tracks/slow/a-slow-motion.md"))
        .expect("the slow document is written");
    assert!(!slow.contains("## Review"), "{slow}");

    let checked = root.run(&["check"]);
    for path in [
        "docs/tracks/fast/a-fast-motion.md",
        "docs/tracks/slow/a-slow-motion.md",
    ] {
        assert!(
            reported(&checked.out, RULE, path).is_empty(),
            "{path}\n{}",
            checked.out
        );
    }
}

/// `split` writes a section that the entry supplies whatever the condition
/// says, writes a prompt under a section owed at the entry's values, and
/// leaves out a section that is neither supplied nor owed.
#[test]
fn split_writes_a_supplied_or_owed_section_and_leaves_out_the_rest() {
    let root = Root::new("split");
    std::fs::write(
        root.at.join("register.md"),
        "# Motions\n\n| Title | Status | Summary | Review |\n|---|---|---|---|\n\
         | Owed and empty | current | A current motion with no review. | |\n\
         | Not owed and empty | draft | A draft motion with no review. | |\n\
         | Not owed and written | draft | A draft motion with a review. | The board read it. |\n",
    )
    .expect("the register writes");
    let split = root.run(&[
        "split",
        "register.md",
        "--kind",
        "motion_doc",
        "--title",
        "Title",
        "--field",
        "Status=status",
        "--field",
        "Summary=summary",
        "--section",
        "Review",
        "--now",
        "2026-12-16",
        "--mint",
        "--write",
    ]);
    assert_eq!(split.code, Some(0), "{}{}", split.out, split.err);
    let read = |slug: &str| {
        std::fs::read_to_string(root.at.join(format!("docs/motions/{slug}.md")))
            .unwrap_or_else(|_| panic!("{slug} is written\n{}{}", split.out, split.err))
    };
    let owed = read("owed-and-empty");
    assert!(
        owed.contains("\n## Review\n\nTODO write this section.\n"),
        "{owed}"
    );
    let not_owed = read("not-owed-and-empty");
    assert!(!not_owed.contains("## Review"), "{not_owed}");
    let written = read("not-owed-and-written");
    assert!(
        written.contains("\n## Review\n\nThe board read it.\n"),
        "{written}"
    );
}
