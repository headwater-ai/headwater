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
//! 1. A file that calls `std::env::temp_dir` outside `socket_base` holds an
//!    `impl Drop` whose body calls a removal. Every such file in this workspace keeps its scratch in a
//!    guard of that shape, and a file whose directory is removed some other
//!    way can hold the guard as well.
//! 2. No string literal is a format string rooted at `/tmp/`, and a file that
//!    builds a path at or under `/tmp` (`PathBuf::from` of `/tmp` or of a
//!    path under it, `Path::new` of a path under it, or `Path::new("/tmp")`
//!    joined) does so only inside a function named `socket_base`. A bare
//!    `Path::new("/tmp")` that is compared and not joined is data. A socket path has a limit of 104 bytes on macOS and 108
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

/// For each line of `text`, whether it lies inside a function named
/// `socket_base`, from the line that names it to the line that closes it at
/// the same indent.
fn socket_base_lines(text: &str) -> Vec<bool> {
    let base = concat!("fn ", "socket_base(");
    let mut inside = Vec::new();
    let mut open: Option<String> = None;
    for line in text.lines() {
        if line.contains(base) {
            open = Some(format!(
                "{}}}",
                &line[..line.len() - line.trim_start().len()]
            ));
        }
        inside.push(open.is_some());
        if open.as_deref() == Some(line) {
            open = None;
        }
    }
    inside
}

/// The files that call `std::env::temp_dir` outside `socket_base` and hold
/// no guard that removes a path. A `socket_base` call is a base and not a
/// scratch tree, and the caller holds the tree it makes under that base: in
/// `cli/tests/governed_pipe.rs` that guard is `Root` in `cli/tests/common`.
fn unguarded(sources: &[(String, String)]) -> Vec<String> {
    let call = concat!("temp_dir", "()");
    sources
        .iter()
        .filter(|(_, text)| {
            let in_base = socket_base_lines(text);
            let calls = text
                .lines()
                .enumerate()
                .any(|(n, line)| line.contains(call) && !in_base[n]);
            calls && !has_removing_guard(text)
        })
        .map(|(rel, _)| rel.clone())
        .collect()
}

/// Each place a scratch path is fixed to `/tmp` outside `socket_base`, as
/// `file:line`.
fn fixed_to_tmp(sources: &[(String, String)]) -> Vec<String> {
    let rooted = concat!("\"/", "tmp/");
    let bare = concat!("PathBuf::from(\"/", "tmp\")");
    let joined = concat!("Path::new(\"/", "tmp\").join(");
    let built = [
        concat!("PathBuf::from(\"/", "tmp/"),
        concat!("Path::new(\"/", "tmp/"),
    ];
    let mut found = Vec::new();
    for (rel, text) in sources {
        let in_base = socket_base_lines(text);
        for (n, line) in text.lines().enumerate() {
            let formatted = line.match_indices(rooted).any(|(at, _)| {
                let rest = &line[at + 1..];
                let end = rest.find('"').unwrap_or(rest.len());
                rest[..end].contains('{')
            });
            let made = line.contains(bare)
                || line.contains(joined)
                || built.iter().any(|shape| line.contains(shape));
            if formatted || (made && !in_base[n]) {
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
    let based = |name: &str| {
        vec![(
            "a.rs".to_string(),
            format!("fn {name}(room: usize) -> PathBuf {{\n    {call}\n}}\n"),
        )]
    };
    assert_eq!(
        unguarded(&based("socket_base")),
        Vec::<String>::new(),
        "a base for a socket tree is the caller's to guard"
    );
    assert_eq!(
        unguarded(&based("socket_base_reads")),
        vec!["a.rs".to_string()],
        "a function whose name only opens with socket_base is not exempt"
    );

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
    let new_bare = concat!("Path::new(\"/", "tmp\")");
    let built = [
        concat!("PathBuf::from(\"/", "tmp/hw-x\")"),
        concat!("Path::new(\"/", "tmp/hw-x\")"),
    ];
    assert_eq!(
        fixed_to_tmp(&one(format!("let a = {new_bare}.join(\"x\");\n"))),
        vec!["a.rs:1".to_string()],
        "a path joined under Path::new of /tmp is scratch"
    );
    for path in built {
        assert_eq!(
            fixed_to_tmp(&one(format!("let a = {path};\n"))),
            vec!["a.rs:1".to_string()],
            "a path built under /tmp is scratch, placeholder or not: {path}"
        );
    }
    assert_eq!(
        fixed_to_tmp(&one(format!("assert_eq!(base, {new_bare});\n"))),
        Vec::<String>::new(),
        "the bare Path::new of /tmp, compared and not joined, is data"
    );
    assert_eq!(
        fixed_to_tmp(&one(format!(
            "    fn socket_base(room: usize) -> PathBuf {{\n        {new_bare}.join(\"s\")\n    }}\n"
        ))),
        Vec::<String>::new(),
        "socket_base may join under /tmp"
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
