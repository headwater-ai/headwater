// SPDX-License-Identifier: Apache-2.0
//! A file that is not Markdown, on a shelf that declares a comment form, is a
//! document (#2106, HW-DR-0149).
//!
//! # The defect this target exists for
//!
//! [#2106](https://github.com/headwater-ai/headwater/issues/2106) found that
//! the census read every file that does not end in `.md` as `not a document`.
//! An adopter's scenario files, SQL drafts and run files could hold no status
//! and be the source of no edge. The owner ruled that such a file carries its
//! front matter in a comment header, in the comment form its folder declares.
//!
//! # The fixture
//!
//! The scratch overlay adds a kind `scenario` and two shelves: `scenarios`
//! declares `comment: hash` and `drafts` declares `comment: double_dash`. A
//! Gherkin file and an SQL file each carry a header that states a status and a
//! `traces_to` edge to a Markdown page, and a body that would read as headings
//! and links if anything scanned it as Markdown.
//!
//! - `explain` on each file names its kind, its status and its edge, and the
//!   target's `explain` names the edge inbound.
//! - `check --strict` reports nothing about either file.
//! - **Control:** with the `comment:` line gone, the Gherkin file is not a
//!   document and holds no edge. This half fails if the census reads a file
//!   that is not Markdown with no declaration.
//! - **Control:** a status outside the lifecycle is reported at the line and
//!   column of the header that states it, in the Gherkin file.
//! - A link from a Markdown page to a line of a comment file, `#L3`, draws no
//!   finding, and a dead fragment into a Markdown page on the same shelf still
//!   does.
//!
//! # Why these cases drive the binary
//!
//! The claim an adopter depends on is what `explain` and `check --strict`
//! report for each file, so each case runs the built binary over a scratch
//! repository, as `default_kind.rs` does.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

const FEATURE: &str = "docs/scenarios/login.feature";
const SQL: &str = "docs/drafts/report.sql";
const TARGET: &str = "docs/scenarios/target.md";

/// The member line the hash shelf carries, which the control case removes.
const HASH: &str = "    comment: hash\n";

