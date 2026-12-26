// SPDX-License-Identifier: Apache-2.0
//! The overlay fragment `headwater infer` proposes from a tree, held to the
//! one test that matters: put in the overlay unchanged, it resolves and it
//! types the documents it read.
//!
//! # The defect this file exists for
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) and HW-DR-0012 say one read of a tree gives three artifacts: an
//! overlay, a report of what no proposed shelf or kind explains, and the
//! adoption payload. Until #2019 the verb gave the payload alone, and an
//! outside trial typed 0 of 76 documents on its first run. A fragment that
//! prints and does not resolve, or resolves and types nothing, is that same 0
//! with more text in front of it, so the decisive case below resolves the
//! fragment and asks the engine what each document became.
//!
//! The setup copies the shape of `tests/init.rs` rather than importing it,
//! because one test target cannot name another's helpers, and each test file
//! was a target of its own when this one was written (#2637).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch repository, removed when the case ends.
///
/// `label` names the case rather than the process, because cargo runs the
/// cases of one target as threads of one process.
struct Root {
    at: PathBuf,
    /// The overlay `init` wrote, which every `overlay` call starts from.
    written: String,
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the package reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.path().is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the file copies");
            }
        }
    }
}

impl Root {
    /// A tree with the shipped package vendored, so that `init` pins a version
    /// that `taxonomy resolve` can read, and the files `files` names.
    fn over(label: &str, files: &[(&str, &str)]) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-infer-proposal-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        for (path, text) in files {
            let path = at.join(path);
            std::fs::create_dir_all(path.parent().expect("a file has a parent"))
                .expect("the directory is there");
            std::fs::write(path, text).expect("the document writes");
        }
        copy_tree(
            &repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let mut root = Root {
            at,
            written: String::new(),
        };
        let init = root.run(&["init"]);
        assert_eq!(init.status.code(), Some(0), "init: {}", text(&init.stderr));
        root.written = std::fs::read_to_string(root.at.join(".headwater/overlay.yml"))
            .expect("init wrote the overlay");
        root
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(args)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs")
    }

    /// Replace the `add: {}` that `init` writes with `add:` and `lines`. The
    /// package leaves the namespace of `decision_id` to the corpus, so a
    /// resolvable overlay states one before anything else.
    fn overlay(&self, lines: &str) {
        let path = self.at.join(".headwater/overlay.yml");
        let head = self
            .written
            .strip_suffix("add: {}\n")
            .expect("init ends the overlay with `add: {}`");
        let body = format!("{head}add:\n  identifier_schemes.decision_id.namespace: ACME\n{lines}");
        std::fs::write(&path, body).expect("the overlay writes");
    }

