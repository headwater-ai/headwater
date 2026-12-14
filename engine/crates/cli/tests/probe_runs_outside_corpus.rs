// SPDX-License-Identifier: Apache-2.0
//! This repository's probe transcripts are outside its corpus (#2227).
//!
//! # The defect this target exists for
//!
//! `docs/probe-runs/` holds about 60 MB of recorded sessions, each typed
//! `probe_transcript`. Every verb that walked the corpus read, hashed and parsed
//! them, and no rule of this corpus needs what is in them: other records cite a
//! transcript as evidence, and nothing else reads one. The owner ruled on
//! 2026-12-04 that the folder leaves the corpus and stays in the repository, and
//! `docs/probe-results/`, the grades the emitter derives from those transcripts,
//! leaves with it. `.headwater/taxonomy.yml` declares both under
//! `corpus.exclude`.
//!
//! # The case
//!
//! One transcript is edited in a copy of this repository's declarations and
//! corpus. `headwater check --strict --verbose` writes the same standard output before and
//! after the edit, the `tree` digest in its header included, and exits the same.
//! The resolved lock does not move. The census types no `probe_transcript` and
//! reports every file under each of the two folders as excluded. Standard error
//! is not compared, because the cache statistic there moves with the edit.
//!
//! Before the exclusion, the same edit moved the `tree` digest, so the two
//! outputs differed.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository this test tree sits in.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// What a run printed, with the two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
}

/// A copy of this repository's `.headwater/` and `docs/`, with a stub for each
/// path outside the corpus root that the overlay names.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-probe-runs-outside-corpus-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");

        let repository = repository();
        // The check cache and the fetched model files are not committed, so the
        // copy leaves them out and the first run starts from nothing.
        copy(
            &repository.join(".headwater"),
            &at.join(".headwater"),
            &["cache", "models"],
        );
        copy(&repository.join("docs"), &at.join("docs"), &[]);
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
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
                .expect("the directory is there");
            std::fs::write(to, "# A stub\n\nThis file stands in for the real one.\n")
                .expect("the stub writes");
        }
        Root { at }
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
        }
    }

    fn lock(&self) -> Vec<u8> {
        std::fs::read(self.at.join(".headwater/taxonomy.lock")).expect("the lock reads")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn copy(from: &Path, to: &Path, skip: &[&str]) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        if skip.iter().any(|name| entry.file_name() == *name) {
            continue;
        }
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry has a type").is_dir() {
            copy(&entry.path(), &target, &[]);
        } else {
            std::fs::copy(entry.path(), &target).expect("the file copies");
        }
    }
}

/// The line of the census section that counts one kind, if there is one.
fn typed_line<'a>(out: &'a str, kind: &str) -> Option<&'a str> {
    let wanted = format!(" typed {kind}");
    out.lines().find(|line| line.trim_end().ends_with(&wanted))
}

/// The files of the copy under one folder of the corpus root.
fn files_under(root: &Path, folder: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root.join(folder))
        .expect("the folder reads")
        .map(|entry| entry.expect("the entry reads").file_name())
        .map(|name| format!("{folder}/{}", name.to_string_lossy()))
        .collect();
    names.sort();
    names
}

#[test]
fn an_edited_transcript_moves_nothing_a_check_reports() {
    let root = Root::new("edit");
    let lock_before = root.lock();
    let before = root.run(&["check", "--strict", "--verbose"]);

    assert_eq!(
        typed_line(&before.out, "probe_transcript"),
        None,
        "the census types no transcript"
    );
    for folder in ["docs/probe-runs", "docs/probe-results"] {
        let files = files_under(&root.at, folder);
        assert!(!files.is_empty(), "{folder} holds files in the copy");
        let lines: Vec<&str> = before.out.lines().collect();
        for file in &files {
            let at = lines
                .iter()
                .position(|line| line.trim() == file)
                .unwrap_or_else(|| panic!("the census lists {file}"));
            assert_eq!(
                lines.get(at + 1).map(|line| line.trim()),
                Some(format!("excluded: {folder}/**").as_str()),
                "the census reports {file} as excluded"
            );
        }
    }

    let transcript = files_under(&root.at, "docs/probe-runs")
        .into_iter()
        .find(|name| !name.ends_with("README.md"))
        .expect("the copy holds a transcript");
    let path = root.at.join(&transcript);
    let mut text = std::fs::read_to_string(&path).expect("the transcript reads");
    text.push_str("\nAn edit that no rule of this corpus reads.\n");
    std::fs::write(&path, text).expect("the transcript writes");

    let after = root.run(&["check", "--strict", "--verbose"]);
    assert_eq!(after.code, before.code, "the exit status does not move");
    assert!(
        after.out == before.out,
        "standard output, its tree digest included, does not move when {transcript} is edited"
    );
    assert_eq!(root.lock(), lock_before, "the lock does not move");
}
