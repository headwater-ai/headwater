// SPDX-License-Identifier: Apache-2.0
//! `headwater new` over the edges an agent writes (#1560, HW-DR-0104).
//!
//! The scaffold transcript holds what the library decides. This file holds
//! what the binary prints and writes from it: the anchor a target bound to,
//! the comment a `cited_in` file still owes, and a refusal that leaves the
//! tree unchanged. The tree is this repository's own taxonomy, which declares
//! `governs` onto `code_path` and `cited_in` onto `test_site`.

use std::path::{Path, PathBuf};
use std::process::Command;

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
            "headwater-cli-new-agent-edge-{}-{label}",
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
        for file in [".headwater/taxonomy.yml", ".headwater/overlay.yml"] {
            std::fs::copy(repository.join(file), at.join(file)).expect("the declaration copies");
        }
        std::fs::create_dir_all(at.join("src")).expect("the source directory is made");
        std::fs::write(at.join("src/widget.rs"), "pub fn widget() {}\n").expect("a source file");
        std::fs::write(at.join("src/gadget.rs"), "pub fn gadget() {}\n").expect("a source file");
        std::fs::write(at.join("logo.png"), b"\x89PNG\r\n\x1a\n\xff\xfe\x00")
            .expect("a binary file");
        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves\n{resolved:?}");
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

    /// Every document under `docs/` other than the taxonomy bundles.
    fn documents(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        walk(&self.at.join("docs"), &mut found);
        found
            .into_iter()
            .filter(|path| !path.starts_with(self.at.join("docs/taxonomies")))
            .collect()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn walk(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match path.is_dir() {
            true => walk(&path, found),
            false => found.push(path),
        }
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

#[test]
fn a_cited_in_file_is_written_and_the_report_names_the_comment_it_owes() {
    let root = Root::new("cited-in");
    let made = root.run(&[
        "new",
        "verification",
        "--title",
        "A citation the widget owes",
        "--relates",
        "cited_in=src/widget.rs",
    ]);
    assert_eq!(made.code, Some(0), "{made:?}");
    assert!(
        made.out
            .contains("`created_by: agent`, so an agent pays for it"),
        "{}",
        made.out
    );
    assert!(
        made.out
            .contains("the target binds as the anchor `test_site`, and it reaches 1 entry"),
        "{}",
        made.out
    );
    assert!(
        made.out.contains(
            "`test_site` binds `src/widget.rs` once a Rust `//` or `/* */` comment in it cites `"
        ),
        "the report names the comment the file owes\n{}",
        made.out
    );
}

#[test]
fn a_governs_pattern_is_written_with_its_reach_and_one_onto_nothing_is_refused() {
    let root = Root::new("governs");
    let refused = root.run(&[
        "new",
        "decision",
        "--title",
        "A pattern onto nothing",
        "--relates",
        "governs=src/nowhere/**",
    ]);
    assert_eq!(refused.code, Some(1), "{refused:?}");
    assert!(refused.err.contains("binds to nothing"), "{}", refused.err);
    assert!(root.documents().is_empty(), "nothing is written");

    let made = root.run(&[
        "new",
        "decision",
        "--title",
        "A pattern onto the sources",
        "--relates",
        "governs=src/*.rs",
    ]);
    assert_eq!(made.code, Some(0), "{made:?}");
    assert!(
        made.out
            .contains("the target binds as the anchor `code_path`, and it reaches 2 entries"),
        "{}",
        made.out
    );
}

#[test]
fn a_cited_in_pattern_is_refused_because_comment_scan_opens_one_named_file() {
    let root = Root::new("cited-in-pattern");
    let refused = root.run(&[
        "new",
        "verification",
        "--title",
        "A citation in a pattern",
        "--relates",
        "cited_in=src/*.rs",
    ]);
    assert_eq!(refused.code, Some(1), "{refused:?}");
    assert!(refused.err.contains("binds to nothing"), "{}", refused.err);
    assert!(root.documents().is_empty(), "nothing is written");
}

/// `comment-scan` reads the file as text, so a file that is not UTF-8 can
/// never carry a citation the check reads, and the verb refuses it rather
/// than promising a comment that would not bind.
#[test]
fn a_cited_in_file_that_is_not_text_is_refused() {
    let root = Root::new("cited-in-binary");
    let refused = root.run(&[
        "new",
        "verification",
        "--title",
        "A citation in an image",
        "--relates",
        "cited_in=logo.png",
    ]);
    assert_eq!(refused.code, Some(1), "{refused:?}");
    assert!(refused.err.contains("binds to nothing"), "{}", refused.err);
    assert!(root.documents().is_empty(), "nothing is written");
}

/// A file whose comments open with `#` is written, and the comment it owes
/// is a `#` comment (#2023). Before #2023 `comment-scan` read `//` and
/// `/* */` comments alone, so the verb refused such a file (#1629). The
/// extension decides the first two, which open with no `#!`, and the
/// extension is read without regard to case. The first line alone decides
/// the other three, which have no extension. A `#!` line that names no
/// interpreter is read as a shell script.
///
/// The next component runs too: add the `#` comment the report names, and
/// the check binds the edge.
#[test]
fn a_cited_in_file_whose_comments_open_with_hash_is_written_and_owes_a_hash_comment() {
    let root = Root::new("cited-in-shell");
    std::fs::create_dir_all(root.at.join("tools")).expect("the tools directory is made");
    let files = [
        ("tools/probe.sh", "# a probe\ntrue\n"),
        ("tools/config.YAML", "# a key\nkey: value\n"),
        ("tools/probe", "#!/bin/sh\ntrue\n"),
        ("tools/report", "#!/usr/bin/env -S python3 -u\nprint(1)\n"),
        ("tools/bare", "#!\necho\n"),
    ];
    for (path, text) in files {
        std::fs::write(root.at.join(path), text).expect("a source file");
        let made = root.run(&[
            "new",
            "verification",
            "--title",
            &format!("A citation in {path}"),
            "--relates",
            &format!("cited_in={path}"),
        ]);
        assert_eq!(made.code, Some(0), "{path}: {made:?}");
        let marker = format!("`test_site` binds `{path}` once a `#` comment in it cites `");
        assert!(
            made.out.contains(&marker),
            "{path}: the report names the `#` comment the file owes\n{}",
            made.out
        );
        assert!(
            !made.out.contains("Rust") && !made.out.contains("`//`"),
            "{path}: no `//` comment is promised\n{made:?}"
        );
        let cited = made
            .out
            .split(&marker)
            .nth(1)
            .and_then(|rest| rest.split('`').next())
            .expect("the report names the identifier");
        std::fs::write(root.at.join(path), format!("{text}# {cited}\n"))
            .expect("the citation is added");
    }
    let checked = root.run(&["check"]);
    for (path, _) in files {
        assert!(
            checked
                .out
                .contains(&format!("1 test_site `{path}` via comment-scan")),
            "{path}: the check binds the cited file\n{}",
            checked.out
        );
    }
}

/// A file that comments with `//` is written whatever its first line holds
/// (#1629, verify round 1). A Rust file can open `#![no_std]`, a JavaScript
/// file and a script with no extension can open with a `#!` line that names
/// `node`, and a header or a note can open `#include` or `# A title`. The
/// check binds each once a `//` comment in it cites the document.
#[test]
fn a_cited_in_file_that_comments_with_slashes_is_written_whatever_its_first_line() {
    let root = Root::new("cited-in-first-line");
    std::fs::create_dir_all(root.at.join("tools")).expect("the tools directory is made");
    let files = [
        (
            "src/inner.rs",
            "#![allow(dead_code)]\npub fn inner() {}\n",
            true,
        ),
        (
            "tools/run.js",
            "#!/usr/bin/env node\nconsole.log(1);\n",
            false,
        ),
        (
            "tools/serve",
            "#!/usr/bin/env -S node --no-warnings\nconsole.log(1);\n",
            false,
        ),
        (
            "tools/start",
            "#!/usr/bin/env NODE_ENV=production node\nconsole.log(1);\n",
            false,
        ),
        (
            "tools/launch",
            "#!/opt/bin/deno run\nconsole.log(1);\n",
            false,
        ),
        ("src/widget.h", "#include <stdio.h>\n", false),
        ("tools/notes", "# A title\n// a note\n", false),
    ];
    for (path, text, rust) in files {
        std::fs::write(root.at.join(path), text).expect("a source file");
        let made = root.run(&[
            "new",
            "verification",
            "--title",
            &format!("A citation in {path}"),
            "--relates",
            &format!("cited_in={path}"),
        ]);
        assert_eq!(made.code, Some(0), "{path}: {made:?}");
        let form = match rust {
            true => "a Rust `//` or `/* */` comment",
            false => "a `//` or `/* */` comment",
        };
        assert!(
            made.out.contains(&format!(
                "`test_site` binds `{path}` once {form} in it cites `"
            )),
            "{path}: the report names the comment the file owes\n{}",
            made.out
        );

        // The next component: add the comment the report names, and the
        // check binds the edge.
        let marker = format!("`test_site` binds `{path}` once {form} in it cites `");
        let cited = made
            .out
            .split(&marker)
            .nth(1)
            .and_then(|rest| rest.split('`').next())
            .expect("the report names the identifier");
        std::fs::write(root.at.join(path), format!("{text}// {cited}\n"))
            .expect("the citation is added");
    }
    let checked = root.run(&["check"]);
    for (path, _, _) in files {
        assert!(
            checked
                .out
                .contains(&format!("1 test_site `{path}` via comment-scan")),
            "{path}: the check binds the cited file\n{}",
            checked.out
        );
    }
}

/// A target that is not Rust is still written, and the comment it owes is not
/// called a Rust comment (#1629).
#[test]
fn a_cited_in_file_that_is_not_rust_owes_a_comment_that_is_not_called_rust() {
    let root = Root::new("cited-in-c");
    std::fs::write(
        root.at.join("src/widget.c"),
        "int widget(void) { return 0; }\n",
    )
    .expect("a C file");
    let made = root.run(&[
        "new",
        "verification",
        "--title",
        "A citation the C file owes",
        "--relates",
        "cited_in=src/widget.c",
    ]);
    assert_eq!(made.code, Some(0), "{made:?}");
    assert!(
        made.out.contains(
            "`test_site` binds `src/widget.c` once a `//` or `/* */` comment in it cites `"
        ),
        "the report names the comment the file owes\n{}",
        made.out
    );
}

/// A file named like a YAML integer, boolean or null is written quoted, so the
/// front matter reads as a string to every YAML reader, and the check binds it
/// as it binds any other path. A name that reaches no file is refused (#1629).
#[test]
fn a_target_named_like_a_typed_scalar_is_written_quoted_and_binds() {
    let root = Root::new("typed-scalars");
    for name in ["123", "true", "~", "yes"] {
        std::fs::write(root.at.join(name), "text\n").expect("a file named like a scalar");
        let made = root.run(&[
            "new",
            "decision",
            "--title",
            &format!("A decision that governs {name}"),
            "--relates",
            &format!("governs={name}"),
        ]);
        assert_eq!(made.code, Some(0), "{name}: {made:?}");
        let written: Vec<String> = root
            .documents()
            .iter()
            .map(|path| std::fs::read_to_string(path).expect("the document reads"))
            .filter(|text| text.contains(&format!("A decision that governs {name}")))
            .collect();
        let [document] = written.as_slice() else {
            panic!("{name}: one document is written, not {}", written.len());
        };
        assert!(
            document.contains(&format!("    - \"{name}\"\n")),
            "{name}: the target is quoted\n{document}"
        );
    }

    let checked = root.run(&["check"]);
    for name in ["123", "true", "~", "yes"] {
        assert!(
            checked
                .out
                .contains(&format!("1 code_path `{name}` via source-tree")),
            "{name}: the check binds the quoted target\n{}",
            checked.out
        );
    }

    let refused = root.run(&[
        "new",
        "decision",
        "--title",
        "A decision that governs null",
        "--relates",
        "governs=null",
    ]);
    assert_eq!(refused.code, Some(1), "{refused:?}");
    assert!(refused.err.contains("binds to nothing"), "{}", refused.err);
}