    fn resolve(&self) {
        let resolve = self.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolve.status.code(),
            Some(0),
            "`headwater taxonomy resolve` accepts the overlay:\n{}\n{}",
            text(&resolve.stdout),
            text(&resolve.stderr)
        );
    }

    fn infer(&self) -> String {
        let infer = self.run(&["infer", "--now", "2026-01-15"]);
        assert_eq!(
            infer.status.code(),
            Some(0),
            "infer: {}",
            text(&infer.stderr)
        );
        text(&infer.stdout)
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The fragment, cut out of the report as a reader would cut it: the lines
/// between the line that introduces it and the first blank line after it.
fn fragment(report: &str) -> String {
    let mut lines = report
        .lines()
        .skip_while(|line| !line.contains("under the `add:` key"));
    lines.next().expect("the report introduces a fragment");
    lines
        .take_while(|line| !line.trim().is_empty())
        .map(|line| format!("{line}\n"))
        .collect()
}

/// The report section that names what no proposed shelf or kind explains.
fn leftovers(report: &str) -> Vec<String> {
    report
        .lines()
        .skip_while(|line| !line.contains("no proposed shelf or kind explains"))
        .skip(1)
        .take_while(|line| line.starts_with("    "))
        .map(|line| line.trim().to_owned())
        .collect()
}

/// Its `Steps` heading ends in an explicit id, and the proposal names the
/// section `Steps` all the same, because the id is no part of the section
/// name (HW-DR-0167).
const RUNBOOK: &str = "---\ntitle: Restart the API\nowner: ops\nservice: api\n---\n\n# Restart the API\n\n## Steps {#steps}\n\nRestart it.\n\n## Rollback\n\nStart the old build.\n";
const RUNBOOK_NO_SERVICE: &str = "---\ntitle: Rotate a key\nowner: ops\n---\n\n# Rotate a key\n\n## Steps\n\nRotate it.\n\n## Rollback\n\nRestore the old key.\n";

/// Its headings carry HTML comments, and a comment is no part of the section
/// a heading gives (#2535). The second one leaves two spaces when the comment
/// goes, and the proposal writes one.
const RUNBOOK_COMMENTS: &str = "---\ntitle: Drain a node\nowner: ops\n---\n\n# Drain a node\n\n## Steps <!-- note -->\n\nDrain it.\n\n## Rollback <!-- n --> plan\n\nUndrain it.\n";
const RUNBOOK_PLAIN: &str = "---\ntitle: Rotate a key\nowner: ops\n---\n\n# Rotate a key\n\n## Steps\n\nRotate it.\n\n## Rollback plan\n\nRestore the old key.\n";

/// The proposal names the section without the comment, whichever document
/// carries it: the headings come from the first document, so the comment is
/// in the first file in one corpus and in a later file in the other.
#[test]
fn a_comment_in_a_heading_is_in_no_section_infer_proposes() {
    for (name, first, later) in [
        ("comment-first", RUNBOOK_COMMENTS, RUNBOOK_PLAIN),
        ("comment-later", RUNBOOK_PLAIN, RUNBOOK_COMMENTS),
    ] {
        let root = Root::over(
            name,
            &[("docs/runbooks/a.md", first), ("docs/runbooks/b.md", later)],
        );
        root.overlay("");
        root.resolve();
        let report = root.infer();
        let proposed = fragment(&report);
        assert!(
            !proposed.contains("<!--"),
            "{name}: no comment in the proposal:\n{proposed}"
        );
        root.overlay(&proposed);
        root.resolve();
        for runbook in ["a", "b"] {
            let explained = text(
                &root
                    .run(&["explain", &format!("docs/runbooks/{runbook}.md")])
                    .stdout,
            );
            assert!(
                explained.contains("requires the sections Steps, Rollback plan\n"),
                "{name}: the sections without their comments:\n{explained}"
            );
        }
        let check = text(&root.run(&["check", "--format", "json"]).stdout);
        assert!(
            !check.contains("\"rule\": \"section.required.missing\",\n      \"severity\""),
            "{name}: each runbook meets the contract the proposal wrote:\n{check}"
        );
    }
}

/// A heading that holds a comment and nothing else has an empty title, and
/// an empty title is no section: the proposal requires the headings with a
/// name and writes no empty one, although every runbook has the heading.
#[test]
fn a_heading_that_is_only_a_comment_is_no_section_infer_proposes() {
    const FIRST: &str = "---\ntitle: Drain a node\nowner: ops\n---\n\n# Drain a node\n\n## <!-- x -->\n\nA note.\n\n## Steps\n\nDrain it.\n";
    const SECOND: &str = "---\ntitle: Rotate a key\nowner: ops\n---\n\n# Rotate a key\n\n## <!-- x -->\n\nA note.\n\n## Steps\n\nRotate it.\n";
    let root = Root::over(
        "comment-only-heading",
        &[
            ("docs/runbooks/a.md", FIRST),
            ("docs/runbooks/b.md", SECOND),
        ],
    );
    root.overlay("");
    root.resolve();
    let proposed = fragment(&root.infer());
    let require: Vec<&str> = proposed
        .lines()
        .skip_while(|line| line.trim() != "sections:")
        .skip(1)
        .take(1)
        .collect();
    assert_eq!(
        require.len(),
        1,
        "the proposal requires sections:\n{proposed}"
    );
    assert!(
        require[0].contains("Steps"),
        "the heading with a name is required:\n{proposed}"
    );
    for empty in ["\"\"", "''", "[,", ", ,", ",]", ", ]"] {
        assert!(
            !require[0].contains(empty),
            "no empty section name, `{empty}`:\n{proposed}"
        );
    }
    root.overlay(&proposed);
    root.resolve();
    let explained = text(&root.run(&["explain", "docs/runbooks/a.md"]).stdout);
    assert!(
        explained.contains("requires the sections Steps\n"),
        "the sections with a name and no other:\n{explained}"
    );
}

#[test]
fn the_fragment_infer_proposes_types_the_documents_it_read() {
    let root = Root::over(
        "types",
        &[
            ("docs/runbooks/a.md", RUNBOOK),
            ("docs/runbooks/b.md", RUNBOOK),
            ("docs/runbooks/c.md", RUNBOOK_NO_SERVICE),
            (
                "docs/notes/lone.md",
                "---\ntitle: A lone note\n---\n\n# A lone note\n",
            ),
            ("docs/plain/x.md", "# X\n"),
            ("docs/plain/y.md", "# Y\n"),
            // An empty block is no front matter either, and a runbook that
            // has none stays left over when the runbooks shelf claims it.
            ("docs/plain/z.md", "---\n---\n\n# Z\n"),
            ("docs/runbooks/draft.md", "# A draft\n"),
        ],
    );
    root.overlay("");
    root.resolve();

    // Before: the bound taxonomy types none of the three runbooks.
    let before = root.infer();
    for runbook in ["a", "b", "c"] {
        let explained = text(
            &root
                .run(&["explain", &format!("docs/runbooks/{runbook}.md")])
                .stdout,
        );
        assert!(
            !explained.contains("\n  kind "),
            "the base types no runbook:\n{explained}"
        );
    }

    let proposed = fragment(&before);
    // The covered count is the documents the fragment's shelves claim: the
    // three runbooks with front matter, and not the draft without it, the
    // lone note or the plain files.
    assert!(
        before.contains("this fragment proposes a shelf and a kind for 3 of them."),
        "the fragment covers the 3 runbooks:\n{before}"
    );
    assert!(
        proposed.contains("  shelves.runbooks:\n"),
        "a shelf for the runbooks:\n{before}"
    );
    assert!(
        proposed.contains("  kinds.runbooks:\n"),
        "a kind for the runbooks:\n{before}"
    );
    assert!(
        !proposed.contains("notes"),
        "a lone file is no evidence of a kind:\n{proposed}"
    );
    assert!(
        !proposed.contains("plain"),
        "a file with no front matter is none:\n{proposed}"
    );
    assert!(
        proposed.contains("  # docs/runbooks: 3 documents"),
        "the evidence:\n{proposed}"
    );

    // The fragment goes in unchanged, and resolves.
    root.overlay(&proposed);
    root.resolve();

    for runbook in ["a", "b", "c"] {
        let explained = text(
            &root
                .run(&["explain", &format!("docs/runbooks/{runbook}.md")])
                .stdout,
        );
        assert!(
            explained.contains("\n  kind runbooks\n"),
            "{runbook} is a runbook:\n{explained}"
        );
        let required = explained
            .lines()
            .find(|line| line.contains("requires the facets"))
            .expect("the kind requires facets");
        assert!(
            required.contains("owner"),
            "every runbook writes `owner`: {required}"
        );
        assert!(
            !required.contains("service"),
            "`c` writes no `service`: {required}"
        );
        assert!(
            explained.contains("requires the sections Steps, Rollback"),
            "the headings every runbook writes:\n{explained}"
        );
    }

    // What the check still finds is the debt of the base kind and nothing the
    // fragment caused: each runbook lacks the four facets `governed_document`
    // requires, and the `id` that none of them writes, which no scheme can
    // supply. A missing section, or a required key the fragment named wrong,
    // is a finding more.
    let check = text(&root.run(&["check", "--format", "json"]).stdout);
    let findings = check
        .split("\"findings\": [")
        .nth(1)
        .expect("the report lists findings");
    let mut rules: Vec<&str> = findings
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\"rule\": \""))
        .map(|rule| rule.trim_end_matches(['"', ',']))
        .collect();
    rules.sort_unstable();
    rules.dedup_by(|a, b| a == b);
    assert_eq!(
        rules,
        ["facet.required.missing", "identifier.unusable"],
        "{findings}"
    );
    assert_eq!(
        findings.matches("\"facet.required.missing\"").count(),
        12,
        "{findings}"
    );

    let after = root.infer();
    let left = leftovers(&after);
    assert_eq!(
        left,
        [
            "docs/notes/lone.md  alone in its directory",
            "docs/plain/x.md  no front matter",
            "docs/plain/y.md  no front matter",
            "docs/plain/z.md  no front matter",
            "docs/runbooks/draft.md  no front matter",
        ],
        "{after}"
    );
    assert_eq!(
        left,
        leftovers(&before),
        "the report before the fragment names the same files"
    );
}

