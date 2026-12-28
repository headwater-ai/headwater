// SPDX-License-Identifier: Apache-2.0
//! A footnote is text, and a link inside it is a link (#2817).
//!
//! # The defect this file exists for
//!
//! The body scan did not read footnotes. CommonMark alone reads
//! `[^1]: Rejected.` as a link reference definition with the destination
//! `Rejected.`, and `[^1]` as a link to it. So a footnote of one word gave the
//! error that a file does not exist, and a dead link that was all of a
//! footnote gave nothing where no marker used it. A second paragraph of a
//! footnote, which its author indents, was read as code.
//!
//! # Why these cases drive the binary
//!
//! The scan decides what a footnote is, and the link rules, the language rules
//! and `--fix` each read the scan. Only a run of the binary shows that they
//! agree. The unit cases of the scan are in `headwater_doc::body`.

use crate::common;

use std::path::{Path, PathBuf};

/// A corpus of typed decisions, one for each row, over the vendored package.
struct Root {
    at: PathBuf,
}

impl Root {
    fn over(label: &str, bodies: &[&str]) -> Root {
        let at = common::scratch_base().join(common::root_name(label));
        std::fs::create_dir_all(&at).expect("the root is made");
        let package = ".headwater/packages/headwater-standard";
        copy(&common::repository().join(package), &at.join(package));
        let root = Root { at };
        let own = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
            .expect("the consumer declaration reads");
        let version = own
            .lines()
            .find_map(|line| line.trim().strip_prefix("version: "))
            .expect("the declaration pins a version");
        root.write(
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {version}\n  bundles: \
                 [design-spec, evidence-and-obligation]\n  overlay: .headwater/overlay.yml\n\
                 corpus:\n  root: docs\n"
            ),
        );
        root.write(".headwater/overlay.yml", "namespace: ACME\n");
        for (at, body) in bodies.iter().enumerate() {
            let id = format!("ACME-DR-{:04}", at + 1);
            let path = path(at);
            root.write(&path, &record(&id, body));
            root.write(
                &format!(".headwater/ids/decision_id/{id}"),
                &format!("{path}\n"),
            );
        }
        let (code, out) = root.run(&["taxonomy", "resolve"]);
        assert_eq!(code, Some(0), "the scratch corpus resolves\n{out}");
        root
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    /// The exit status and standard output.
    fn run(&self, arguments: &[&str]) -> (Option<i32>, String) {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"));
        common::fence(&mut command, &self.at);
        let output = command
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        let out = String::from_utf8_lossy(&output.stdout).into_owned();
        (output.status.code(), out)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the package directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the file copies");
            }
        }
    }
}

/// Where the decision of row `at` is.
fn path(at: usize) -> String {
    format!("docs/decisions/{:04}-case.md", at + 1)
}

fn record(id: &str, body: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: \"Case {id}\"\nstatus: current\nstatus_since: 2026-08-01\n\
         last_verified: 2026-08-01\nsummary: \"One choice of {id}, with its reason.\"\n\
         provenance:\n  warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\n---\n\n\
         # Case {id}\n\n## Context\n\nIt holds.\n\n## Decision\n\n{body}\n\n## Consequences\n\n\
         None.\n"
    )
}

/// The rule and the message of each finding on `path`. `Finding::render`
/// writes the location on one line, the rule on the next and then the message.
fn findings(out: &str, path: &str) -> Vec<String> {
    let reported = out.split("\nnot reported\n").next().unwrap_or_default();
    let lines: Vec<&str> = reported.lines().collect();
    lines
        .windows(3)
        .filter(|at| at[0].trim_start().starts_with(&format!("{path}:")))
        .filter(|at| at[0].contains(" ✗ ") || at[0].contains(" ▲ "))
        .map(|at| at.join(" "))
        .collect()
}

