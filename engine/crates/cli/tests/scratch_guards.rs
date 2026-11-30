// SPDX-License-Identifier: Apache-2.0
//! Every engine test that makes scratch under the temporary directory removes
//! it when the test panics, and no scratch path is fixed to `/tmp` where
//! `TMPDIR` would serve (#2164, clauses 3 and 4).
//!
//! # The defect this target exists for
//!
//! A test that ends with a `remove_dir_all` call leaves its directory behind
//! when an assertion above that call fails. On 2026-11-30, 20 files of the
//! workspace made a directory under `std::env::temp_dir` and held no `Drop`
//! guard, so each failed run left its trees in the temporary directory. Six
//! scratch paths were fixed to `/tmp` and read no `TMPDIR` at all, so a run
//! that pointed `TMPDIR` at a larger volume still wrote them to the small one.
//!
//! # What this target reads
//!
//! The source text of every `.rs` file under `engine/crates`, outside the
//! recorded `fixtures` directories. It reads text and not the syntax tree,
//! because the two rules are about what a file names:
//!
//! 1. A file that calls `std::env::temp_dir` holds an `impl Drop` whose body
//!    calls a removal. Every such file in this workspace keeps its scratch in a
//!    guard of that shape, and a file whose directory is removed some other
//!    way can hold the guard as well.
//! 2. No string literal is a format string rooted at `/tmp/`, and a file that
//!    builds the bare `/tmp` path does so only inside a function named
//!    `socket_base`. A socket path has a limit of 104 bytes on macOS and 108
//!    on Linux, so a tree that binds a socket can need `/tmp` when `TMPDIR`
//!    is long. `socket_base` takes `TMPDIR` when the socket fits under it,
//!    and `/tmp` only when it does not.

use std::path::{Path, PathBuf};

/// `engine/crates`.
fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every `.rs` file under `dir`, outside `fixtures` and `target`.
fn sources(dir: &Path, into: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("a directory entry reads").path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "fixtures" && name != "target" {
                sources(&path, into);
            }
        } else if name.ends_with(".rs") {
            into.push(path);
        }
    }
}

fn every_source() -> Vec<(String, String)> {
    let root = crates();
    let mut paths = Vec::new();
    sources(&root, &mut paths);
    paths
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let rel = path
                .strip_prefix(&root)
                .expect("under engine/crates")
                .to_string_lossy()
                .into_owned();
            (rel, text)
        })
        .collect()
}

/// Whether `text` holds an `impl Drop` whose body, up to the first line that
/// closes it, calls a function whose name holds `remove`: `remove_dir_all`,
/// `remove_file`, or a helper such as `remove_all` in `merge_driver.rs` that
/// retries the removal.
fn has_removing_guard(text: &str) -> bool {
    let opener = concat!("impl ", "Drop for ");
    let lines: Vec<&str> = text.lines().collect();
    lines.iter().enumerate().any(|(i, line)| {
        let Some(at) = line.find(opener) else {
            return false;
        };
        let indent = &line[..at];
        let close = format!("{indent}}}");
        lines[i + 1..]
            .iter()
            .take_while(|body| **body != close)
            .any(|body| body.contains("remove"))
    })
}

/// The files that call `std::env::temp_dir` and hold no guard that removes
/// a path.
fn unguarded(sources: &[(String, String)]) -> Vec<String> {
    let call = concat!("temp_dir", "()");
    sources
        .iter()
        .filter(|(_, text)| text.contains(call) && !has_removing_guard(text))
        .map(|(rel, _)| rel.clone())
        .collect()
}