/// The rules of the findings a check reports, each once, sorted.
fn rules_found(check: &str) -> Vec<String> {
    let findings = check
        .split("\"findings\": [")
        .nth(1)
        .expect("the report lists findings");
    let mut rules: Vec<String> = findings
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\"rule\": \""))
        .map(|rule| rule.trim_end_matches(['"', ',']).to_owned())
        .collect();
    rules.sort_unstable();
    rules.dedup();
    rules
}

/// The slug rule's three steps, and the keys a fragment must not name, on one
/// tree. Two directories end in `notes`, so each takes its whole path. The
/// base package declares `decisions`, so a `decisions` directory outside its
/// shelf takes its whole path too. Every document writes `relations`, which
/// holds edges, and a key with a dot, which no dotted overlay path can name,
/// and a heading that YAML would read as a mapping if it went unquoted.
#[test]
fn the_fragment_names_each_directory_once_and_resolves_where_names_collide() {
    const NOTE: &str = "---\ntitle: A note\nrelations:\n  traces_to: [ACME-1]\n\"odd.key\": 1\n\"bad\\nkey\": 1\ntags: [x, y]\n---\n\n## Why: \"this\" heading\n\nBecause.\n";
    const OLD: &str = "---\ntitle: An old decision\n---\n\n## Context\n\nThen.\n";
    const SETEXT: &str = "---\ntitle: Two lines\n---\n\nWhy this\nheading\n===\n\nText.\n";
    let root = Root::over(
        "collide",
        &[
            ("docs/a/notes/1.md", NOTE),
            ("docs/a/notes/2.md", NOTE),
            ("docs/b/notes/1.md", NOTE),
            ("docs/b/notes/2.md", NOTE),
            ("docs/old/decisions/1.md", OLD),
            ("docs/old/decisions/2.md", OLD),
            ("docs/My-Guides/1.md", OLD),
            ("docs/My-Guides/2.md", OLD),
            ("docs/r1.md", OLD),
            ("docs/r2.md", OLD),
            ("docs/lone/x.md", "---\ntitle: Lone\n---\n\n# Lone\n"),
            ("docs/setext/1.md", SETEXT),
            ("docs/setext/2.md", SETEXT),
        ],
    );
    root.overlay("");
    root.resolve();
    let report = root.infer();
    // Six directories of two documents each, and the lone file is not one.
    assert!(
        report.contains("this fragment proposes a shelf and a kind for 12 of them."),
        "the fragment covers 12 documents in 6 directories:\n{report}"
    );
    let proposed = fragment(&report);
    for name in [
        "docs_a_notes",
        "docs_b_notes",
        "docs_old_decisions",
        "my_guides",
        "setext",
        "docs",
    ] {
        assert!(
            proposed.contains(&format!("  kinds.{name}:\n")),
            "{name}:\n{proposed}"
        );
        assert!(
            proposed.contains(&format!("  shelves.{name}:\n")),
            "{name}:\n{proposed}"
        );
    }
    assert_eq!(
        proposed.matches("  facets.tags:").count(),
        1,
        "one declaration:\n{proposed}"
    );
    assert!(!proposed.contains("facets.relations"), "{proposed}");
    // The facet lists quote each key, so a quoted `relations` anywhere is the
    // key in a list.
    assert!(proposed.contains("require: [\"title\""), "{proposed}");
    assert!(!proposed.contains("\"relations\""), "{proposed}");
    assert!(!proposed.contains("facets.odd"), "{proposed}");
    assert!(
        proposed.contains("It leaves out relations, odd.key"),
        "{proposed}"
    );

    root.overlay(&proposed);
    root.resolve();
    for (path, kind) in [
        ("docs/a/notes/1.md", "docs_a_notes"),
        ("docs/b/notes/2.md", "docs_b_notes"),
        ("docs/old/decisions/1.md", "docs_old_decisions"),
        ("docs/My-Guides/2.md", "my_guides"),
    ] {
        let explained = text(&root.run(&["explain", path]).stdout);
        assert!(
            explained.contains(&format!("\n  kind {kind}\n")),
            "{path}:\n{explained}"
        );
    }
    let check = text(&root.run(&["check", "--format", "json"]).stdout);
    assert_eq!(
        rules_found(&check),
        ["facet.required.missing", "identifier.unusable"],
        "{check}"
    );
    // The corpus root's own shelf claims its own files and no subdirectory, so
    // the lone file below it stays left over rather than typed and failing
    // the root kind's section contract.
    assert!(proposed.contains("    path: \"docs/*.md\"\n"), "{proposed}");
    let after = root.infer();
    assert_eq!(
        leftovers(&after),
        ["docs/lone/x.md  alone in its directory"],
        "{after}"
    );
}

