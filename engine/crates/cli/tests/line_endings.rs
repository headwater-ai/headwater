// SPDX-License-Identifier: Apache-2.0
//! The decisive fixture for line endings in a recorded digest (#2277, #2224).
//!
//! # The defect this target exists for
//!
//! A `governs` stamp, a lock source digest and a digest pin are each written
//! in one clone and compared in another. Before #2277 each one hashed the
//! bytes in the working tree, so a clone that git checked out with CRLF line
//! endings (`core.autocrlf=true`, the Windows default) read a stamp written in
//! an LF clone as suspect, and a lock resolved in an LF clone as stale. The
//! adopter trial met 36 suspect edges in one file for this reason alone.
//!
//! # The rule these cases hold
//!
//! A file with no NUL byte is text and is hashed in LF form. A file with a NUL
//! is hashed byte for byte. A stamp in the earlier form, which is the raw
//! digest of today's bytes, passes at `Info`, and the next `--fix` rewrites it.
//!
//! # Why these cases drive the binary
//!
//! The claim is about what a stamp written by one run reads as in another
//! tree, so each case writes the stamp with `check --fix --baseline`, changes
//! the tree, and reads it with `check`. The `autocrlf` case makes the second
//! tree with git itself, which converts on checkout on every platform.

use crate::common;

use common::Root;
use std::path::Path;
use std::process::Command;

const DOCUMENT: &str = "docs/interfaces/thing.md";
/// A non-Markdown file under the corpus root, which #2237 clause 1 names.
const TARGET: &str = "docs/interfaces/data/a.sql";

const LF: &[u8] = b"select 1;\nselect 2;\n";
const CRLF: &[u8] = b"select 1;\r\nselect 2;\r\n";

/// The sections an interface contract requires, each with one sentence, so
/// that `check --strict` over the scratch root passes and a case can read its
/// exit status.
const SECTIONS: &str = "\n## Synopsis\n\nThe file holds two queries.\n\n## Description\n\n\
                        The file is data.\n\n## Preconditions\n\nThe file exists.\n\n\
                        ## Options\n\nThe file takes no option.\n\n## Exit status\n\n\
                        The file has no exit status.\n\n## Environment\n\n\
                        The file reads no variable.\n\n## Files\n\nThe file is one file.\n\n\
                        ## See also\n\nThe file names no other page.\n";

/// A scratch root that holds one interface contract with one unstamped
/// `governs` entry onto `TARGET`, which holds `bytes`.
fn governed(label: &str, bytes: &'static [u8]) -> Root {
    Root::shaped(label, |at| {
        std::fs::create_dir_all(at.join("docs/interfaces/data")).expect("the shelf is made");
        std::fs::write(
            at.join(DOCUMENT),
            format!(
                "---\nid: HW-IFACE-thing\nstatus: current\nstatus_since: 2026-12-06\n\
                 summary: \"A fixture contract that governs one data file.\"\n\
                 last_verified: 2026-12-06\ntitle: \"thing\"\nrelations:\n  governs:\n    \
                 - {TARGET}\n---\n\n# thing\n\nA fixture contract for #2277.\n{SECTIONS}"
            ),
        )
        .expect("the contract writes");
        std::fs::write(at.join(TARGET), bytes).expect("the target writes");
    })
}

fn contract(root: &Root) -> String {
    std::fs::read_to_string(root.at.join(DOCUMENT)).expect("the contract reads")
}

/// The report of one run with every line break taken out, so a finding the
/// text report wraps reads as one line.
fn flat(out: &str) -> String {
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How many findings of `rule` the text report holds.
fn count(out: &str, rule: &str) -> usize {
    severities(out, rule).len()
}

/// The severity of each finding of `rule` in the text report, read from the
/// line above it, which names the path and the severity.
fn severities(out: &str, rule: &str) -> Vec<&'static str> {
    let lines: Vec<&str> = out.lines().collect();
    lines
        .windows(2)
        .filter(|pair| pair[1].trim_start().starts_with(&format!("{rule} (")))
        .map(|pair| {
            ["error", "warn", "info"]
                .into_iter()
                .find(|level| pair[0].trim_end().ends_with(level))
                .unwrap_or("unknown")
        })
        .collect()
}

