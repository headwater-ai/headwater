// SPDX-License-Identifier: Apache-2.0
//! The corpus namespace that `.headwater/taxonomy.yml` states, and the
//! top-level `x-` keys of that file, which belong to the adopter (#2579).
//!
//! # The defect this target exists for
//!
//! A repository that takes a flattened package from its organization has
//! nothing of its own to declare but a prefix. It wrote an overlay file for
//! that one line, because the overlay was the only place that could carry the
//! corpus namespace. An adopter also keeps settings of their own tools beside
//! the declaration, and nothing said which keys a later engine leaves alone.
//!
//! # Why these cases drive the binary
//!
//! Each claim is about a sequence of commands: what `resolve` writes, what
//! `check --strict` then makes of an edit that nobody resolved, and what a
//! report says. The merge itself is held by `corpus_namespace.rs` in the
//! resolver crate.

use std::path::{Path, PathBuf};
use std::process::Command;

const DECLARATION: &str = ".headwater/taxonomy.yml";
const OVERLAY: &str = ".headwater/overlay.yml";
const LOCK: &str = ".headwater/taxonomy.lock";
const STANDARD: &str = ".headwater/packages/headwater-standard";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch corpus that removes itself, named for the case that made it.
struct Corpus(PathBuf);

impl Drop for Corpus {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// Both streams, each run of whitespace folded to one space, so a sentence
    /// reads as one wherever a report wrapped it.
    fn flat(&self) -> String {
        format!("{} {}", self.out, self.err)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl Corpus {
    /// An empty scratch directory.
    fn scratch(label: &str) -> Corpus {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-declared-namespace-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Corpus(at)
    }

    /// A corpus of one page that takes the vendored `headwater/standard`.
    ///
    /// `declared` is the text after `namespace: ` in the `corpus:` block, and
    /// `overlay` is the text of the overlay file. With no overlay, the
    /// declaration has no `overlay:` line and the file is not there.
    fn new(label: &str, declared: Option<&str>, overlay: Option<&str>) -> Corpus {
        let corpus = Corpus::scratch(label);
        copy(&repository().join(STANDARD), &corpus.0.join(STANDARD));
        corpus.write("docs/a.md", "# A page\n\nOne page of prose.\n");
        if let Some(text) = overlay {
            corpus.write(OVERLAY, text);
        }
        corpus.declare(declared, overlay.is_some());
        corpus
    }

    fn declare(&self, declared: Option<&str>, overlay: bool) {
        let manifest = self.read(&format!("{STANDARD}/package.yml"));
        let version = manifest
            .lines()
            .find_map(|line| line.strip_prefix("version: "))
            .expect("the manifest declares a version");
        let overlay = match overlay {
            true => format!("  overlay: {OVERLAY}\n"),
            false => String::new(),
        };
        let namespace = declared.map_or(String::new(), |value| format!("  namespace: {value}\n"));
        self.write(
            DECLARATION,
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {version}\n{overlay}\
                 corpus:\n  root: docs\n{namespace}"
            ),
        );
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.0.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the parent is made");
        std::fs::write(to, text).expect("the file writes");
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.0.join(path)).expect("the file reads")
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.0)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Run a command that has to exit 0.
    fn passes(&self, arguments: &[&str]) -> Ran {
        let ran = self.run(arguments);
        assert_eq!(
            ran.code,
            Some(0),
            "`headwater {}` exits 0:\n{}{}",
            arguments.join(" "),
            ran.out,
            ran.err
        );
        ran
    }

    /// `check --strict` fails on `taxonomy.lock.stale` at the declaration, and
    /// gives back the report.
    fn is_stale(&self) -> String {
        let ran = self.run(&["check", "--strict"]);
        let text = ran.flat();
        assert_eq!(ran.code, Some(1), "the strict check fails: {text}");
        assert!(
            text.contains("taxonomy.lock.stale")
                && text.contains("`.headwater/taxonomy.yml` no longer matches"),
            "the finding is on the declaration: {text}"
        );
        text
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination is made");
    for entry in std::fs::read_dir(from).expect("the source reads") {
        let entry = entry.expect("the entry reads").path();
        let target = to.join(entry.file_name().expect("it has a name"));
        match entry.is_dir() {
            true => copy(&entry, &target),
            false => {
                std::fs::copy(&entry, &target).expect("the file copies");
            }
        }
    }
}

/// **The decisive case.** The declaration states the namespace and there is no
/// overlay, so the corpus resolves and passes. The declaration is no source of
/// the lock, so an edit of the value that nobody resolved must still be found:
/// otherwise every check reads the old prefix and says nothing.
#[test]
fn a_declared_namespace_with_no_overlay_resolves_and_a_change_of_it_makes_the_lock_stale() {
    let corpus = Corpus::new("decisive", Some("ACME"), None);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["taxonomy", "resolve", "--check"]);
    corpus.passes(&["taxonomy", "validate"]);
    corpus.passes(&["check", "--strict"]);

    corpus.declare(Some("BETA"), false);
    let text = corpus.is_stale();
    assert!(
        text.contains("`BETA`") && text.contains("`ACME`"),
        "the finding names both values: {text}"
    );

    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["check", "--strict"]);
}