/// #2250: a directory named for a YAML word keeps its name through resolve.
///
/// A plain `null` in the place of a string is YAML's null and has no text to
/// fall back to, so before #2250 the pasted fragment failed to resolve. A plain
/// `true`, `2024` or `0x1f` resolved only because the resolver types a scalar
/// by the meta-schema; the textual assertions hold those, because the resolve
/// alone passed for them.
#[test]
fn a_directory_named_null_true_or_a_year_keeps_its_name_through_resolve() {
    const OLD: &str = "---\ntitle: An old decision\n---\n\n## Context\n\nThen.\n";
    const NAMES: [&str; 4] = ["null", "true", "2024", "0x1f"];
    let files: Vec<(String, &str)> = NAMES
        .iter()
        .flat_map(|name| {
            [
                (format!("docs/{name}/1.md"), OLD),
                (format!("docs/{name}/2.md"), OLD),
            ]
        })
        .collect();
    // A front-matter key is a name the facet lists carry, so a key named
    // `null` in every document and `true` and `2024` in one of them reach
    // `require` and `optional` the same way.
    const KEYS_ALL: &str =
        "---\ntitle: Keys\nnull: a\ntrue: b\n2024: c\n---\n\n## Context\n\nThen.\n";
    const KEYS_ONE: &str = "---\ntitle: Keys\nnull: a\n---\n\n## Context\n\nThen.\n";
    let mut files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    files.push(("docs/keys/1.md", KEYS_ALL));
    files.push(("docs/keys/2.md", KEYS_ONE));
    let root = Root::over("yaml-words", &files);
    root.overlay("");
    root.resolve();
    let proposed = fragment(&root.infer());
    for name in NAMES {
        for table in ["purposes", "kinds", "shelves"] {
            assert!(
                proposed.contains(&format!("  {table}.{name}:\n")),
                "{table}.{name}:\n{proposed}"
            );
        }
        assert!(
            proposed.contains(&format!("    purpose: \"{name}\"\n")),
            "{name}:\n{proposed}"
        );
        assert!(
            proposed.contains(&format!("    kind: \"{name}\"\n")),
            "{name}:\n{proposed}"
        );
    }
    assert!(
        proposed.contains("      require: [\"title\", \"null\"]\n"),
        "{proposed}"
    );
    assert!(
        proposed.contains("      optional: [\"true\", \"2024\"]\n")
            || proposed.contains("      optional: [\"2024\", \"true\"]\n"),
        "{proposed}"
    );

    root.overlay(&proposed);
    root.resolve();
    let explained = text(&root.run(&["explain", "docs/keys/1.md"]).stdout);
    assert!(explained.contains("\n  kind keys\n"), "{explained}");
    for name in NAMES {
        let explained = text(&root.run(&["explain", &format!("docs/{name}/1.md")]).stdout);
        assert!(
            explained.contains(&format!("\n  kind {name}\n")),
            "{name}:\n{explained}"
        );
    }
}