fn stamp(root: &Root) -> String {
    let fixed = root.run(&["check", "--fix", "--baseline"]);
    assert_eq!(fixed.code, Some(0), "{fixed:?}");
    let text = contract(root);
    assert!(text.contains("verified_revision: sha256:"), "{text}");
    text
}

/// A stamp written over one form of a text and read over the other names no
/// move, in either direction, and `--strict` passes.
#[test]
fn a_change_of_line_endings_alone_is_not_suspect() {
    for (label, before, after) in [("crlf-to-lf", CRLF, LF), ("lf-to-crlf", LF, CRLF)] {
        let root = governed(label, before);
        stamp(&root);
        std::fs::write(root.at.join(TARGET), after).expect("the target writes");
        let checked = root.run(&["check", "--strict"]);
        assert_eq!(checked.code, Some(0), "{label}: {checked:?}");
        assert_eq!(
            count(&checked.out, "relation.target.suspect"),
            0,
            "{label}: {}",
            checked.out
        );
    }
}

/// One changed byte of content is still a move, in either form (#2237
/// clause 1, and the LF case passed before #2277 and must keep passing).
#[test]
fn a_changed_content_byte_is_still_suspect() {
    for (label, form, changed) in [
        ("lf-content", LF, &b"select 1;\nselect 3;\n"[..]),
        ("crlf-content", CRLF, &b"select 1;\r\nselect 3;\r\n"[..]),
    ] {
        let root = governed(label, form);
        stamp(&root);
        std::fs::write(root.at.join(TARGET), changed).expect("the target writes");
        let checked = root.run(&["check"]);
        assert_eq!(
            severities(&checked.out, "relation.target.suspect"),
            ["warn"],
            "{label}: {}",
            checked.out
        );
    }
}

/// A binary that holds a NUL is hashed byte for byte, so a CRLF in it that
/// turns into an LF is a move.
#[test]
fn a_binary_with_a_nul_is_hashed_byte_for_byte() {
    let root = governed("binary", b"a\0b\r\nc\n");
    stamp(&root);
    std::fs::write(root.at.join(TARGET), b"a\0b\nc\n").expect("the target writes");
    let checked = root.run(&["check"]);
    assert_eq!(
        severities(&checked.out, "relation.target.suspect"),
        ["warn"],
        "{}",
        checked.out
    );
}

/// The digest an engine before #2277 wrote for `bytes` under `path`: the
/// manifest of one line over the raw digest of the bytes.
fn legacy(path: &str, bytes: &[u8]) -> String {
    let manifest = format!("{path}\0{}\n", headwater_hash::digest(bytes));
    headwater_hash::digest(manifest.as_bytes())
}

/// A stamp in the earlier form over today's bytes passes at `Info` with a
/// patch. `--fix` rewrites it to the current form and keeps the baseline
/// marker, and a second `--fix` writes nothing.
#[test]
fn a_legacy_stamp_passes_at_info_and_fix_rewrites_it() {
    let root = governed("legacy", CRLF);
    let stamped = stamp(&root);
    let old = legacy(TARGET, CRLF);
    let current = legacy(TARGET, LF);
    assert!(stamped.contains(&current), "{stamped}");
    std::fs::write(root.at.join(DOCUMENT), stamped.replace(&current, &old))
        .expect("the contract writes");

    let checked = root.run(&["check"]);
    assert_eq!(
        severities(&checked.out, "relation.target.suspect"),
        ["info"],
        "{}",
        checked.out
    );
    assert!(
        flat(&checked.out).contains("in the earlier form"),
        "{}",
        checked.out
    );

    let fixed = root.run(&["check", "--fix"]);
    assert_eq!(fixed.code, Some(0), "{fixed:?}");
    let text = contract(&root);
    assert!(text.contains(&current), "{text}");
    assert!(!text.contains(&old), "{text}");
    assert_eq!(text.matches("verified_as: baseline").count(), 1, "{text}");

    let again = root.run(&["check", "--fix"]);
    assert_eq!(again.code, Some(0), "{again:?}");
    assert_eq!(contract(&root), text, "a second run changed the contract");
    let quiet = root.run(&["check"]);
    assert_eq!(
        count(&quiet.out, "relation.target.suspect"),
        0,
        "{}",
        quiet.out
    );
}

