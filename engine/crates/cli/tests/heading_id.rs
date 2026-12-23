// SPDX-License-Identifier: Apache-2.0
//! [#2394](https://github.com/headwater-ai/headwater/issues/2394): a heading
//! that ends in an explicit id answers to that id and to the anchor it had
//! before (HW-DR-0167).
//!
//! # What this target holds
//!
//! Docusaurus serves `## Setup {#install}` at `#install`, and GitHub serves it
//! at `#setup-install`. The engine gave it the second alone, so each working
//! link to the first was a `link.fragment.unresolved` error. Over this
//! repository's own taxonomy, one target document carries the three forms that
//! Docusaurus documents and each form that the contract says the run does not
//! read. Links from the same document and from another one name each anchor.
//! The run reports exactly the links that name no anchor, so a pass is not
//! silence, and `rules[].compared` counts every link it compared.
//!
//! `section.required.missing` reads the same marker: a heading that ends in
//! an explicit id still names the section of its text.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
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

/// Repoint `contents.bundles` in a scratch copy of the authored manifest, as
/// `classify.rs` does and for the reason it states.
fn repoint_bundles(package: &Path) {
    let up = "../".repeat(headwater_resolve::package::PACKAGES.split('/').count() + 1);
    let manifest = package.join(headwater_resolve::package::MANIFEST);
    let text = std::fs::read_to_string(&manifest).expect("the scratch manifest reads");
    let from = "  bundles: ../../docs/taxonomies";
    assert!(text.contains(from), "the authored manifest states `{from}`");
    let to = format!("  bundles: {up}docs/taxonomies");
    std::fs::write(&manifest, text.replace(from, &to)).expect("the scratch manifest writes");
}

/// A decision with the three sections its kind requires, and `body` after
/// them. `context` is the heading that names the section `Context`.
fn decision(id: &str, title: &str, context: &str, body: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nstatus: current\nstatus_since: 2026-12-15\nlast_verified: 2026-12-15\nsummary: A fixture decision for explicit heading ids.\n---\n\n# {title}\n\n{context}\n\nA fixture.\n\n## Decision\n\nA fixture.\n\n## Consequences\n\nA fixture.\n\n{body}"
    )
}

const TARGET: &str = "docs/decisions/0001-target.md";
const SOURCE: &str = "docs/decisions/0002-source.md";

/// The headings of the target. Each form the contract reads, each form it does
/// not read, and a plain heading.
const HEADINGS: &str = "## Setup {#install}\n\n## Other {/* #other-id */}\n\n## Third <!-- #third-id -->\n\n## Code `{#nope}`\n\n## Again {#install}\n\n```md\n## F {#fenced}\n```\n\n<!--\n## C {#commented}\n-->\n\n## Plain\n";

/// The fragments that resolve: the three explicit ids, the default anchor of a
/// heading with a marker, and a plain heading.
const RESOLVE: &[&str] = &["install", "other-id", "third-id", "setup-install", "plain"];

/// The fragments that name no anchor. `setup` is the slug of the text without
/// the marker, which no renderer serves. `nope` is a marker in a code span,
/// `fenced` and `commented` are not headings, `Install` differs in case and
/// `absent` names nothing.
const DEAD: &[&str] = &["setup", "nope", "fenced", "commented", "Install", "absent"];

fn links(prefix: &str) -> String {
    RESOLVE
        .iter()
        .chain(DEAD)
        .map(|fragment| format!("- [{fragment}]({prefix}#{fragment})\n"))
        .collect()
}

/// A scratch corpus over this repository's own taxonomy source, with the
/// documents `files` names written in.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str, files: &[(&str, String)]) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-heading-id-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");

        let repository = repository();
        copy(
            &repository.join("taxonomy-source/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        repoint_bundles(&at.join(".headwater/packages/headwater-standard"));
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        for name in ["taxonomy.yml", "overlay.yml"] {
            let to = at.join(".headwater").join(name);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the declaration directory is there");
            std::fs::copy(repository.join(".headwater").join(name), to)
                .expect("the declaration copies");
        }
        for (path, text) in files {
            let path = at.join(path);
            std::fs::create_dir_all(path.parent().expect("it has a parent"))
                .expect("the shelf is made");
            std::fs::write(&path, text).expect("the document writes");
        }

        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.status.code(),
            Some(0),
            "the fixture resolves\n{}",
            String::from_utf8_lossy(&resolved.stderr)
        );
        root
    }

    fn run(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs")
    }

    /// The JSON report of a run with no cache, so that a verdict comes from
    /// this binary and not from a file an earlier run wrote.
    fn report(&self) -> String {
        let out = self.run(&["check", "--no-cache", "--format", "json"]);
        String::from_utf8(out.stdout).expect("the report is UTF-8")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The destinations that `link.fragment.unresolved` reports in `report`, each
/// with the path of the citing document, sorted.
fn dead(report: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for finding in report
        .split("\"rule\": \"link.fragment.unresolved\"")
        .skip(1)
    {
        let finding = finding.split('}').next().unwrap_or_default();
        let message = finding
            .split("\"message\": \"`")
            .nth(1)
            .and_then(|rest| rest.split('`').next());
        let path = finding
            .split("\"path\": \"")
            .nth(1)
            .and_then(|rest| rest.split('"').next());
        if let (Some(message), Some(path)) = (message, path) {
            found.push((path.to_string(), message.to_string()));
        }
    }
    found.sort();
    found
}

/// `rules[].compared` of `link.fragment.unresolved` in `report`.
fn compared(report: &str) -> usize {
    report
        .split("\"rule\": \"link.fragment.unresolved\"")
        .find(|it| it.contains("\"compared\""))
        .and_then(|entry| entry.split("\"compared\": ").nth(1))
        .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|digits| digits.parse().ok())
        .expect("the rule's entry states `compared` as a number")
}