#[test]
fn infer_proposes_nothing_where_every_file_is_shelved() {
    let root = Root::over(
        "shelved",
        &[(
            "docs/decisions/0001-one.md",
            "---\nstatus: current\nstatus_since: 2026-01-01\nlast_verified: 2026-01-01\nsummary: One choice.\n---\n\n# One\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n",
        )],
    );
    root.overlay("");
    root.resolve();
    let report = root.infer();
    assert!(
        report.contains("every file the census walked classified, so there is nothing to propose"),
        "{report}"
    );
    assert!(!report.contains("under the `add:` key"), "{report}");
}

/// A document a declared shelf reaches but cannot type is left over with the
/// reason resolution stopped on, and no fragment claims it, although each one
/// carries front matter and the three share a directory. Each of the three
/// discriminator stops is here: no value, a value the shelf does not admit,
/// and a sequence. The other two stops on a shelf, a tie and an abstract kind,
/// are refused by `taxonomy resolve`, so `propose.rs` holds them in-process.
#[test]
fn a_shelved_file_the_census_cannot_type_is_left_with_its_own_reason() {
    const DOC: &str = "---\ntitle: A page\nowner: ops\n---\n\n# A page\n";
    let root = Root::over(
        "shelved-untyped",
        &[
            ("docs/mixed/none.md", DOC),
            (
                "docs/mixed/other.md",
                "---\ntitle: A page\ntier: nonsense\n---\n\n# A page\n",
            ),
            (
                "docs/mixed/seq.md",
                "---\ntitle: A page\ntier: [decision]\n---\n\n# A page\n",
            ),
        ],
    );
    root.overlay(concat!(
        "  facets.tier: {volatility: mutable}\n",
        "  shelves.mixed: {path: \"docs/mixed/*.md\", homogeneous: false, discriminator: tier, kinds: [decision]}\n",
    ));
    root.resolve();
    let report = root.infer();
    assert!(!report.contains("under the `add:` key"), "{report}");
    assert_eq!(
        leftovers(&report),
        [
            "docs/mixed/none.md  discriminator",
            "docs/mixed/other.md  discriminator",
            "docs/mixed/seq.md  discriminator",
        ],
        "{report}"
    );
}