/// A stamp in the earlier form over bytes that have changed since is no
/// legacy digest of today's bytes, so it is a move at `warn`, in either form
/// of the changed bytes.
#[test]
fn a_legacy_stamp_over_changed_bytes_is_still_suspect() {
    for (label, changed) in [
        ("legacy-moved-crlf", &b"select 1;\r\nselect 3;\r\n"[..]),
        ("legacy-moved-lf", &b"select 1;\nselect 3;\n"[..]),
    ] {
        let root = governed(label, CRLF);
        let stamped = stamp(&root);
        let text = stamped.replace(&legacy(TARGET, LF), &legacy(TARGET, CRLF));
        std::fs::write(root.at.join(DOCUMENT), text).expect("the contract writes");
        std::fs::write(root.at.join(TARGET), changed).expect("the target writes");
        let checked = root.run(&["check"]);
        assert_eq!(
            severities(&checked.out, "relation.target.suspect"),
            ["warn"],
            "{label}: {}",
            checked.out
        );
    }
}

/// Every file under `.headwater/` the lock reads, rewritten with CRLF line
/// endings.
fn crlf_declarations(at: &Path) {
    let mut stack = vec![at.join(".headwater")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("the directory lists") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.file_name().is_some_and(|name| name == "taxonomy.lock") {
                continue;
            }
            let bytes = std::fs::read(&path).expect("the file reads");
            if bytes.contains(&0) {
                continue;
            }
            let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
            std::fs::write(&path, text.replace('\n', "\r\n")).expect("the file writes");
        }
    }
}