/// Each place a scratch path is fixed to `/tmp` outside `socket_base`, as
/// `file:line`.
fn fixed_to_tmp(sources: &[(String, String)]) -> Vec<String> {
    let rooted = concat!("\"/", "tmp/");
    let bare = concat!("PathBuf::from(\"/", "tmp\")");
    let base = concat!("fn ", "socket_base");
    let mut found = Vec::new();
    for (rel, text) in sources {
        let mut in_base = false;
        let mut base_indent = String::new();
        for (n, line) in text.lines().enumerate() {
            if line.contains(base) {
                in_base = true;
                base_indent = line[..line.len() - line.trim_start().len()].to_string();
            } else if in_base && *line == format!("{base_indent}}}") {
                in_base = false;
            }
            let formatted = line.match_indices(rooted).any(|(at, _)| {
                let rest = &line[at + 1..];
                let end = rest.find('"').unwrap_or(rest.len());
                rest[..end].contains('{')
            });
            if formatted || (line.contains(bare) && !in_base) {
                found.push(format!("{rel}:{}", n + 1));
            }
        }
    }
    found
}

#[test]
fn every_file_that_makes_scratch_under_the_temporary_directory_removes_it_in_a_guard() {
    let unguarded = unguarded(&every_source());
    assert!(
        unguarded.is_empty(),
        "these files make scratch under std::env::temp_dir and hold no Drop guard that \
         removes it, so a failed test leaves its tree behind (#2164):\n  {}",
        unguarded.join("\n  ")
    );
}

#[test]
fn no_scratch_path_is_fixed_to_tmp_outside_socket_base() {
    let fixed = fixed_to_tmp(&every_source());
    assert!(
        fixed.is_empty(),
        "these lines fix a scratch path to /tmp and read no TMPDIR; take the base from \
         std::env::temp_dir, or from a socket_base function where the tree binds a \
         socket (#2164):\n  {}",
        fixed.join("\n  ")
    );
}

/// The two readers above, on text where each must answer.
#[test]
fn the_readers_tell_a_guard_and_a_fixed_path_from_their_neighbors() {
    let guard = "struct S(PathBuf);\nimpl Drop for S {\n    fn drop(&mut self) {\n        \
                 let _ = std::fs::remove_dir_all(&self.0);\n    }\n}\n";
    let empty = "struct S(PathBuf);\nimpl Drop for S {\n    fn drop(&mut self) {}\n}\n\
                 fn f() { std::fs::remove_dir_all(\"x\"); }\n";
    assert!(has_removing_guard(guard));
    assert!(
        !has_removing_guard(empty),
        "a removal after the guard closes is not the guard's"
    );

    let call = concat!("std::env::temp_dir", "()");
    let files = |text: &str| vec![("a.rs".to_string(), format!("fn f() {{ {call}; }}\n{text}"))];
    assert_eq!(unguarded(&files(guard)), Vec::<String>::new());
    assert_eq!(unguarded(&files(empty)), vec!["a.rs".to_string()]);

    let rooted = concat!("\"/", "tmp/hw-{}\"");
    let plain = concat!("\"/", "tmp/x.rs\"");
    let bare = concat!("PathBuf::from(\"/", "tmp\")");
    let one = |text: String| vec![("a.rs".to_string(), text)];
    assert_eq!(
        fixed_to_tmp(&one(format!("let a = format!({rooted}, 1);\n"))),
        vec!["a.rs:1".to_string()]
    );
    assert_eq!(
        fixed_to_tmp(&one(format!("let a = [{plain}];\n"))),
        Vec::<String>::new(),
        "a path a test reads as data is not scratch"
    );
    assert_eq!(
        fixed_to_tmp(&one(format!("let a = {bare}.join(\"x\");\n"))),
        vec!["a.rs:1".to_string()]
    );
    assert_eq!(
        fixed_to_tmp(&one(format!(
            "    fn socket_base(room: usize) -> PathBuf {{\n        {bare}\n    }}\n"
        ))),
        Vec::<String>::new(),
        "socket_base may fall back to /tmp"
    );
    assert_eq!(
        fixed_to_tmp(&one(format!(
            "    fn socket_base(room: usize) -> PathBuf {{\n    }}\n    fn g() {{ {bare}; }}\n"
        ))),
        vec!["a.rs:3".to_string()],
        "the exemption ends where socket_base closes"
    );
}