/// Each finding a check reports under `rule`, as its path and its `escape`,
/// sorted. A finding of the JSON report is one object of flat members, so
/// the members read between two braces belong to one finding, and an object
/// of another section that names no `rule` belongs to none.
fn findings_under(check: &str, rule: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let (mut current, mut path, mut escape) = (String::new(), String::new(), String::new());
    let member = |line: &str, key: &str| {
        line.strip_prefix(&format!("\"{key}\": \""))
            .map(|value| value.trim_end_matches(['"', ',']).to_owned())
    };
    for line in check.lines() {
        let line = line.trim();
        if line.starts_with(['{', '}']) {
            if current == rule && !path.is_empty() {
                found.push((path.clone(), escape.clone()));
            }
            current.clear();
            path.clear();
            escape.clear();
        } else if let Some(value) = member(line, "rule") {
            current = value;
        } else if let Some(value) = member(line, "path") {
            path = value;
        } else if let Some(value) = member(line, "escape") {
            escape = value;
        }
    }
    found.sort_unstable();
    found
}

/// A proposed kind declares no identifier scheme, because a scheme names no
/// document: only an `id` value does, and the engine allocates none. So a
/// proposed kind with a document that writes no `id` fails
/// `identifier.unusable` once the fragment resolves, in one finding on the lock
/// (#2352). The fragment says so on the block, with the count, and names the
/// second `infer --write` run that records each such pair as adoption debt.
/// Without the comment, an adopter who pastes the fragment meets an error that
/// nothing told them about (#2062). An `id` that is a sequence names no
/// document either, so the count reads it as none, and the check reports it on
/// its own path.
#[test]
fn the_fragment_names_the_documents_that_write_no_id_and_the_run_that_records_them() {
    const GUIDE: &str = "---\nid: G-1\ntitle: A guide\n---\n\n# A guide\n";
    const GUIDE_TWO: &str = "---\nid: G-2\ntitle: Another guide\n---\n\n# Another guide\n";
    const LISTED: &str = "---\nid: [M-1]\ntitle: A memo\n---\n\n# A memo\n";
    const NAMED: &str = "---\nid: M-2\ntitle: Another memo\n---\n\n# Another memo\n";
    let root = Root::over(
        "identifiers",
        &[
            ("docs/runbooks/a.md", RUNBOOK),
            ("docs/runbooks/b.md", RUNBOOK),
            ("docs/runbooks/c.md", RUNBOOK_NO_SERVICE),
            ("docs/guides/one.md", GUIDE),
            ("docs/guides/two.md", GUIDE_TWO),
            ("docs/memos/listed.md", LISTED),
            ("docs/memos/named.md", NAMED),
        ],
    );
    root.overlay("");
    root.resolve();
    let report = root.infer();
    let proposed = fragment(&report);

    // The comment line sits directly under the evidence line of each block
    // that holds a document with no usable `id`, and under no other.
    let lines: Vec<&str> = proposed.lines().collect();
    let evidence = |at: &str| {
        lines
            .iter()
            .position(|line| line.starts_with(&format!("  # {at}: ")))
            .unwrap_or_else(|| panic!("a block for {at}:\n{proposed}"))
    };
    let named = lines[evidence("docs/runbooks") + 1];
    assert!(
        named.starts_with("  # 3 of the 3 documents write no `id` that is one value"),
        "the runbooks block names the gap:\n{proposed}"
    );
    assert!(
        named.contains("identifier.unusable") && named.contains("headwater infer --write"),
        "the comment names the rule and the run:\n{proposed}"
    );
    assert!(
        lines[evidence("docs/memos") + 1]
            .starts_with("  # 1 of the 2 documents writes no `id` that is one value"),
        "the memo with a sequence for its `id` is counted:\n{proposed}"
    );
    assert!(
        !lines[evidence("docs/guides") + 1].starts_with("  #"),
        "every guide writes `id`, so its block names no gap:\n{proposed}"
    );
    assert_eq!(
        proposed.matches("no `id` that is one value").count(),
        2,
        "two blocks have the gap:\n{proposed}"
    );
    assert!(
        report.contains("and run `headwater infer --write --owner <name>` again"),
        "the report names the second run:\n{report}"
    );

    // The fragment goes in unchanged and resolves, and the check reports the
    // gap the comment named: the runbooks as one finding on the lock, the
    // listed memo on its own path, and no guide.
    root.overlay(&proposed);
    root.resolve();
    let check = text(&root.run(&["check", "--format", "json"]).stdout);
    let unnamed = |escape: &str| {
        [".headwater/taxonomy.lock", "docs/memos/listed.md"]
            .map(|path| (path.to_owned(), escape.to_owned()))
            .to_vec()
    };
    assert_eq!(
        findings_under(&check, "identifier.unusable"),
        unnamed("none"),
        "{check}"
    );
    assert!(
        check.contains("3 of the 3 documents of the kind write no `id`"),
        "the finding on the lock counts the runbooks:\n{check}"
    );
    // The finding names the key the fragment left the adopter to supply.
    assert!(
        check.contains("write one identifier of this document under the `id` key"),
        "{check}"
    );

    // The second run the comment names records each pair as debt, and the
    // strict check then passes. The run takes today's date, because a task
    // dated in the past expires against the check's clock and fails it.
    let write = root.run(&["infer", "--write", "--owner", "t"]);
    assert_eq!(
        write.status.code(),
        Some(0),
        "infer --write: {}",
        text(&write.stderr)
    );
    let strict = root.run(&["check", "--strict", "--format", "json"]);
    let held = text(&strict.stdout);
    assert_eq!(strict.status.code(), Some(0), "{held}");
    assert_eq!(
        findings_under(&held, "identifier.unusable"),
        unnamed("migration-pending"),
        "an adoption task holds each pair:\n{held}"
    );
}

