// SPDX-License-Identifier: Apache-2.0
//! The label that a builder gives one build of the engine, on the binary that
//! was built with it and on the binary that was built without it (#2734,
//! HW-DR-0195).
//!
//! # Why this is a target of its own
//!
//! The label is a fact of the build, so no case can set it on a binary that is
//! already built. CI runs this file twice. The suite runs it with no label,
//! and one step after it runs
//!
//!     HEADWATER_BUILD_LABEL=acme-r3 cargo test -p headwater-cli --locked --test build_label
//!
//! As a module of `tests/main.rs`, that second run would compile every test of
//! the crate again.
//!
//! # Where the expectation comes from
//!
//! `cargo test` passes the variable to the build and to this process, so each
//! case reads it from the environment at run time. A case that read
//! `release::BUILD_LABEL` would compare the constant with itself, and an engine
//! that ignored the variable would pass.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The label this run was asked to build with.
fn label() -> Option<String> {
    std::env::var("HEADWATER_BUILD_LABEL").ok()
}

/// How the report names the build of this engine.
fn this_build() -> String {
    match label() {
        Some(label) => format!("with the build label {label:?}"),
        None => "with no build label".to_string(),
    }
}

/// A copy of the small corpus that `tests/printed.rs` runs over, which a
/// strict check passes. It is removed when this value is dropped.
struct Root(PathBuf);

impl Root {
    fn new(case: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-build-label-{}-{case}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        copy(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/printed/trees/base"),
            &at,
        );
        Root(at)
    }

    /// Write `line` into the declaration as the fixture holds it, so a second
    /// call replaces what the first one wrote.
    fn declare(&self, line: &str) {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/printed/trees/base/.headwater/taxonomy.yml");
        let text = std::fs::read_to_string(fixture).expect("the declaration reads");
        let written = text.replacen("\ncorpus:", &format!("\n{line}\n\ncorpus:"), 1);
        assert_ne!(written, text, "the declaration has a corpus block");
        std::fs::write(self.0.join(".headwater/taxonomy.yml"), written)
            .expect("the declaration writes");
    }

    fn check(&self, more: &[&str]) -> Ran {
        let root = self.0.to_str().expect("the scratch path is text");
        let mut arguments = vec!["check", "--root", root];
        arguments.extend(more);
        ran(&arguments)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry has a type").is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("the fixture copies");
        }
    }
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

fn ran(arguments: &[&str]) -> Ran {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .current_dir(std::env::temp_dir())
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// `--build-label` prints the label this binary was built with, on one line,
/// and needs no corpus. With no label it prints nothing on standard output and
/// one sentence on standard error, and it exits 0 in both cases.
#[test]
fn the_build_label_flag_prints_the_label_of_this_build() {
    for arguments in [
        &["--build-label"][..],
        &["check", "--build-label"][..],
        &["--build-label", "--root", "/nonexistent"][..],
    ] {
        let ran = ran(arguments);
        assert_eq!(ran.code, Some(0), "{arguments:?}: {ran:?}");
        match label() {
            Some(label) => {
                assert_eq!(ran.out, format!("{label}\n"), "{arguments:?}");
                assert_eq!(ran.err, "", "{arguments:?}");
            }
            None => {
                assert_eq!(ran.out, "", "{arguments:?}");
                assert_eq!(
                    ran.err, "headwater: this engine was built with no build label\n",
                    "{arguments:?}"
                );
            }
        }
    }
}

/// The label never joins the version. `--version` prints the version alone on
/// either binary, and a command line that asks for both facts is refused.
#[test]
fn the_version_flag_prints_the_version_alone_on_either_build() {
    for flag in ["--version", "-V"] {
        let version = ran(&[flag]);
        assert_eq!(version.code, Some(0), "{flag}: {version:?}");
        assert_eq!(
            version.out,
            format!("{}\n", headwater_resolve::release::ENGINE),
            "{flag}"
        );
        assert_eq!(version.err, "", "{flag}");
    }
    let both = ran(&["--version", "--build-label"]);
    assert_eq!(both.code, Some(1), "{both:?}");
    assert_eq!(both.out, "", "{both:?}");
}

/// A corpus that asks for a label passes a strict check of the engine that
/// carries it, and fails one of an engine with another label or with none. A
/// corpus that asks for no label hears nothing from either build.
#[test]
fn a_strict_check_passes_only_on_the_build_that_the_corpus_asks_for() {
    let root = Root::new("strict");
    let plain = root.check(&["--strict"]);
    assert_eq!(plain.code, Some(0), "{plain:?}");
    assert!(
        !plain.err.contains("this corpus asks for engine"),
        "a corpus with no label hears nothing: {}",
        plain.err
    );
    for asked in ["acme-r3", "acme-r4", "ACME-R3", "acme-r"] {
        root.declare(&format!("engine_label: {asked}"));
        let met = label().as_deref() == Some(asked);
        let strict = root.check(&["--strict"]);
        let advisory = root.check(&[]);
        assert_eq!(
            strict.code,
            Some(if met { 0 } else { 1 }),
            "{asked}: {strict:?}"
        );
        assert_eq!(advisory.code, Some(0), "{asked}: {advisory:?}");
        let expected = format!(
            "headwater: this corpus asks for engine build {asked:?} in .headwater/taxonomy.yml, \
             and this is engine {} {}",
            headwater_resolve::release::ENGINE,
            this_build()
        );
        for run in [&strict, &advisory] {
            let lines: Vec<&str> = run
                .err
                .lines()
                .filter(|line| line.contains("this corpus asks for engine"))
                .collect();
            match met {
                true => assert!(lines.is_empty(), "{asked}: {lines:?}"),
                false => assert_eq!(lines, vec![expected.as_str()], "{asked}"),
            }
        }
    }
}

/// A load that is refused after the declaration read compares the label too.
/// The engine that carries the label says nothing about it beside the refusal,
/// and every other one reports it.
#[test]
fn a_later_refusal_of_the_load_reports_the_label_only_where_it_is_unmet() {
    let root = Root::new("refused");
    for asked in ["acme-r3", "acme-r4"] {
        root.declare(&format!("engine_label: {asked}\n\nharvests: 3"));
        let refused = root.check(&[]);
        assert_eq!(refused.code, Some(1), "{asked}: {refused:?}");
        assert!(
            refused
                .err
                .contains("the pinned export declarations did not read"),
            "{asked}: {refused:?}"
        );
        assert_eq!(
            refused.err.contains("this corpus asks for engine"),
            label().as_deref() != Some(asked),
            "{asked}: {}",
            refused.err
        );
    }
}
