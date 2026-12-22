// SPDX-License-Identifier: Apache-2.0
//! The setup advice, followed as printed, reaches a passing check.
//!
//! # The defect this target exists for
//!
//! [#2391] was an adopter on a fresh tree who did what each message said. `check`
//! said `init` and then `resolve`. `init` wrote `version: 0.0.0` and named two
//! routes. `resolve` failed on a packages directory that was not there, and
//! `check` then said `resolve` again. No message gave the address or the digest
//! of a package, so the loop had no exit that a reader could find in the text.
//!
//! # What it asserts
//!
//! The first case reads the numbered steps that `check` prints on a tree with
//! no `.headwater/`, and performs each one in the printed order. Each command
//! must exit 0, and then `check --strict` must exit 0. The second case starts
//! from the same message and follows the next step that each command prints
//! itself, from `init` onward. It must reach the same end, and it must not meet
//! one step twice.
//!
//! The steps name the address and the digest of the last released
//! `headwater/standard`. This target replaces those two words alone, with an
//! artifact it publishes from the maintained source and serves on 127.0.0.1,
//! because the suite reaches no other host. Every other word runs as printed.
//!
//! [#2391]: https://github.com/headwater-ai/headwater/issues/2391
#![cfg(feature = "fetch")]

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A tree that holds one Markdown file and no `.headwater/`, and a directory
/// beside it for the artifact, so the artifact never joins the tree.
struct Tree {
    base: PathBuf,
    at: PathBuf,
    beside: PathBuf,
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
        let _ = std::fs::remove_dir_all(&self.beside);
    }
}

impl Tree {
    fn new(label: &str) -> Tree {
        let base = std::env::temp_dir().join(format!(
            "headwater-first-run-{}-{label}",
            std::process::id()
        ));
        let at = base.join("tree");
        let beside = PathBuf::from(format!("{}-artifact", base.display()));
        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&beside);
        std::fs::create_dir_all(at.join("docs")).expect("the corpus directory is made");
        std::fs::write(at.join("docs/a.md"), "# A page\n\nOne page of prose.\n")
            .expect("the page writes");
        std::fs::create_dir_all(&beside).expect("the artifact directory is made");
        Tree { base, at, beside }
    }

    /// One run of the binary in this tree, as a reader types it: no `--root`.
    fn run(&self, words: &[String]) -> (Option<i32>, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(words)
            .current_dir(&self.at)
            .output()
            .expect("the binary runs");
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        (output.status.code(), text)
    }
}

/// `taxonomy publish --from` over the maintained source, giving back the digest
/// the report printed.
fn publish_maintained_source_into(out: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--from"])
        .arg(repository().join("taxonomy-source/headwater-standard"))
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "the artifact publishes:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = String::from_utf8_lossy(&output.stdout).into_owned();
    report
        .lines()
        .find_map(|line| line.trim().strip_prefix("digest "))
        .expect("the publish report states a digest")
        .to_string()
}

/// The artifact as a zip, every member at the root of the archive. A copy of
/// the helper of the same name in `init.rs`.
fn zipped(artifact: &Path) -> Vec<u8> {
    use std::io::Write;
    let mut members = Vec::new();
    let mut pending = vec![artifact.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("the artifact directory reads") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                members.push(path);
            }
        }
    }
    members.sort();
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for path in members {
        let name = path
            .strip_prefix(artifact)
            .expect("under the artifact")
            .to_str()
            .expect("the path is UTF-8")
            .replace('\\', "/");
        writer.start_file(name, options).expect("the member starts");
        writer
            .write_all(&std::fs::read(&path).expect("the member reads"))
            .expect("the member writes");
    }
    writer.finish().expect("the archive closes").into_inner()
}

/// Serve `body` at `/<name>` on 127.0.0.1 for as long as the test process
/// lives. A copy of the helper of the same name in `init.rs`.
fn serve(name: &str, body: Vec<u8>) -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let location = format!(
        "http://{}/{name}",
        listener.local_addr().expect("the port reads")
    );
    let wanted = format!("/{name}");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0_u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let line = String::from_utf8_lossy(&request[..read]).to_string();
            let found = line.split_whitespace().nth(1) == Some(wanted.as_str());
            let (head, payload): (String, &[u8]) = if found {
                (
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    ),
                    &body,
                )
            } else {
                (
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_string(),
                    &[],
                )
            };
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(payload);
        }
    });
    location
}

/// The numbered steps a message prints, in order: each line whose first word
/// after the indentation is `<n>.`.
fn steps(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim_start();
            let (number, rest) = trimmed.split_once(". ")?;
            number.parse::<u32>().ok()?;
            Some(rest.trim().to_string())
        })
        .collect()
}

/// What one step does, as the reader would carry it out.
struct Walk<'a> {
    tree: &'a Tree,
    location: String,
    digest: String,
}