// `infer --headers`: a header proposed for each existing file (#2785).

const NYGARD: &str = "# 1. Use a \"flat\" file\n\nDate: 2024-02-03\n\n## Status\n\nAccepted\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n";
const INLINE: &str = "# ADR 002: Keep one queue\n\nStatus: Proposed\nDate: 2024-03-04\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n";
const BULLETS: &str = "# Name each host\n\n* **Status**: approved\n* **Date**: 2024-05-06\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n";

/// The tree of `files` over the shipped package, with a namespace and a lock.
fn shelved(label: &str, files: &[(&str, &str)]) -> Root {
    let root = Root::over(label, files);
    root.overlay("");
    root.resolve();
    root
}

impl Root {
    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    /// Run `infer --headers docs/decisions` with `more`, and require exit 0.
    fn headers(&self, more: &[&str]) -> String {
        let mut args = vec!["infer", "--headers", "docs/decisions"];
        args.extend(more);
        let run = self.run(&args);
        assert_eq!(run.status.code(), Some(0), "{}", text(&run.stderr));
        text(&run.stdout)
    }

    /// The exit status of a strict run, and each `rule path` it fails on.
    fn strict(&self) -> (Option<i32>, Vec<String>) {
        let status = self.run(&["check", "--strict"]).status.code();
        let json = self.run(&["check", "--format", "json"]);
        let mut errors: Vec<String> = Vec::new();
        for finding in text(&json.stdout).split("\"rule\":").skip(1) {
            let field = |name: &str| {
                let rest = finding.split(&format!("\"{name}\":")).nth(1)?;
                rest.split('"').nth(1).map(str::to_string)
            };
            if field("severity").as_deref() == Some("error") {
                let rule = finding.split('"').nth(1).expect("a rule");
                errors.push(format!(
                    "{rule} {} {}",
                    field("path").unwrap_or_default(),
                    field("message").unwrap_or_default()
                ));
            }
        }
        errors.sort();
        (status, errors)
    }
}