/// The declarations the scratch overlay adds: one scheme, one kind, two
/// shelves.
fn declared(hash: &str) -> String {
    format!(
        "
  identifier_schemes.scenario_id:
    pattern: \"{{namespace}}-SC-{{slug}}\"
    namespace: HW
    allocation: minted-once

  kinds.scenario:
    is_a: governed_document
    identifier: {{scheme: scenario_id}}
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house

  shelves.scenarios:
    title: The scenarios
    path: docs/scenarios/**
    homogeneous: true
    kind: scenario
{hash}
  shelves.drafts:
    title: The drafts
    path: docs/drafts/**
    homogeneous: true
    kind: scenario
    comment: double_dash
"
    )
}

/// The facets every governed document owes in this taxonomy, one per line,
/// for the header of `id` with `status`.
fn facets(id: &str, status: &str, traces: bool) -> Vec<String> {
    let mut lines = vec![
        format!("id: HW-SC-{id}"),
        format!("title: The scenario {id}"),
        format!("status: {status}"),
        "status_since: 2026-12-07".to_string(),
        "last_verified: 2026-12-07".to_string(),
        "summary: The page lists the notes.".to_string(),
    ];
    if traces {
        lines.push("relations:".to_string());
        lines.push("  traces_to: [HW-SC-target]".to_string());
    }
    lines
}

/// A comment header in `prefix` around the facets, then `body`.
fn commented(prefix: &str, facets: &[String], body: &str) -> String {
    let mut text = format!("{prefix} ---\n");
    for line in facets {
        text.push_str(&format!("{prefix} {line}\n"));
    }
    text.push_str(&format!("{prefix} ---\n{body}"));
    text
}

/// A Gherkin body whose comment lines would be headings, and whose step would
/// be a link, under a Markdown scan.
const GHERKIN: &str = "Feature: login\n\n  # A comment that a Markdown scan reads as a heading\n  Scenario: a user signs in\n    Given the page [sign in](missing.md)\n    Then the user sees the home page\n";

/// An SQL body with a comment that would be prose.
const STATEMENTS: &str = "-- the report query, which is long and is not a sentence in any regime at all\nSELECT id, name FROM users WHERE active;\n";

/// A scratch repository with this repository's taxonomy and the two shelves.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str, hash: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-comment-header-{}-{label}",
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
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            at.join(".headwater/taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(
            overlay.contains("\nadd:\n"),
            "the overlay opens its additions with `add:`, where the scratch kinds go"
        );
        std::fs::write(
            at.join(".headwater/overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{}\n", declared(hash)), 1),
        )
        .expect("the overlay writes");

        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the fixture resolves\n{}{}",
            resolved.out,
            resolved.err
        );
        root
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.at.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the directory");
        std::fs::write(path, text).expect("the page writes");
    }

    /// The target page, and the two comment files that trace to it, the
    /// Gherkin one at `status`.
    fn files(&self, status: &str) {
        self.write(
            TARGET,
            &format!(
                "---\n{}\n---\n\n# The scenario target\n\nThe page lists the notes.\n",
                facets("target", "current", false).join("\n")
            ),
        );
        self.write(
            FEATURE,
            &commented("#", &facets("login", status, true), GHERKIN),
        );
        self.write(
            SQL,
            &commented("--", &facets("report", "draft", true), STATEMENTS),
        );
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
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// The findings on standard output that name one file, each as its whole
    /// block: the location line and the indented lines under it.
    fn about(&self, path: &str) -> Vec<String> {
        let headers = [format!("{path}:"), format!("{path} ")];
        let mut blocks: Vec<String> = Vec::new();
        let mut open = false;
        for line in self.out.lines() {
            let trimmed = line.trim_start();
            let indent = line.len() - trimmed.len();
            if indent <= 2 && !trimmed.is_empty() {
                open = headers.iter().any(|header| trimmed.starts_with(header));
                if open {
                    blocks.push(trimmed.to_string());
                }
            } else if open {
                let block = blocks.last_mut().expect("a block is open");
                block.push(' ');
                block.push_str(trimmed);
            }
        }
        blocks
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

/// `explain` on a comment file names its kind and its outbound edge, and the
/// JSON export carries the status its header states.
fn assert_explained(root: &Root, path: &str) {
    let explained = root.run(&["explain", path]);
    assert_eq!(explained.code, Some(0), "{explained:?}");
    assert!(
        explained.out.contains("kind scenario"),
        "{path} is typed `scenario`\n{}",
        explained.out
    );
    assert!(
        explained.out.contains("to HW-SC-target traces_to"),
        "{path} is the source of a `traces_to` edge\n{}",
        explained.out
    );
    let exported = root.run(&["export", "--format", "json"]);
    assert_eq!(exported.code, Some(0), "{}", exported.err);
    assert_eq!(
        exported_facet(&exported.out, path, "status").as_deref(),
        Some("draft"),
        "{path} holds the status its header states"
    );
}

/// The value one document carries for one facet in a JSON export.
fn exported_facet(export: &str, path: &str, facet: &str) -> Option<String> {
    let parsed = headwater_yaml::load(export).expect("the export parses");
    member(member(&parsed.value, "graph")?, "documents")?
        .as_seq()?
        .iter()
        .find(|one| {
            member(&one.value, "path")
                .and_then(headwater_yaml::Value::as_scalar)
                .map(|s| s.text.as_str())
                == Some(path)
        })
        .and_then(|one| member(&one.value, "facets"))
        .and_then(|facets| member(facets, facet))
        .and_then(headwater_yaml::Value::as_scalar)
        .map(|scalar| scalar.text.clone())
}

fn member<'a>(value: &'a headwater_yaml::Value, key: &str) -> Option<&'a headwater_yaml::Value> {
    value.as_map()?.get(key).map(|spanned| &spanned.value)
}

/// The decisive case. Both comment files are found, hold a status, are the
/// source of an edge, and draw no finding.
#[test]
fn a_comment_file_on_a_comment_shelf_is_a_document_with_a_status_and_an_edge() {
    let root = Root::new("decisive", HASH);
    root.files("draft");

    assert_explained(&root, FEATURE);
    assert_explained(&root, SQL);

    let target = root.run(&["explain", TARGET]);
    assert_eq!(target.code, Some(0), "{target:?}");
    assert!(
        target.out.contains(&format!("from {FEATURE} traces_to"))
            && target.out.contains(&format!("from {SQL} traces_to")),
        "the target names both edges inbound\n{}",
        target.out
    );

    let ran = root.run(&["check", "--strict"]);
    assert_eq!(
        ran.about(FEATURE),
        Vec::<String>::new(),
        "no rule reads the Gherkin body as Markdown\n{ran:?}"
    );
    assert_eq!(
        ran.about(SQL),
        Vec::<String>::new(),
        "no rule reads the SQL body as Markdown\n{ran:?}"
    );
}

/// The control. With no comment form on its shelf, the Gherkin file is not
/// a document and is the source of no edge.
#[test]
fn without_the_declaration_the_file_is_not_a_document() {
    let root = Root::new("undeclared", "");
    root.files("draft");

    let explained = root.run(&["explain", FEATURE]);
    assert!(
        explained.out.contains("not a Markdown file"),
        "an undeclared comment file is not a document\n{explained:?}"
    );
    assert!(
        !explained.out.contains("traces_to"),
        "an undeclared comment file holds no edge\n{explained:?}"
    );
    let target = root.run(&["explain", TARGET]);
    assert!(
        !target.out.contains(FEATURE),
        "the target names no edge from the undeclared file\n{}",
        target.out
    );
    // The SQL shelf still declares its form, so the control is the line and
    // nothing else.
    assert!(
        target.out.contains(&format!("from {SQL} traces_to")),
        "the declared SQL file still traces to the target\n{}",
        target.out
    );
}

/// The span control. A status outside the lifecycle is reported at the line
/// and the column of the header line that states it.
#[test]
fn a_finding_on_a_header_facet_points_at_its_line_and_column() {
    let root = Root::new("span", HASH);
    root.files("finished");

    let ran = root.run(&["check", "--strict"]);
    let found = ran.about(FEATURE);
    // `# status: finished` is line 4 of the file, and the value starts at
    // column 11.
    assert!(
        found.iter().any(
            |block| block.starts_with(&format!("{FEATURE}:4:11")) && block.contains("finished")
        ),
        "the status finding points into the header\n{ran:?}"
    );
}

/// `check --fix` never writes into a comment file. The SQL header states a
/// British spelling in its summary, which the language rule reports with no
/// patch, because no patch edits front matter. A Markdown page supersedes the
/// Gherkin file, and the fixer refuses to splice the reciprocal half into a
/// file with no `---` block. Neither file moves by a byte.
#[test]
fn check_fix_never_writes_into_a_comment_file() {
    let root = Root::new("fix", HASH);
    root.files("draft");
    let mut report = facets("report", "draft", true);
    report[5] = "summary: The behaviour of the report.".to_string();
    root.write(SQL, &commented("--", &report, STATEMENTS));
    root.write(
        "docs/scenarios/successor.md",
        &format!(
            "---\n{}\nrelations:\n  supersedes: [HW-SC-login]\n---\n\n# The scenario successor\n\nThe page lists the notes.\n",
            facets("successor", "current", false).join("\n")
        ),
    );
    let before = |path: &str| std::fs::read(root.at.join(path)).expect("the file reads");
    let (sql, feature) = (before(SQL), before(FEATURE));

    let checked = root.run(&["check"]);
    assert!(
        checked
            .about(SQL)
            .iter()
            .any(|block| block.contains("behaviour")),
        "the spelling in the header is found\n{checked:?}"
    );
    let fixed = root.run(&["check", "--fix"]);
    assert!(
        fixed.err.contains(&format!(
            "{FEATURE}: the file opens with no front-matter block"
        )),
        "the reciprocal half is refused by name, not written\n{fixed:?}"
    );
    assert_eq!(before(SQL), sql, "the SQL file is untouched\n{fixed:?}");
    assert_eq!(
        before(FEATURE),
        feature,
        "the Gherkin file is untouched\n{fixed:?}"
    );
}

/// A comment file has no Markdown headings, so a fragment into one names
/// something the engine does not read, such as a line on a code host. It gets
/// no verdict, as it got none while the file was not a document. The control
/// is a dead fragment into a Markdown page of the same shelf, which the rule
/// still reports.
#[test]
fn a_fragment_into_a_comment_file_gets_no_verdict() {
    let root = Root::new("fragment", HASH);
    root.files("draft");
    let citing = "docs/scenarios/citing.md";
    root.write(
        citing,
        &format!(
            "---\n{}\n---\n\n# The citing scenario\n\nThe [step](login.feature#L3) and the [query](../drafts/report.sql#L2) are here.\n\nThe [page](target.md#no-such-heading) is here.\n",
            facets("citing", "current", false).join("\n")
        ),
    );

    let ran = root.run(&["check", "--strict"]);
    let dead: Vec<String> = ran
        .about(citing)
        .into_iter()
        .filter(|block| block.contains("names no heading of"))
        .collect();
    assert_eq!(dead.len(), 1, "one dead fragment, into Markdown\n{dead:#?}");
    assert!(
        dead[0].contains("target.md#no-such-heading"),
        "the finding is the Markdown control\n{dead:?}"
    );
}
