// SPDX-License-Identifier: Apache-2.0
//! [#2390](https://github.com/headwater-ai/headwater/issues/2390): an `id` that
//! another tool wrote is not an identifier of the corpus.
//!
//! # What this target holds
//!
//! [HW-DR-0166](../../../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md):
//! an `id` value is a claimed identifier where the kind of its document
//! declares an identifier scheme, or where the pattern of a declared scheme
//! admits the value. Any other `id` is a name another tool owns.
//!
//! One scratch tree over this repository's own taxonomy, with one kind added
//! that declares no scheme, holds both sides of the rule at the binary. Two
//! untyped pages with `id: index`, a link to one of them, and two pages of the
//! kind with no scheme that both say `id: intro` draw no
//! `identifier.claimed_twice`, no `link.identifier.mismatch` and no
//! `relation.mention.undeclared`. An `id` a scheme admits still clashes, a
//! malformed `id` on a kind with a scheme still clashes, and a link written as
//! `HW-DR-0001` that reaches a page with `id: index` is still a mismatch. A
//! relation that names `intro` names two documents, so it is
//! `relation.target.unresolved` and names both, and with one of them gone it
//! binds.
//!
//! The binary is the subject and not the graph crate, because the one shipped
//! caller that supplies the declarations is the session the CLI builds. A
//! session that left them out would pass every graph case and fail this one.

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