/// A lock resolved from LF sources is not stale over the same sources in
/// CRLF form, and `taxonomy resolve --check` agrees (#2224 clause 1).
#[test]
fn a_lock_reads_crlf_sources_as_the_lf_ones_it_was_resolved_from() {
    let root = governed("lock", LF);
    let lock = std::fs::read(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads");
    crlf_declarations(&root.at);
    let checked = root.run(&["check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
    assert_eq!(
        count(&checked.out, "taxonomy.lock.stale"),
        0,
        "{}",
        checked.out
    );
    assert_eq!(
        count(&checked.out, "taxonomy.pin.diverged"),
        0,
        "{}",
        checked.out
    );
    let resolved = root.run(&["taxonomy", "resolve", "--check"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let rewritten = root.run(&["taxonomy", "resolve"]);
    assert_eq!(rewritten.code, Some(0), "{rewritten:?}");
    assert_eq!(
        std::fs::read(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads"),
        lock,
        "a resolve over CRLF sources wrote another lock"
    );
}

/// A lock written before #2224 over CRLF sources, which recorded the raw
/// digest of each, passes at `Info` and names the resolve.
#[test]
fn a_legacy_lock_digest_passes_at_info() {
    let root = governed("lock-legacy", LF);
    crlf_declarations(&root.at);
    let path = root.at.join(".headwater/taxonomy.lock");
    let lock = std::fs::read_to_string(&path).expect("the lock reads");
    let overlay = std::fs::read(root.at.join(".headwater/overlay.yml")).expect("it reads");
    let new = headwater_hash::content_digest(&overlay);
    let old = headwater_hash::digest(&overlay);
    assert_ne!(new, old);
    assert!(lock.contains(&new), "the lock records the overlay");
    std::fs::write(&path, lock.replace(&new, &old)).expect("the lock writes");
    let checked = root.run(&["check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
    assert_eq!(
        severities(&checked.out, "taxonomy.lock.stale"),
        ["info"],
        "{}",
        checked.out
    );
    let report = flat(&checked.out);
    assert!(report.contains("in the earlier form"), "{report}");
    assert!(report.contains("headwater taxonomy resolve"), "{report}");
}

/// The lines of a text report without the digest of the `tree` block, which
/// is a digest of the working tree's raw bytes for the read set of one clone,
/// and no value any clone commits.
fn without_tree(out: &str) -> Vec<&str> {
    let lines: Vec<&str> = out.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter(|(index, _)| *index == 0 || lines[index - 1] != "tree")
        .map(|(_, line)| *line)
        .collect()
}

/// The path with a Windows verbatim prefix taken off, because git for Windows
/// refuses `\\?\C:\...` as a clone target ("could not create work tree dir").
/// `\\?\UNC\server\share` becomes `\\server\share`. Any other path, and every
/// path on a system that has no such prefix, is returned as it is.
fn plain(path: &Path) -> std::path::PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        std::path::PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        std::path::PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

#[test]
fn a_verbatim_path_is_given_to_git_without_its_prefix() {
    assert_eq!(plain(Path::new(r"\\?\C:\Temp\a")), Path::new(r"C:\Temp\a"));
    assert_eq!(
        plain(Path::new(r"\\?\UNC\s\share\a")),
        Path::new(r"\\s\share\a")
    );
    assert_eq!(plain(Path::new("/srv/a")), Path::new("/srv/a"));
}

fn git(at: &Path, arguments: &[&str]) {
    let at = &plain(at);
    let ran = Command::new("git")
        .arg("-C")
        .arg(at)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.org",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(arguments)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("git runs");
    assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
}

/// A clone that git checks out with `core.autocrlf=true` reads the stamps,
/// the lock and every other recorded digest as the LF clone does: `check
/// --strict` passes in both, with the same report (#2224 clause 2).
#[test]
fn an_autocrlf_clone_reads_as_the_lf_clone() {
    let root = governed("autocrlf", LF);
    stamp(&root);
    git(&root.at, &["init", "-q", "-b", "main"]);
    git(&root.at, &["add", "-A"]);
    git(&root.at, &["commit", "-q", "-m", "fixture"]);
    let lf = root.run(&["check", "--strict"]);
    let errors: Vec<&str> = lf
        .out
        .lines()
        .filter(|line| line.ends_with("error"))
        .collect();
    assert_eq!(lf.code, Some(0), "{errors:?}");
    assert_eq!(count(&lf.out, "relation.target.suspect"), 0, "{}", lf.out);

    let mut name = root.at.file_name().expect("a name").to_os_string();
    name.push("-clone");
    let clone = Root {
        at: root.at.with_file_name(name),
    };
    let _ = std::fs::remove_dir_all(&clone.at);
    let ran = Command::new("git")
        .args(["-c", "core.autocrlf=true", "clone", "-q"])
        .arg(plain(&root.at))
        .arg(plain(&clone.at))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("git runs");
    assert!(ran.status.success(), "{ran:?}");
    let converted = std::fs::read(clone.at.join(TARGET)).expect("the clone holds the target");
    assert_eq!(converted, CRLF, "git did not convert on checkout");

    let crlf = clone.run(&["check", "--strict"]);
    assert_eq!(crlf.code, lf.code, "{crlf:?}");
    let (lf_lines, crlf_lines) = (without_tree(&lf.out), without_tree(&crlf.out));
    let differ: Vec<(&&str, &&str)> = lf_lines
        .iter()
        .zip(&crlf_lines)
        .filter(|(a, b)| a != b)
        .collect();
    assert!(
        differ.is_empty() && lf_lines.len() == crlf_lines.len(),
        "the two clones report differently: {differ:?}"
    );
    let resolved = clone.run(&["taxonomy", "resolve", "--check"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
}