impl Walk<'_> {
    /// Carry out one printed step, and give back what a command printed, or
    /// `None` for an edit.
    fn perform(&self, step: &str) -> Option<String> {
        if let Some(command) = step.strip_prefix("headwater ") {
            let words: Vec<String> = command
                .split_whitespace()
                .map(|word| {
                    if word.starts_with("https://") {
                        self.location.clone()
                    } else if word.starts_with("sha256:") {
                        self.digest.clone()
                    } else {
                        word.to_string()
                    }
                })
                .collect();
            let (code, text) = self.tree.run(&words);
            assert_eq!(code, Some(0), "the printed step `{step}` exits 0:\n{text}");
            return Some(text);
        }
        // An edit: "In `<file>`, add the line `<line>` below `<anchor>`".
        let quoted: Vec<&str> = step.split('`').skip(1).step_by(2).collect();
        assert!(
            step.starts_with("In `") && step.contains("` below `") && quoted.len() >= 3,
            "a step is a command or an edit this target can carry out as printed: {step}"
        );
        let (file, line, anchor) = (quoted[0], quoted[1], quoted[2]);
        let path = self.tree.at.join(file);
        let text = std::fs::read_to_string(&path).expect("the file the step names reads");
        let at = text
            .lines()
            .position(|existing| existing.starts_with(anchor))
            .unwrap_or_else(|| panic!("{file} holds a line that opens `{anchor}`:\n{text}"));
        let mut lines: Vec<&str> = text.lines().collect();
        lines.insert(at + 1, line);
        std::fs::write(&path, format!("{}\n", lines.join("\n"))).expect("the edit writes");
        None
    }
}

fn artifact_for(tree: &Tree) -> (String, String) {
    let artifact = tree.beside.join("headwater-standard");
    let digest = publish_maintained_source_into(&artifact);
    let location = serve("headwater-standard.zip", zipped(&artifact));
    (location, digest)
}

fn strict_check_passes(tree: &Tree) {
    let (code, text) = tree.run(&["check".to_string(), "--strict".to_string()]);
    assert_eq!(code, Some(0), "`check --strict` passes at the end:\n{text}");
}

/// The decisive case: the steps `check` prints on an empty tree, run in the
/// printed order, each exit 0, and then the check passes.
#[test]
fn the_steps_check_prints_on_a_tree_with_no_headwater_reach_a_passing_check() {
    let tree = Tree::new("printed-order");
    let (location, digest) = artifact_for(&tree);

    let (code, text) = tree.run(&["check".to_string()]);
    assert_ne!(code, Some(0), "`check` refuses a tree with no corpus");
    let printed = steps(&text);
    assert_eq!(
        printed.len(),
        4,
        "`check` prints four steps on a tree with no `.headwater/`:\n{text}"
    );
    assert_eq!(printed[0], "headwater init", "{text}");
    assert!(
        printed[1].starts_with("headwater taxonomy vendor https://")
            && printed[1].contains(" --expect sha256:"),
        "step 2 names the address and the digest of the package:\n{text}"
    );
    assert_eq!(printed[3], "headwater taxonomy resolve", "{text}");

    let walk = Walk {
        tree: &tree,
        location,
        digest,
    };
    for (done, step) in printed.iter().enumerate() {
        walk.perform(step);
        // After each step, `check` names the steps that are still left, and
        // they are the rest of the list it printed first.
        let rest = &printed[done + 1..];
        if rest.is_empty() {
            break;
        }
        let (code, text) = tree.run(&["check".to_string()]);
        assert_ne!(code, Some(0), "`check` refuses a tree with no lock");
        if rest == ["headwater taxonomy resolve"] {
            assert!(
                steps(&text).is_empty()
                    && text.contains("so run `headwater taxonomy resolve` to write one"),
                "where the resolve alone is left, `check` says so in one sentence:\n{text}"
            );
        } else {
            assert_eq!(
                steps(&text),
                rest,
                "after `{step}`, `check` names the rest of the steps:\n{text}"
            );
        }
    }
    strict_check_passes(&tree);
}

/// Where the declaration pins a digest other than the one the engine knows,
/// the `vendor` step names no address and no digest, because the engine does
/// not know which package that pin names.
#[test]
fn a_declared_pin_the_engine_does_not_know_gets_placeholders() {
    let tree = Tree::new("other-pin");
    let (code, text) = tree.run(&["init".to_string()]);
    assert_eq!(code, Some(0), "`init` writes both files:\n{text}");
    let path = tree.at.join(".headwater/taxonomy.yml");
    let declaration = std::fs::read_to_string(&path).expect("the declaration reads");
    let commented = declaration
        .lines()
        .find(|line| line.trim_start().starts_with("# digest:"))
        .expect("the declaration names the digest field")
        .to_string();
    std::fs::write(
        &path,
        declaration.replace(&commented, &format!("  digest: sha256:{}", "a".repeat(64))),
    )
    .expect("the pin writes");
    let (_, text) = tree.run(&["check".to_string()]);
    assert_eq!(
        steps(&text).first().map(String::as_str),
        Some("headwater taxonomy vendor <location> --expect <digest>"),
        "the step names placeholders:\n{text}"
    );
    assert!(
        !text.contains("https://"),
        "no address is printed for a package the engine does not know:\n{text}"
    );
}

/// The second case: from `init` on, each command's own first step is the next
/// thing done. It reaches the same end, and it meets no step twice.
#[test]
fn each_command_names_the_next_step_and_the_walk_reaches_a_passing_check() {
    let tree = Tree::new("own-next-step");
    let (location, digest) = artifact_for(&tree);
    let walk = Walk {
        tree: &tree,
        location,
        digest,
    };

    let (_, text) = tree.run(&["check".to_string()]);
    let mut left = steps(&text);
    let mut met: Vec<String> = Vec::new();
    while !left.is_empty() {
        let step = left.remove(0);
        assert!(
            !met.contains(&step),
            "the step `{step}` comes round a second time, after {met:?}"
        );
        assert!(met.len() < 8, "the walk ends, and it has met {met:?}");
        met.push(step.clone());
        if let Some(printed) = walk.perform(&step) {
            left = steps(&printed);
        }
    }
    assert!(
        met.iter().any(|step| step == "headwater taxonomy resolve"),
        "the walk ran the resolve: {met:?}"
    );
    strict_check_passes(&tree);
}