/// A kind that declares no identifier scheme, on a shelf of its own. It is
/// the shape of a kind that `headwater infer` proposes.
const PAGE_KIND: &str = "
  kinds.page:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house

  shelves.pages:
    title: The pages
    path: docs/pages/**
    homogeneous: true
    kind: page
";

fn decision(id: &str, title: &str, relations: &str, body: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nstatus: current\nstatus_since: 2026-12-15\nlast_verified: 2026-12-15\nsummary: A fixture decision for an id that another tool owns.\n{relations}---\n\n# {title}\n\n## Context\n\n{body}\n\n## Decision\n\nA fixture.\n\n## Consequences\n\nA fixture.\n"
    )
}

fn page(id: &str, title: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nstatus: current\nstatus_since: 2026-12-15\nlast_verified: 2026-12-15\nsummary: A fixture page whose id another tool wrote.\n---\n\n# {title}\n\nA fixture.\n"
    )
}

/// A page that no shelf claims, with the `id` a site generator would write.
fn untyped(id: &str, body: &str) -> String {
    format!("---\nid: {id}\n---\n\n# A page\n\n{body}\n")
}

/// The pages and decisions both sides of the rule need.
fn tree() -> Vec<(&'static str, String)> {
    vec![
        // Does not count: two untyped pages that a site generator named.
        ("docs/site/a/index.md", untyped("index", "The first page.")),
        ("docs/site/b/index.md", untyped("index", "The second page.")),
        // A typed page whose link text is the `id` another tool wrote, and one
        // whose text is a decision identifier. Only a classified document has
        // its links read (HW-DR-0177), so the linker is on a shelf, and it
        // declares the relation its link text names so that only the
        // mismatch is reported.
        (
            "docs/pages/linker.md",
                "---\nid: linker\ntitle: Linker\nstatus: current\nstatus_since: 2026-12-15\n\
                 last_verified: 2026-12-15\nsummary: A fixture page whose links name ids.\nrelations:\n  traces_to:\n    - \
                 HW-DR-0001\n---\n\n\
                 # Linker\n\nSee [index](../site/b/index.md), [index](../site/five.md), and \
                 [HW-DR-0001](../site/a/index.md).\n"
                .to_string(),
        ),
        // Does not count: a kind with no scheme, and two pages of it that
        // share one `id`.
        ("docs/pages/one.md", page("intro", "One")),
        ("docs/pages/two.md", page("intro", "Two")),
        // Counts: the pattern of `decision_id` admits it, untyped or typed.
        ("docs/site/five.md", untyped("HW-DR-0005", "A copy.")),
        (
            "docs/decisions/0005-five.md",
            decision("HW-DR-0005", "Five", "", "A fixture."),
        ),
        // Counts: a malformed `id` on a kind that declares a scheme.
        (
            "docs/decisions/0006-oops.md",
            decision("oops", "Oops one", "", "A fixture."),
        ),
        (
            "docs/decisions/0007-oops.md",
            decision("oops", "Oops two", "", "A fixture."),
        ),
        // A relation to the ambiguous name.
        (
            "docs/decisions/0001-one.md",
            decision(
                "HW-DR-0001",
                "One",
                "relations:\n  traces_to:\n    - intro\n",
                "A fixture.",
            ),
        ),
        // A typed page whose prose names `intro` and links to a foreign `id`.
        (
            "docs/decisions/0002-two.md",
            decision(
                "HW-DR-0002",
                "Two",
                "",
                "The intro page says more. See [index](../site/b/index.md) and [index](../site/five.md).",
            ),
        ),
        // The accepted loss: two untyped pages with one malformed decision
        // number. The pattern does not admit it, so neither page claims it.
        // A test of the prefix in place of the pattern would read a clash.
        ("docs/site/short-a.md", untyped("HW-DR-5", "A copy.")),
        ("docs/site/short-b.md", untyped("HW-DR-5", "A copy.")),
        // An untyped page that holds the highest decision number.
        ("docs/site/nine.md", untyped("HW-DR-0009", "A copy.")),
    ]
}

/// A scratch corpus over this repository's own taxonomy source, with the kind
/// above added to the overlay and `files` written in.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str, files: &[(&str, String)]) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-foreign-id-{}-{label}",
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
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            at.join(".headwater/taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(
            overlay.contains("\nadd:\n"),
            "the overlay opens its additions with `add:`, where the scratch kind goes"
        );
        std::fs::write(
            at.join(".headwater/overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{PAGE_KIND}\n"), 1),
        )
        .expect("the overlay writes");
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

    /// The findings of a text report, as `(rule, path, the text of the
    /// finding)`. `Finding::render` writes `<path>:<line>:<column> <severity>`
    /// one line above the rule, and the rule is followed by ` (` and the
    /// obligation or by `: ` and the message, which can run on over the
    /// indented lines below it.
    fn check(&self) -> Vec<(String, String, String)> {
        let ran = self.run(&["check", "--no-cache"]);
        let out = String::from_utf8_lossy(&ran.stdout).into_owned();
        let lines: Vec<&str> = out.lines().collect();
        let mut found = Vec::new();
        for at in 1..lines.len() {
            let rule_line = lines[at].trim_start();
            for rule in RULES {
                if rule_line.starts_with(&format!("{rule} ("))
                    || rule_line.starts_with(&format!("{rule}: "))
                {
                    let path = lines[at - 1]
                        .trim()
                        .split(':')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    let text: Vec<&str> = lines[at..]
                        .iter()
                        .take_while(|line| !line.trim().is_empty())
                        .map(|line| line.trim())
                        .collect();
                    found.push((rule.to_string(), path, text.join(" ")));
                }
            }
        }
        found.sort();
        found
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The rules this target reads. Every other finding of the scratch tree is
/// about a fixture that is not a full document, and none of them is the
/// subject.
const RULES: [&str; 6] = [
    "identifier.claimed_twice",
    "link.identifier.mismatch",
    "relation.mention.undeclared",
    "relation.target.unresolved",
    "identifier.unusable",
    "identifier.pattern.not_met",
];

fn pairs(found: &[(String, String, String)]) -> Vec<(&str, &str)> {
    found
        .iter()
        .map(|(rule, path, _)| (rule.as_str(), path.as_str()))
        .collect()
}

/// The decisive case. The exact set of `(rule, path)` over the tree that
/// holds both sides of the rule.
#[test]
fn an_id_another_tool_owns_is_not_compared_and_one_a_scheme_covers_is() {
    let root = Root::new("both", &tree());
    let found = root.check();
    let mut expected = vec![
        // Counts: a value the pattern admits, on an untyped and a typed page.
        ("identifier.claimed_twice", "docs/decisions/0005-five.md"),
        ("identifier.claimed_twice", "docs/site/five.md"),
        // Counts: a malformed value on a kind with a scheme.
        ("identifier.claimed_twice", "docs/decisions/0006-oops.md"),
        ("identifier.claimed_twice", "docs/decisions/0007-oops.md"),
        ("identifier.pattern.not_met", "docs/decisions/0006-oops.md"),
        ("identifier.pattern.not_met", "docs/decisions/0007-oops.md"),
        // Counts: link text that is a decision identifier, reaching `index`.
        ("link.identifier.mismatch", "docs/pages/linker.md"),
        // The ambiguous name, at the line that wrote the relation.
        ("relation.target.unresolved", "docs/decisions/0001-one.md"),
    ];
    expected.sort_unstable();
    assert_eq!(pairs(&found), expected, "{found:#?}");

    let mismatch = &found
        .iter()
        .find(|(rule, ..)| rule == "link.identifier.mismatch")
        .expect("the mismatch is there")
        .2;
    assert!(
        mismatch.contains("index"),
        "the mismatch names what the link reached: {mismatch}"
    );
    let unresolved = &found
        .iter()
        .find(|(rule, ..)| rule == "relation.target.unresolved")
        .expect("the ambiguous relation is there")
        .2;
    assert!(
        unresolved.contains("docs/pages/one.md") && unresolved.contains("docs/pages/two.md"),
        "the finding names both documents that hold `intro`: {unresolved}"
    );
}

/// With one `intro` gone, the relation binds to the one that is left. An
/// untyped page that also says `id: intro` is no second holder: only a typed
/// document is an edge endpoint, so only a second typed one makes the name
/// ambiguous (HW-DR-0166).
#[test]
fn a_name_one_document_holds_binds() {
    let mut files: Vec<(&str, String)> = tree()
        .into_iter()
        .filter(|(path, _)| *path != "docs/pages/two.md")
        .collect();
    files.push(("docs/site/intro.md", untyped("intro", "A copy.")));
    let root = Root::new("one-intro", &files);
    let found = root.check();
    assert!(
        !found
            .iter()
            .any(|(rule, ..)| rule == "relation.target.unresolved"),
        "{found:#?}"
    );
}

/// An untyped page that holds a decision identifier is still on the tree for
/// the minter: the next decision is one above it.
#[test]
fn an_untyped_scheme_identifier_still_reserves_its_number() {
    let root = Root::new("mint", &tree());
    let ran = root.run(&[
        "new",
        "decision",
        "--title",
        "The next decision",
        "--drafted-by",
        "fixture",
    ]);
    let err = String::from_utf8_lossy(&ran.stderr);
    let out = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(ran.status.code(), Some(0), "{out}\n{err}");
    assert!(
        out.contains("HW-DR-0010") || err.contains("HW-DR-0010"),
        "the minter reads the untyped HW-DR-0009: {out}\n{err}"
    );
}