/// The decisive case of #2785: a folder of plain decision records gets a
/// header that a strict run passes once a person has accepted it, or once the
/// missing values are held as debt, and not before.
#[test]
fn infer_headers_a_folder_of_plain_decision_records_and_strict_passes_after_acceptance() {
    let paths = [
        "docs/decisions/0001-flat-file.md",
        "docs/decisions/0002-one-queue.md",
        "docs/decisions/adr-003-host-names.md",
    ];
    let files = [(paths[0], NYGARD), (paths[1], INLINE), (paths[2], BULLETS)];
    let root = shelved("headers-decisive", &files);

    let plan = root.headers(&[]);
    assert!(plan.contains("nothing was written"), "{plan}");
    for (path, before) in files {
        assert_eq!(
            root.read(path),
            before,
            "{path} is unchanged with no --write"
        );
    }

    root.headers(&["--write"]);
    let header = |id, title, status, since| {
        format!(
            "---\nid: {id} # proposed, from the file name\ntitle: {title} # proposed, from the first heading\nstatus: {status} # proposed, from the status line\nstatus_since: {since} # proposed, from the date line\nprovenance:\n  warrant: asserted\n---\n\n"
        )
    };
    let written = [
        header(
            "ACME-DR-0001",
            r#""Use a \"flat\" file""#,
            "current",
            "2024-02-03",
        ) + NYGARD,
        header("ACME-DR-0002", "\"Keep one queue\"", "draft", "2024-03-04") + INLINE,
        header(
            "ACME-DR-0003",
            "\"Name each host\"",
            "current",
            "2024-05-06",
        ) + BULLETS,
    ];
    for (path, now) in paths.iter().zip(&written) {
        assert_eq!(&root.read(path), now, "{path}");
    }

    let fix = root.run(&["check", "--fix"]);
    assert_eq!(fix.status.code(), Some(0), "{}", text(&fix.stderr));
    for (path, now) in paths.iter().zip(&written) {
        assert_eq!(&root.read(path), now, "`--fix` keeps the marks of {path}");
    }
    let (status, errors) = root.strict();
    assert_eq!(status, Some(1), "{errors:?}");
    assert_eq!(errors.len(), 6, "{errors:#?}");
    for path in paths {
        for facet in ["summary", "last_verified"] {
            assert!(
                errors.iter().any(|error| error
                    .starts_with(&format!("facet.required.missing {path} "))
                    && error.contains(&format!("`{facet}`"))),
                "{path} {facet}: {errors:#?}"
            );
        }
    }

    // One end: a person reads each document and accepts it.
    let debt = shelved("headers-decisive-debt", &files);
    for (path, now) in paths.iter().zip(&written) {
        let accepted: String = now
            .lines()
            .map(|line| match line.split_once(" # proposed, from ") {
                Some((value, _)) => format!("{value}\n"),
                None if line == "  warrant: asserted" => "  warrant: accepted\n  accepted_by: j.doe\nsummary: \"One choice, with its reason.\"\nlast_verified: 2024-06-01\n".to_string(),
                None => format!("{line}\n"),
            })
            .collect();
        assert!(!accepted.contains("# proposed"), "{accepted}");
        std::fs::write(root.at.join(path), accepted).expect("the acceptance writes");
    }
    assert_eq!(root.strict(), (Some(0), Vec::new()));

    // The other end: the missing values become adoption debt.
    debt.headers(&["--write"]);
    debt.run(&["check", "--fix"]);
    let infer = debt.run(&["infer", "--write", "--owner", "t"]);
    assert_eq!(infer.status.code(), Some(0), "{}", text(&infer.stderr));
    assert_eq!(debt.strict().0, Some(0));
    assert_eq!(
        debt.read(".headwater/taxonomy.lock")
            .matches("rule: facet.required.missing")
            .count(),
        3,
        "one pair for each record"
    );
}