/// Footnotes that a strict run passes and that `--fix` leaves alone.
///
/// The address rows hold the trap of the change. A footnote that is only an
/// address, a path or a file name is text now, so without a rule of its own the spelling check
/// reports `behaviour` in it and `--fix` rewrites the address.
#[test]
fn a_footnote_is_text() {
    let rows = [
        "One[^1] choice.\n\n[^1]: Rejected.",
        "One[^3] choice.\n\n[^3]: [the other](0001-case.md)",
        "One[^1] choice[^3].\n\n[^1]: Rejected.\n[^3]: [the other](0001-case.md)",
        "One[^1] choice.\n\n[^1]: https://example.org/behaviour",
        "One[^1] choice.\n\n[^1]: <https://example.org/behaviour>",
        "One[^1] choice.\n\n[^1]: https://example.org/behaviour \"Title\"",
        "One[^1] choice.\n\n[^1]: https://example.org/behaviour\t\"Title\"",
        "No marker uses it.\n\n[^1]: https://example.org/behaviour\t\"Title\"",
        "One[^1] choice.\n\n[^1]: www.example.org/behaviour",
        "One[^1] choice.\n\n[^1]: mailto:behaviour@example.org",
        "One[^1] choice.\n\n[^1]: <mailto:behaviour@example.org>",
        "One[^1] choice.\n\n[^1]: urn:example:behaviour",
        "One[^1] choice.\n\n[^1]: doi:10.1000/behaviour",
        "One[^1] choice.\n\n[^1]: behaviour.md",
        "No marker uses it.\n\n[^1]: www.example.org/behaviour",
        "No marker uses it.\n\n[^1]: src/behaviour.rs",
        "No marker uses it.\n\n[^1]: behaviour@example.org",
        "No marker uses it.\n\n[^1]: Rejected.",
    ];
    let root = Root::over("footnote-text", &rows);
    let (code, out) = root.run(&["check", "--strict"]);
    for (at, row) in rows.iter().enumerate() {
        assert_eq!(
            findings(&out, &path(at)),
            Vec::<String>::new(),
            "{row}\n{out}"
        );
    }
    assert_eq!(code, Some(0), "{out}");

    let before: Vec<String> = (0..rows.len()).map(|at| root.read(&path(at))).collect();
    let (code, out) = root.run(&["check", "--fix"]);
    assert_eq!(code, Some(0), "{out}");
    for (at, before) in before.iter().enumerate() {
        assert_eq!(&root.read(&path(at)), before, "--fix changed {}", rows[at]);
    }
}

/// What a strict run reports about a footnote, one finding for each row: the
/// rule and a part of its message. The last row is the control that a
/// reference link stays one.
#[test]
fn a_link_inside_a_footnote_is_a_link_and_its_prose_is_prose() {
    const DEAD: &str = "link.path.unresolved";
    let rows = [
        ("One[^3].\n\n[^3]: [it](gone.md)", DEAD, "gone.md"),
        ("One.\n\n[^3]: [it](gone.md)", DEAD, "gone.md"),
        ("One[^3].\n\n[^3]: Read [it](gone.md) now.", DEAD, "gone.md"),
        (
            "One[^3].\n\n[^3]: See one.\n\n    Read [it](gone.md) now.",
            DEAD,
            "gone.md",
        ),
        ("One [it][ref].\n\n[ref]: gone.md", DEAD, "gone.md"),
        (
            "One[^1].\n\n[^1]: Behaviour.",
            "language.controlled.not_met",
            "ehaviour",
        ),
        (
            "One[^1].\n\n[^1]: x.md (old) was not organised well (it moved)",
            "language.controlled.not_met",
            "organised",
        ),
        (
            "One[^1].\n\n[^1]: example.org/paper \"One\" and why we don't \"move\"",
            "language.controlled.not_met",
            "don't",
        ),
    ];
    let bodies: Vec<&str> = rows.iter().map(|(body, ..)| *body).collect();
    let root = Root::over("footnote-link", &bodies);
    let (code, out) = root.run(&["check", "--strict"]);
    assert_eq!(code, Some(1), "{out}");
    for (at, (body, rule, names)) in rows.iter().enumerate() {
        let found = findings(&out, &path(at));
        assert_eq!(found.len(), 1, "{body}\n{found:#?}\n{out}");
        assert!(
            found[0].contains(rule) && found[0].contains(names),
            "{body}\n{found:#?}"
        );
    }
}