/// The decisive case. Every explicit id and every default anchor resolves,
/// from the same document and from another, and exactly the dead fragments
/// are reported.
#[test]
fn an_explicit_heading_id_resolves_beside_the_default_anchor() {
    let root = Root::new(
        "fragment",
        &[
            (
                TARGET,
                decision(
                    "HW-DR-0001",
                    "Target",
                    "## Context",
                    &format!("{HEADINGS}\n{}", links("")),
                ),
            ),
            (
                SOURCE,
                decision(
                    "HW-DR-0002",
                    "Source",
                    "## Context",
                    &links("0001-target.md"),
                ),
            ),
        ],
    );
    let report = root.report();

    let mut expected: Vec<(String, String)> = DEAD
        .iter()
        .flat_map(|fragment| {
            [
                (TARGET.to_string(), format!("#{fragment}")),
                (SOURCE.to_string(), format!("0001-target.md#{fragment}")),
            ]
        })
        .collect();
    expected.sort();
    assert_eq!(
        dead(&report),
        expected,
        "exactly the dead fragments are reported, from both documents\n{report}"
    );

    // Every link of both documents is compared, so a resolved link is a
    // verdict and not a link this rule never read. The taxonomy bundles the
    // fixture copies carry links of their own, so the count is read against a
    // corpus of those alone.
    let written = 2 * (RESOLVE.len() + DEAD.len());
    let baseline = compared(&Root::new("baseline", &[]).report());
    assert_eq!(
        compared(&report) - baseline,
        written,
        "`compared` counts every link written\n{report}"
    );
}

/// A heading that ends in an explicit id names the section of its text, and a
/// heading whose text differs names no section, whatever its id.
#[test]
fn an_explicit_heading_id_still_names_its_section() {
    let root = Root::new(
        "section",
        &[
            (
                "docs/decisions/0003-meets.md",
                decision("HW-DR-0003", "Meets", "## Context {#background}", ""),
            ),
            (
                "docs/decisions/0004-misses.md",
                decision("HW-DR-0004", "Misses", "## Contexts {#context}", ""),
            ),
        ],
    );
    let report = root.report();
    assert_eq!(
        missing_sections(&report),
        vec!["docs/decisions/0004-misses.md"],
        "`## Context {{#background}}` names `Context`, and `## Contexts {{#context}}` does not\n{report}"
    );
}

/// A heading with an HTML comment names the section of its title: the comment
/// is not part of the name, with an explicit id after it or without one, and
/// a `headwater allow` directive is such a comment. A comment in a code span
/// is text, and the text of a comment names nothing (#2535).
#[test]
fn a_heading_with_a_comment_still_names_its_section() {
    let root = Root::new(
        "comment-section",
        &[
            (
                "docs/decisions/0003-comment.md",
                decision("HW-DR-0003", "Comment", "## Context <!-- note -->", ""),
            ),
            (
                "docs/decisions/0004-comment-and-id.md",
                decision(
                    "HW-DR-0004",
                    "Comment and id",
                    "## Context <!-- note --> {#x}",
                    "",
                ),
            ),
            (
                "docs/decisions/0005-directive.md",
                decision(
                    "HW-DR-0005",
                    "Directive",
                    "## Context <!-- headwater allow=language.sentence.too_long scope=block until=2027-12-31 reason=false_positive note=a case -->",
                    "",
                ),
            ),
            (
                "docs/decisions/0006-code-span.md",
                decision("HW-DR-0006", "Code span", "## Context `<!-- note -->`", ""),
            ),
            (
                "docs/decisions/0007-comment-text.md",
                decision(
                    "HW-DR-0007",
                    "Comment text",
                    "## Contexts <!-- Context -->",
                    "",
                ),
            ),
        ],
    );
    let report = root.report();
    assert_eq!(
        missing_sections(&report),
        vec![
            "docs/decisions/0006-code-span.md",
            "docs/decisions/0007-comment-text.md"
        ],
        "a comment is not part of the section name, and a code span is\n{report}"
    );
}

/// The path of each `section.required.missing` finding of a JSON report.
fn missing_sections(report: &str) -> Vec<&str> {
    report
        .split("\"rule\": \"section.required.missing\"")
        .skip(1)
        // A finding states its severity, and an entry of `rules` does not.
        .map(|finding| finding.split('}').next().unwrap_or_default())
        .filter(|finding| finding.contains("\"severity\""))
        .filter_map(|finding| {
            finding
                .split("\"path\": \"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
        })
        .collect()
}
